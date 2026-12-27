use vastlint_core::{inspect_document, InspectAdType, InspectDocumentMeta};

const VERIFICATION: &str = r#"<Extension type="AdVerifications">
  <AdVerifications><Verification>
    <TrackingEvents>
      <Tracking event="verificationNotExecuted">https://example.org/a</Tracking>
      <Tracking event="verificationNotExecuted">https://example.org/b</Tracking>
    </TrackingEvents>
  </Verification></AdVerifications>
</Extension>"#;

fn legacy(version: &str, kind: &str, payload: &str) -> String {
    format!("<VAST version='{version}'><Ad><{kind}><Extensions>{payload}</Extensions></{kind}></Ad></VAST>")
}

#[test]
fn legacy_verification_tracking_is_counted_on_inline_and_wrapper() {
    for version in ["2.0", "3.0", "4.0"] {
        for kind in ["InLine", "Wrapper"] {
            let xml = legacy(version, kind, VERIFICATION);
            assert_eq!(
                inspect_document(&xml).tracking_event_count,
                2,
                "{version} {kind}"
            );
        }
    }
}

#[test]
fn legacy_verification_is_scoped_by_version_location_and_payload() {
    let good = legacy("3.0", "InLine", VERIFICATION);
    for xml in [
        legacy("4.1", "InLine", VERIFICATION),
        good.replace("type=", "xmlns:v='urn:vendor' v:type="),
        good.replace("AdVerifications", "Vendor"),
        good.replace("TrackingEvents", "Other"),
        good.replace("Extensions>", "CreativeExtensions>"),
        good.replace(
            "<Extensions>",
            "<Extensions><Extension type='vendor'><Extensions>",
        )
        .replace("</InLine>", "</Extension></Extensions></InLine>"),
    ] {
        assert_eq!(inspect_document(&xml).tracking_event_count, 0, "{xml}");
    }
    let mixed = good.replace(
        "<Verification>",
        "<AdTitle>ignore</AdTitle><Impression/><Verification>",
    );
    let meta = inspect_document(&mixed);
    assert_eq!(meta.tracking_event_count, 2);
    assert!(meta.ad_title.is_empty());
    assert_eq!(meta.impression_count, 0);
}

fn ad_break(vast: &str) -> String {
    format!("<v:AdBreak><v:AdSource><v:VASTAdData>{vast}</v:VASTAdData></v:AdSource><v:TrackingEvents><v:Tracking event='breakStart'/></v:TrackingEvents></v:AdBreak>")
}

fn vmap(breaks: &str) -> String {
    format!("<v:VMAP version='1.0' xmlns:v='http://www.iab.net/videosuite/vmap'>{breaks}</v:VMAP>")
}

#[test]
fn vmap_collects_only_embedded_ads_and_resets_each_vast_version() {
    let first = ad_break(&legacy("3.0", "Wrapper", VERIFICATION).replace(
        "<Wrapper>",
        "<Wrapper><VASTAdTagURI>https://example.org/old</VASTAdTagURI><Impression/>",
    ));
    let last = ad_break(&legacy("4.2", "InLine", VERIFICATION).replace(
        "<InLine>", "<InLine><AdTitle>A &amp; B</AdTitle><Impression/><MediaFile type='video/mp4'>https://example.org/video</MediaFile>"));
    let meta = inspect_document(&vmap(&(first + &last)));
    assert_eq!(meta.ad_type, InspectAdType::InLine);
    assert_eq!(meta.ad_title, "A & B");
    assert_eq!(meta.wrapper_uri, None);
    assert_eq!(meta.impression_count, 2);
    assert_eq!(meta.tracking_event_count, 2);
    assert_eq!(meta.media_files.len(), 1);
}

#[test]
fn vmap_does_not_follow_schedule_urls_or_search_private_data() {
    let fake = legacy("2.0", "Wrapper", VERIFICATION);
    let xml = vmap(&format!("<v:AdBreak><v:AdSource><v:AdTagURI>https://example.org/schedule</v:AdTagURI><v:CustomAdData>{fake}</v:CustomAdData></v:AdSource></v:AdBreak><v:Extensions>{}</v:Extensions>", ad_break(&fake)));
    assert_eq!(inspect_document(&xml), InspectDocumentMeta::default());
}

