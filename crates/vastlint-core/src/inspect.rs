use crate::parse::{MAX_DOCUMENT_BYTES, MAX_ELEMENT_COUNT, MAX_ELEMENT_DEPTH};
use quick_xml::{
    events::{BytesStart, Event},
    Reader, XmlVersion,
};
use std::borrow::Cow;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum InspectAdType {
    Wrapper,
    InLine,
    #[default]
    Unknown,
}

impl InspectAdType {
    pub fn as_str(&self) -> &'static str {
        match self {
            InspectAdType::Wrapper => "Wrapper",
            InspectAdType::InLine => "InLine",
            InspectAdType::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct InspectMediaFile {
    pub url: String,
    pub mime_type: String,
    pub delivery: String,
    pub width: String,
    pub height: String,
    pub bitrate: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct InspectDocumentMeta {
    pub ad_type: InspectAdType,
    pub ad_system: String,
    pub ad_title: String,
    pub duration: String,
    pub impression_count: usize,
    pub tracking_event_count: usize,
    pub media_files: Vec<InspectMediaFile>,
    pub companion_count: usize,
    pub wrapper_uri: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    Vmap,
    AdBreak,
    AdSource,
    VastAdData,
    Vast,
    Daast,
    Ad,
    Wrapper,
    Inline,
    Extensions,
    VerificationExtension,
    Verifications,
    Verification,
    VerificationEvents,
    Other,
    Private,
}

enum TextTarget {
    AdSystem,
    AdTitle,
    Duration,
    WrapperUri,
    Media(InspectMediaFile),
}

fn media_file(element: &BytesStart<'_>) -> InspectMediaFile {
    let mut file = InspectMediaFile::default();
    for attr in element.attributes().flatten() {
        let value = match attr.key.as_ref() {
            "type" => &mut file.mime_type,
            "delivery" => &mut file.delivery,
            "width" => &mut file.width,
            "height" => &mut file.height,
            "bitrate" => &mut file.bitrate,
            _ => continue,
        };
        if let Ok(decoded) = attr.normalized_value(XmlVersion::Implicit1_0) {
            *value = decoded.into_owned();
        }
    }
    file
}

fn finish(target: TextTarget, text: &str, meta: &mut InspectDocumentMeta) {
    let text = text.trim();
    match target {
        TextTarget::AdSystem => text.clone_into(&mut meta.ad_system),
        TextTarget::AdTitle => text.clone_into(&mut meta.ad_title),
        TextTarget::Duration => text.clone_into(&mut meta.duration),
        TextTarget::WrapperUri if !text.is_empty() => meta.wrapper_uri = Some(text.to_owned()),
        TextTarget::Media(mut file) if !text.is_empty() => {
            file.url = text.to_owned();
            meta.media_files.push(file);
        }
        _ => {}
    }
}

// Finish the iterator even after finding the attribute. Broken quotes and
// duplicate attributes can otherwise go unnoticed on a document root.
fn attribute<'a>(
    element: &'a BytesStart<'_>,
    key: &str,
) -> Result<Option<Cow<'a, str>>, quick_xml::Error> {
    let mut value = None;
    for attr in element.attributes() {
        let attr = attr?;
        if attr.key.as_ref() == key {
            value = Some(attr.normalized_value(XmlVersion::Implicit1_0)?);
        }
    }
    Ok(value)
}

/// Inspect VAST, DAAST or VAST embedded in VMAP without following redirects.
/// Counts and media files span all ads. The last response sets the ad type
/// and may supply one direct, unambiguous wrapper URI.
pub fn inspect_document(xml: &str) -> InspectDocumentMeta {
    inspect_xml(xml, true)
}

// Retry only an escaped top-level VAST. Match the validator's decoding and
// require a complete parse before exposing a URL from the decoded document.
fn inspect_escaped_vast(xml: &str) -> Option<InspectDocumentMeta> {
    let decoded = crate::unescape_json_vast(xml)?;
    if crate::parse::parse(&decoded).parse_error.is_some() {
        return None;
    }
    Some(inspect_xml(&decoded, false))
}

fn inspect_xml(xml: &str, allow_json: bool) -> InspectDocumentMeta {
    let mut meta = InspectDocumentMeta::default();
    if xml.len() > MAX_DOCUMENT_BYTES {
        return meta;
    }
    let mut reader = Reader::from_str(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut stack = Vec::with_capacity(12);
    let mut target = None;
    let mut text = String::new();
    let mut seen_uri = false;
    let mut wrapper_tag = "VASTAdTagURI";
    let mut legacy_verifications = false;
    let mut count = 0;
    loop {
        reader.config_mut().trim_text_start = target.is_none() || text.is_empty();
        match reader.read_event() {
            Ok(Event::Start(element)) => {
                count += 1;
                if count > MAX_ELEMENT_COUNT || stack.len() >= MAX_ELEMENT_DEPTH {
                    return InspectDocumentMeta::default();
                }
                // A child invalidates a text-only field. Never resume it on a sibling.
                target = None;
                text.clear();
                let parent = stack.last().copied();
                let scope = match (parent, element.local_name().as_ref()) {
                    (None, _) if count != 1 => return InspectDocumentMeta::default(),
                    (None, name @ ("VMAP" | "DAAST" | "VAST"))
                    | (Some(Scope::VastAdData), name @ "VAST") => {
                        let Ok(version) = attribute(&element, "version") else {
                            if allow_json && parent.is_none() && name == "VAST" {
                                return inspect_escaped_vast(xml).unwrap_or_default();
                            }
                            return InspectDocumentMeta::default();
                        };
                        match name {
                            "VMAP" => Scope::Vmap,
                            "DAAST" => {
                                wrapper_tag = "DAASTAdTagURI";
                                Scope::Daast
                            }
                            _ => {
                                let version = version
                                    .as_deref()
                                    .and_then(crate::detect::parse_version_str);
                                legacy_verifications =
                                    crate::extensions::allows_legacy_verifications(version);
                                Scope::Vast
                            }
                        }
                    }
                    (Some(Scope::Vmap), "AdBreak") => Scope::AdBreak,
                    (Some(Scope::AdBreak), "AdSource") => Scope::AdSource,
                    (Some(Scope::AdSource), "VASTAdData") => Scope::VastAdData,
                    (None, _) => return InspectDocumentMeta::default(),
                    (Some(Scope::Vast | Scope::Daast), "Ad") => Scope::Ad,
                    (Some(Scope::Ad), name @ ("Wrapper" | "InLine")) => {
                        meta.wrapper_uri = None;
                        seen_uri = false;
                        if name == "Wrapper" {
                            meta.ad_type = InspectAdType::Wrapper;
                            Scope::Wrapper
                        } else {
                            meta.ad_type = InspectAdType::InLine;
                            Scope::Inline
                        }
                    }
                    (Some(Scope::Inline | Scope::Wrapper), "Extensions") => Scope::Extensions,
                    // Only expose the verification tracking path inside this payload.
                    (Some(Scope::VerificationExtension), "AdVerifications") => Scope::Verifications,
                    (Some(Scope::Verifications), "Verification") => Scope::Verification,
                    (Some(Scope::Verification), "TrackingEvents") => Scope::VerificationEvents,
                    (Some(Scope::VerificationEvents), "Tracking") => {
                        meta.tracking_event_count += 1;
                        Scope::Private
                    }
                    (
                        Some(Scope::Inline | Scope::Wrapper | Scope::Other | Scope::Extensions),
                        name @ ("Extension" | "CreativeExtension"),
                    ) => match attribute(&element, "type").ok().flatten().as_deref() {
                        Some("AdVerifications")
                            if legacy_verifications
                                && name == "Extension"
                                && parent == Some(Scope::Extensions) =>
                        {
                            Scope::VerificationExtension
                        }
                        Some(kind) if crate::parse::standardised_extension_type(kind) => {
                            Scope::Other
                        }
                        _ => Scope::Private,
                    },
                    (Some(Scope::Inline | Scope::Wrapper | Scope::Other), name) => {
                        match name {
                            "Impression" => meta.impression_count += 1,
                            "Tracking" => meta.tracking_event_count += 1,
                            "Companion" => meta.companion_count += 1,
                            "AdSystem" => target = Some(TextTarget::AdSystem),
                            "AdTitle" => target = Some(TextTarget::AdTitle),
                            "Duration" => target = Some(TextTarget::Duration),
                            "MediaFile" => target = Some(TextTarget::Media(media_file(&element))),
                            _ if parent == Some(Scope::Wrapper) && name == wrapper_tag => {
                                if seen_uri {
                                    meta.wrapper_uri = None
                                } else {
                                    target = Some(TextTarget::WrapperUri)
                                }
                                seen_uri = true;
                            }
                            _ => {}
                        }
                        Scope::Other
                    }
                    _ => Scope::Private,
                };
                stack.push(scope);
            }
            Ok(Event::Text(e)) if target.is_some() => text.push_str(&e.xml10_content()),
            Ok(Event::CData(e)) if target.is_some() => text.push_str(e.into_inner().as_ref()),
            Ok(Event::GeneralRef(e)) if target.is_some() => {
                let raw = format!("&{};", e.as_ref());
                if let Ok(decoded) = quick_xml::escape::unescape(&raw) {
                    text.push_str(&decoded);
                } else {
                    target = None;
                }
            }
            Ok(Event::End(_)) => {
                if let Some(field) = target.take() {
                    finish(field, &text, &mut meta)
                }
                stack.pop();
            }
            Ok(Event::Eof) if stack.is_empty() => return meta,
            Ok(Event::Eof | Event::DocType(_)) | Err(_) => return InspectDocumentMeta::default(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{inspect_document, InspectAdType};

    #[test]
    fn extracts_wrapper_metadata() {
        let xml = r#"<VAST version="4.2">
  <Ad>
    <Wrapper>
      <AdSystem>Wrapper Co</AdSystem>
      <AdTitle>Wrapper title</AdTitle>
      <Impression>https://example.com/imp</Impression>
      <VASTAdTagURI><![CDATA[https://ads.example.com/downstream.xml]]></VASTAdTagURI>
      <Creatives>
        <Creative>
          <Linear>
            <TrackingEvents>
                            <Tracking event="start">https://example.com/start</Tracking>
            </TrackingEvents>
            <MediaFiles>
                            <MediaFile delivery="progressive" type="video/mp4" width="640" height="360" bitrate="800">
                https://cdn.example.com/ad.mp4
              </MediaFile>
            </MediaFiles>
          </Linear>
        </Creative>
      </Creatives>
      <CompanionAds>
                <Companion width="300" height="250">
                    <StaticResource creativeType="image/png">https://cdn.example.com/companion.png</StaticResource>
        </Companion>
      </CompanionAds>
    </Wrapper>
  </Ad>
</VAST>"#;

        let meta = inspect_document(xml);
        assert_eq!(meta.ad_type, InspectAdType::Wrapper);
        assert_eq!(meta.ad_system, "Wrapper Co");
        assert_eq!(meta.ad_title, "Wrapper title");
        assert_eq!(meta.impression_count, 1);
        assert_eq!(meta.tracking_event_count, 1);
        assert_eq!(meta.companion_count, 1);
        assert_eq!(
            meta.wrapper_uri.as_deref(),
            Some("https://ads.example.com/downstream.xml")
        );
        assert_eq!(meta.media_files.len(), 1);
        assert_eq!(meta.media_files[0].url, "https://cdn.example.com/ad.mp4");
        assert_eq!(meta.media_files[0].mime_type, "video/mp4");
    }
}