#[test]
fn vmap_wrapper_uses_only_its_direct_uri() {
    let xml = vmap(&ad_break("<VAST version='3.0'><Ad><Wrapper><VASTAdTagURI>https://example.org/?x=1&amp;y=2</VASTAdTagURI><Impression>https://example.org/pixel</Impression></Wrapper></Ad></VAST>"));
    let meta = inspect_document(&xml);
    assert_eq!(meta.ad_type, InspectAdType::Wrapper);
    assert_eq!(
        meta.wrapper_uri.as_deref(),
        Some("https://example.org/?x=1&y=2")
    );
    assert_eq!(meta.tracking_event_count, 0);
}

#[test]
fn daast_collects_audio_metadata() {
    let xml = "<DAAST version='1.0'><Ad><InLine><AdTitle>Audio</AdTitle><Impression/><Creatives><Creative><Linear><Duration>00:00:15</Duration><TrackingEvents><Tracking event='start'/></TrackingEvents><MediaFiles><MediaFile type='audio/mpeg'>https://example.org/ad.mp3</MediaFile></MediaFiles></Linear></Creative></Creatives></InLine></Ad></DAAST>";
    let meta = inspect_document(xml);
    assert_eq!(meta.ad_type, InspectAdType::InLine);
    assert_eq!(meta.ad_title, "Audio");
    assert_eq!(meta.impression_count, 1);
    assert_eq!(meta.tracking_event_count, 1);
    assert_eq!(meta.duration, "00:00:15");
    assert_eq!(meta.media_files[0].mime_type, "audio/mpeg");
}

#[test]
fn daast_redirect_requires_one_direct_daast_uri() {
    let wrap = |uri: &str| {
        format!("<DAAST version='1.0'><Ad><Wrapper>{uri}<VASTAdTagURI>https://example.org/video</VASTAdTagURI><Impression>https://example.org/pixel</Impression></Wrapper></Ad></DAAST>")
    };
    let uri = "<DAASTAdTagURI>https://example.org/?x=1&amp;y=2</DAASTAdTagURI>";
    let meta = inspect_document(&wrap(uri));
    assert_eq!(meta.ad_type, InspectAdType::Wrapper);
    assert_eq!(
        meta.wrapper_uri.as_deref(),
        Some("https://example.org/?x=1&y=2")
    );
    for xml in [
        wrap(""),
        wrap("<DAASTAdTagURI/>"),
        wrap(&uri.repeat(2)),
        wrap(&format!("<Other>{uri}</Other>")),
    ] {
        assert_eq!(inspect_document(&xml).wrapper_uri, None);
    }
}

#[test]
fn malformed_document_attributes_cannot_supply_redirects() {
    let vast = "<VAST version='3.0'><Ad><Wrapper><VASTAdTagURI>https://example.org/ad</VASTAdTagURI></Wrapper></Ad></VAST>";
    let broken = vast.replace("version='3.0'", r#"version=\"3.0\""#);
    for xml in [
        vast.replace("version='3.0'", "version=3.0"),
        broken.replace("VAST", "DAAST"),
        vmap(&ad_break(&broken)),
        vmap(&ad_break(vast)).replace("version='1.0'", "version='1.0' version='1.0'"),
    ] {
        assert_eq!(inspect_document(&xml), InspectDocumentMeta::default());
    }
}

#[test]
fn escaped_vast_must_decode_to_well_formed_xml() {
    let escaped = r#"<VAST version=\"3.0\">\n<Ad><Wrapper><VASTAdTagURI>https://example.org/ad</VASTAdTagURI></Wrapper></Ad></VAST>"#;
    assert_eq!(
        inspect_document(escaped).wrapper_uri.as_deref(),
        Some("https://example.org/ad")
    );
    let broken = escaped.replace("<Ad>", "<Ad id=broken>");
    assert_eq!(inspect_document(&broken), InspectDocumentMeta::default());
}
