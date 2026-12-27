//! Automatic repair of common VAST XML issues.
//!
//! [`fix`] and [`fix_with_context`] apply deterministic, format-preserving
//! rewrites to the raw XML string, then re-validate. Comments, CDATA,
//! processing instructions, and whitespace are kept.
//!
//! # What gets fixed
//!
//! Only issues with a single unambiguous correct form are auto-repaired:
//!
//! - **HTTP → HTTPS** in URL text, case-insensitive (`http://`, `HTTP://`).
//!   `https://` is not rewritten. Applied against `<MediaFile>`, tracking
//!   URL elements, and SIMID `<InteractiveCreativeFile>` / `<IFrameResource>`.
//! - **SIMID `apiFramework`** near-miss values (`simid`, `Simid`, `"SIMID "`)
//!   rewritten to exactly `SIMID`.
//! - **SIMID `variableDuration`** true-intent values (`yes`, `1`, `True`)
//!   rewritten to `true`. `false` and other values are left alone.
//! - **Missing SIMID `type`** on `<InteractiveCreativeFile>` or SIMID
//!   `<IFrameResource>`: insert `type="text/html"` only when `type` is absent.
//!   An existing MIME (`application/javascript`) is not rewritten.
//! - **Deprecated `conditionalAd` attribute** removed from `<Ad>` elements.
//!
//! Issues that require human judgment (missing required elements, `javascript:`
//! URLs, structural problems) are left untouched and appear in
//! [`FixResult::remaining`].
//!
//! # Example
//!
//! ```rust
//! let xml = r#"<VAST version="4.2">
//!   <Ad><InLine>
//!     <AdSystem>Demo</AdSystem>
//!     <AdTitle>Ad</AdTitle>
//!     <Impression>http://track.example.com/imp</Impression>
//!     <Creatives>
//!       <Creative>
//!         <Linear>
//!           <Duration>00:00:15</Duration>
//!           <MediaFiles>
//!             <MediaFile delivery="progressive" type="video/mp4"
//!                        width="640" height="360">
//!               http://cdn.example.com/ad.mp4
//!             </MediaFile>
//!           </MediaFiles>
//!         </Linear>
//!       </Creative>
//!     </Creatives>
//!   </InLine></Ad>
//! </VAST>"#;
//!
//! let result = vastlint_core::fix(xml);
//! assert!(result.applied.iter().any(|f| f.rule_id == "VAST-2.0-mediafile-https"));
//! // The repaired XML has https:// URLs.
//! assert!(result.xml.contains("https://cdn.example.com/ad.mp4"));
//! ```

use crate::parse::Node;
use crate::rules::security::{is_http_url, URL_ELEMENTS};
use crate::{Issue, ValidationContext};

// ── Public types ──────────────────────────────────────────────────────────────

/// A single fix that was successfully applied to the document.
#[derive(Debug, Clone)]
pub struct AppliedFix {
    /// The rule ID this fix addresses, e.g. `"VAST-2.0-mediafile-https"`.
    pub rule_id: &'static str,
    /// Human-readable description of what was changed.
    pub description: String,
    /// XPath-like path to the element that was modified.
    pub path: String,
}

/// The result of a [`fix`] or [`fix_with_context`] call.
#[derive(Debug)]
pub struct FixResult {
    /// The repaired VAST XML. Formatting, comments, and CDATA are preserved.
    pub xml: String,
    /// All fixes that were successfully applied, in document order.
    pub applied: Vec<AppliedFix>,
    /// Issues that remain after all fixes were applied. These require manual
    /// intervention.
    pub remaining: Vec<Issue>,
}

// ── Entry points ──────────────────────────────────────────────────────────────

/// Fix a VAST XML string using default settings.
///
/// Applies all deterministic fixes and returns the repaired XML, a list of
/// what was changed, and any issues that could not be automatically repaired.
///
/// For the list of fixable rules, see the module-level documentation.
pub fn fix(input: &str) -> FixResult {
    fix_with_context(input, ValidationContext::default())
}

/// Fix a VAST XML string with caller-supplied context.
///
/// Use this when you need to declare wrapper chain depth or override rule
/// severity. For simple repair, prefer [`fix`].
pub fn fix_with_context(input: &str, context: ValidationContext) -> FixResult {
    let doc = crate::parse::parse(input);
    let mut applied = Vec::new();
    let mut edits = Edits::default();
    let xml = if doc.parse_error.is_none() && rewrite(input, &doc.root, &mut edits) {
        std::mem::take(&mut edits.xml)
    } else {
        // Never commit a partial repair when the source and tree disagree.
        edits = Edits::default();
        input.to_owned()
    };
    let hits = edits.http;
    if hits.mediafile > 0 {
        applied.push(AppliedFix {
            rule_id: "VAST-2.0-mediafile-https",
            description: format!("Upgraded {} HTTP URL(s) to HTTPS", hits.mediafile),
            path: "/VAST".to_owned(),
        });
    }
    if hits.tracking > 0 {
        applied.push(AppliedFix {
            rule_id: "VAST-2.0-tracking-https",
            description: format!("Upgraded {} HTTP URL(s) to HTTPS", hits.tracking),
            path: "/VAST".to_owned(),
        });
    }
    if hits.simid_icf > 0 {
        applied.push(AppliedFix {
            rule_id: "SIMID-1.0-simid-url-https",
            description: format!(
                "Upgraded {} SIMID InteractiveCreativeFile URL(s) from HTTP to HTTPS",
                hits.simid_icf
            ),
            path: "/VAST".to_owned(),
        });
    }
    if hits.simid_iframe > 0 {
        applied.push(AppliedFix {
            rule_id: "SIMID-1.1-iframe-simid-url-https",
            description: format!(
                "Upgraded {} SIMID IFrameResource URL(s) from HTTP to HTTPS",
                hits.simid_iframe
            ),
            path: "/VAST".to_owned(),
        });
    }
    let tag_fixes = edits.simid;
    if tag_fixes.apiframework > 0 {
        applied.push(AppliedFix {
            rule_id: "SIMID-1.0-simid-apiframework-case",
            description: format!(
                "Rewrote apiFramework to SIMID on {} element(s)",
                tag_fixes.apiframework
            ),
            path: "/VAST".to_owned(),
        });
    }
    if tag_fixes.variable_duration > 0 {
        applied.push(AppliedFix {
            rule_id: "SIMID-1.0-simid-variable-duration-value",
            description: format!(
                "Rewrote variableDuration to true on {} InteractiveCreativeFile element(s)",
                tag_fixes.variable_duration
            ),
            path: "/VAST".to_owned(),
        });
    }
    if tag_fixes.icf_type > 0 {
        applied.push(AppliedFix {
            rule_id: "SIMID-1.0-simid-type-required",
            description: format!(
                "Added type=\"text/html\" on {} SIMID InteractiveCreativeFile element(s)",
                tag_fixes.icf_type
            ),
            path: "/VAST".to_owned(),
        });
    }
    if tag_fixes.iframe_type > 0 {
        applied.push(AppliedFix {
            rule_id: "SIMID-1.1-iframe-simid-type-required",
            description: format!(
                "Added type=\"text/html\" on {} SIMID IFrameResource element(s)",
                tag_fixes.iframe_type
            ),
            path: "/VAST".to_owned(),
        });
    }
    if edits.conditional_ad {
        applied.push(AppliedFix {
            rule_id: "VAST-4.0-conditionalad",
            description: "Removed deprecated conditionalAd attribute from <Ad>".to_owned(),
            path: "/VAST".to_owned(),
        });
    }

    let remaining = crate::validate_with_context(&xml, context).issues;

    FixResult {
        xml,
        applied,
        remaining,
    }
}

// ── HTTP scheme ───────────────────────────────────────────────────────────────

#[derive(Default)]
struct HttpHits {
    mediafile: usize,
    tracking: usize,
    simid_icf: usize,
    simid_iframe: usize,
}

impl HttpHits {
    fn target(&mut self, node: &Node, inherited_simid: bool) -> Option<&mut usize> {
        if !node.children.is_empty() || !is_http_url(&node.text) {
            return None;
        }
        match node.name.as_str() {
            "MediaFile" => Some(&mut self.mediafile),
            "InteractiveCreativeFile" if is_simid_intent(node.attr("apiFramework")) => {
                Some(&mut self.simid_icf)
            }
            "IFrameResource" if inherited_simid || is_simid_intent(node.attr("apiFramework")) => {
                Some(&mut self.simid_iframe)
            }
            "Tracking" => Some(&mut self.tracking),
            name if URL_ELEMENTS.contains(&name) => Some(&mut self.tracking),
            _ => None,
        }
    }
}

#[derive(Default)]
struct SimidTagFixes {
    apiframework: usize,
    variable_duration: usize,
    icf_type: usize,
    iframe_type: usize,
}

#[derive(Default)]
struct Edits {
    xml: String,
    http: HttpHits,
    simid: SimidTagFixes,
    conditional_ad: bool,
}

// Walk the lossless source and parsed elements together. The tree decides
// which values may change. The scanner preserves original quoting and CDATA.
fn rewrite(xml: &str, root: &Node, edits: &mut Edits) -> bool {
    edits.xml.reserve(xml.len());
    let mut stack = Vec::new();
    let mut children = std::slice::from_ref(root).iter();
    let mut opaque = false;
    let mut url: Option<&mut usize> = None;
    for piece in Scanner::new(xml) {
        match piece {
            XmlPiece::Start(tag) => {
                let Some(node) = children.next() else {
                    return false;
                };
                if node.name != tag.local_name {
                    return false;
                }
                let parent: Option<&Node> = stack.last().map(|&(node, _, _)| node);
                let skip = opaque
                    || node.foreign_root_child
                    || matches!(tag.local_name, "HTMLResource" | "AdParameters")
                    || (matches!(tag.local_name, "Extension" | "CreativeExtension")
                        && !node.is_standardised_iab_extension()
                        && crate::extensions::ctv_extension_type(node).is_none());
                let in_nonlinear = parent.filter(|p| p.name == "NonLinear");
                let inherited =
                    in_nonlinear.is_some_and(|p| is_simid_intent(p.attr("apiFramework")));
                if skip {
                    edits.xml.push_str(tag.raw);
                } else if tag.local_name == "Ad" && node.attr("conditionalAd").is_some() {
                    let clean = remove_conditional_ad_attr(tag.raw);
                    edits.conditional_ad |= clean != tag.raw;
                    edits.xml.push_str(&clean);
                } else if matches!(
                    tag.local_name,
                    "InteractiveCreativeFile" | "NonLinear" | "IFrameResource"
                ) {
                    let (rewritten, stats) = rewrite_start_tag(
                        tag.raw,
                        tag.local_name,
                        inherited,
                        in_nonlinear.is_some(),
                    );
                    edits.simid.apiframework += usize::from(stats.apiframework);
                    edits.simid.variable_duration += usize::from(stats.variable_duration);
                    edits.simid.icf_type += usize::from(stats.icf_type);
                    edits.simid.iframe_type += usize::from(stats.iframe_type);
                    edits.xml.push_str(&rewritten);
                } else {
                    edits.xml.push_str(tag.raw);
                }
                if !tag.self_closing {
                    stack.push((node, children, opaque));
                    children = node.children.iter();
                    opaque = skip;
                    url = if skip {
                        None
                    } else {
                        edits.http.target(node, inherited)
                    };
                }
            }
            XmlPiece::End { local_name, raw } => {
                let Some((node, siblings, was_opaque)) = stack.pop() else {
                    return false;
                };
                if node.name != local_name || children.len() != 0 {
                    return false;
                }
                children = siblings;
                opaque = was_opaque;
                url = None;
                edits.xml.push_str(raw);
            }
            XmlPiece::Other(raw) => {
                // Only the first nonblank text may start a URL. Never
                // change a nested redirect parameter in a later segment.
                if url.is_some() && !raw.starts_with("<!--") && !raw.starts_with("<?") {
                    let text = raw
                        .strip_prefix("<![CDATA[")
                        .and_then(|s| s.strip_suffix("]]>"))
                        .unwrap_or(raw);
                    let trimmed = text.trim_start();
                    if !trimmed.is_empty() {
                        if let Some(count) = url.take().filter(|_| is_http_url(trimmed)) {
                            let start = if raw.starts_with("<![CDATA[") { 9 } else { 0 }
                                + text.len()
                                - trimmed.len();
                            edits.xml.push_str(&raw[..start]);
                            edits.xml.push_str("https://");
                            edits.xml.push_str(&raw[start + 7..]);
                            *count += 1;
                            continue;
                        }
                    }
                }
                edits.xml.push_str(raw);
            }
        }
    }
    stack.is_empty() && children.len() == 0
}

#[derive(Default)]
struct TagFixStats {
    apiframework: bool,
    variable_duration: bool,
    icf_type: bool,
    iframe_type: bool,
}

fn rewrite_start_tag(
    raw: &str,
    local_name: &str,
    in_simid_nonlinear: bool,
    inside_nonlinear: bool,
) -> (String, TagFixStats) {
    let mut tag = raw.to_owned();
    let mut stats = TagFixStats::default();

    if attr_value(&tag, "apiFramework").is_some_and(is_simid_near_miss_value) {
        tag = set_quoted_attr_value(&tag, "apiFramework", "SIMID");
        stats.apiframework = true;
    }

    let simid = is_simid_intent(attr_value(&tag, "apiFramework"));

    if local_name == "InteractiveCreativeFile" && simid {
        if attr_value(&tag, "variableDuration").is_some_and(is_true_intent) {
            tag = set_quoted_attr_value(&tag, "variableDuration", "true");
            stats.variable_duration = true;
        }
        if !has_attr(&tag, "type") {
            tag = insert_attr_before_close(&tag, "type=\"text/html\"");
            stats.icf_type = true;
        }
    }

    if local_name == "IFrameResource"
        && inside_nonlinear
        && (simid || in_simid_nonlinear)
        && !has_attr(&tag, "type")
    {
        tag = insert_attr_before_close(&tag, "type=\"text/html\"");
        stats.iframe_type = true;
    }

    (tag, stats)
}

fn is_simid_intent(api: Option<&str>) -> bool {
    api.is_some_and(|v| v.trim().eq_ignore_ascii_case("SIMID"))
}

fn is_simid_near_miss_value(v: &str) -> bool {
    v != "SIMID" && v.trim().eq_ignore_ascii_case("SIMID")
}

fn is_true_intent(v: &str) -> bool {
    let t = v.trim();
    t.eq_ignore_ascii_case("yes") || t == "1" || (t.eq_ignore_ascii_case("true") && t != "true")
}

// ── Opening-tag attribute helpers ─────────────────────────────────────────────

struct AttrSpan<'a> {
    name_start: usize,
    name: &'a str,
    value: &'a str,
    value_range: std::ops::Range<usize>,
    quoted: bool,
}

fn attrs_in(raw: &str) -> Vec<AttrSpan<'_>> {
    let mut out = Vec::new();
    if !raw.starts_with('<') {
        return out;
    }
    let mut i = 1;
    let name_len = scan_name(&raw[i..]);
    if name_len == 0 {
        return out;
    }
    i += name_len;

    while i < raw.len() {
        i = skip_ws(raw, i);
        if i >= raw.len() {
            break;
        }
        let b = raw.as_bytes()[i];
        if b == b'>' || b == b'/' {
            break;
        }
        let name_start = i;
        let name_len = scan_name(&raw[i..]);
        if name_len == 0 {
            break;
        }
        let name = &raw[name_start..name_start + name_len];
        i = name_start + name_len;
        i = skip_ws(raw, i);
        if i >= raw.len() || raw.as_bytes()[i] != b'=' {
            out.push(AttrSpan {
                name_start,
                name,
                value: "",
                value_range: i..i,
                quoted: false,
            });
            continue;
        }
        i += 1;
        i = skip_ws(raw, i);
        if i >= raw.len() {
            break;
        }
        let quote = raw.as_bytes()[i];
        if quote == b'"' || quote == b'\'' {
            let val_start = i + 1;
            let rest = &raw[val_start..];
            let close = rest.find(quote as char).unwrap_or(rest.len());
            let val_end = val_start + close;
            out.push(AttrSpan {
                name_start,
                name,
                value: &raw[val_start..val_end],
                value_range: val_start..val_end,
                quoted: true,
            });
            i = val_end + 1;
        } else {
            let val_start = i;
            while i < raw.len() {
                let b = raw.as_bytes()[i];
                if b.is_ascii_whitespace() || b == b'>' || b == b'/' {
                    break;
                }
                i += 1;
            }
            out.push(AttrSpan {
                name_start,
                name,
                value: &raw[val_start..i],
                value_range: val_start..i,
                quoted: false,
            });
        }
    }
    out
}

fn has_attr(raw: &str, name: &str) -> bool {
    attrs_in(raw).iter().any(|a| a.name == name)
}

fn attr_value<'a>(raw: &'a str, name: &str) -> Option<&'a str> {
    attrs_in(raw)
        .into_iter()
        .find(|a| a.name == name)
        .map(|a| a.value)
}

fn set_quoted_attr_value(raw: &str, name: &str, new_value: &str) -> String {
    let Some(attr) = attrs_in(raw)
        .into_iter()
        .find(|a| a.name == name && a.quoted)
    else {
        return raw.to_owned();
    };
    let mut out = String::with_capacity(raw.len() + new_value.len());
    out.push_str(&raw[..attr.value_range.start]);
    out.push_str(new_value);
    out.push_str(&raw[attr.value_range.end..]);
    out
}

fn insert_attr_before_close(raw: &str, attr: &str) -> String {
    let Some(gt) = raw.rfind('>') else {
        return raw.to_owned();
    };
    let before = &raw[..gt];
    let trimmed_len = before.trim_end().len();
    let cut = if trimmed_len > 0 && raw.as_bytes()[trimmed_len - 1] == b'/' {
        trimmed_len - 1
    } else {
        gt
    };
    let mut out = String::with_capacity(raw.len() + attr.len() + 1);
    out.push_str(&raw[..cut]);
    if !out.ends_with(|c: char| c.is_whitespace()) {
        out.push(' ');
    }
    out.push_str(attr);
    out.push_str(&raw[cut..]);
    out
}

fn skip_ws(s: &str, mut i: usize) -> usize {
    while i < s.len() {
        match s.as_bytes()[i] {
            b' ' | b'\t' | b'\n' | b'\r' => i += 1,
            _ => break,
        }
    }
    i
}

fn scan_name(s: &str) -> usize {
    s.bytes().take_while(|&b| is_name_byte(b)).count()
}

fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':' | b'.')
}

fn is_name_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b':'
}

fn local_name(prefixed: &str) -> &str {
    match prefixed.rfind(':') {
        Some(i) => &prefixed[i + 1..],
        None => prefixed,
    }
}

// ── Markup scanner (skips CDATA, comments, PIs) ───────────────────────────────

enum XmlPiece<'a> {
    Start(StartTag<'a>),
    End { local_name: &'a str, raw: &'a str },
    Other(&'a str),
}

struct StartTag<'a> {
    raw: &'a str,
    local_name: &'a str,
    self_closing: bool,
}

struct Scanner<'a> {
    xml: &'a str,
    i: usize,
}

impl<'a> Scanner<'a> {
    fn new(xml: &'a str) -> Self {
        Self { xml, i: 0 }
    }

    fn take_to(&mut self, start: usize, marker: &str) -> XmlPiece<'a> {
        if let Some(rel) = self.xml[self.i..].find(marker) {
            self.i += rel + marker.len();
        } else {
            self.i = self.xml.len();
        }
        XmlPiece::Other(&self.xml[start..self.i])
    }

    fn try_end_tag(&mut self) -> Option<XmlPiece<'a>> {
        let start = self.i;
        let rest = &self.xml[start..];
        if !rest.starts_with("</") {
            return None;
        }
        let mut i = start + 2;
        i = skip_ws(self.xml, i);
        let name_len = scan_name(&self.xml[i..]);
        if name_len == 0 {
            return None;
        }
        let name = &self.xml[i..i + name_len];
        i += name_len;
        i = skip_ws(self.xml, i);
        if i >= self.xml.len() || self.xml.as_bytes()[i] != b'>' {
            return None;
        }
        i += 1;
        self.i = i;
        Some(XmlPiece::End {
            local_name: local_name(name),
            raw: &self.xml[start..i],
        })
    }

    fn try_start_tag(&mut self) -> Option<XmlPiece<'a>> {
        let start = self.i;
        let rest = &self.xml[start..];
        if rest.len() < 2 || rest.as_bytes()[0] != b'<' || !is_name_start(rest.as_bytes()[1]) {
            return None;
        }
        let end = find_tag_close(self.xml, start + 1)?;
        let raw = &self.xml[start..end];
        let name_start = 1;
        let name_len = scan_name(&raw[name_start..]);
        if name_len == 0 {
            return None;
        }
        let name = &raw[name_start..name_start + name_len];
        let inner = &raw[..raw.len() - 1];
        let self_closing = inner.trim_end().ends_with('/');
        self.i = end;
        Some(XmlPiece::Start(StartTag {
            raw,
            local_name: local_name(name),
            self_closing,
        }))
    }
}

impl<'a> Iterator for Scanner<'a> {
    type Item = XmlPiece<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.i >= self.xml.len() {
            return None;
        }
        let rest = &self.xml[self.i..];
        if rest.starts_with('<') {
            if rest.starts_with("<![CDATA[") {
                let start = self.i;
                self.i += 9;
                return Some(self.take_to(start, "]]>"));
            }
            if rest.starts_with("<!--") {
                let start = self.i;
                self.i += 4;
                return Some(self.take_to(start, "-->"));
            }
            if rest.starts_with("<?") {
                let start = self.i;
                self.i += 2;
                return Some(self.take_to(start, "?>"));
            }
            if rest.starts_with("<!") {
                let start = self.i;
                self.i += 2;
                return Some(self.take_to(start, ">"));
            }
            if rest.starts_with("</") {
                if let Some(piece) = self.try_end_tag() {
                    return Some(piece);
                }
            } else if let Some(piece) = self.try_start_tag() {
                return Some(piece);
            }
            let start = self.i;
            self.i += 1;
            return Some(XmlPiece::Other(&self.xml[start..self.i]));
        }
        let start = self.i;
        if let Some(rel) = rest.find('<') {
            self.i += rel;
        } else {
            self.i = self.xml.len();
        }
        Some(XmlPiece::Other(&self.xml[start..self.i]))
    }
}

fn find_tag_close(xml: &str, mut i: usize) -> Option<usize> {
    let mut quote: Option<u8> = None;
    while i < xml.len() {
        let b = xml.as_bytes()[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        if b == b'"' || b == b'\'' {
            quote = Some(b);
            i += 1;
            continue;
        }
        if b == b'>' {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

fn remove_conditional_ad_attr(raw: &str) -> String {
    let Some(attr) = attrs_in(raw)
        .into_iter()
        .find(|a| a.name == "conditionalAd" && a.quoted)
    else {
        return raw.to_owned();
    };
    let before = raw[..attr.name_start].trim_end_matches([' ', '\t']);
    format!("{}{}", before, &raw[attr.value_range.end + 1..])
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    const HTTP_VAST: &str = r#"<VAST version="4.2">
  <Ad id="1"><InLine>
    <AdSystem>Demo</AdSystem>
    <AdTitle>Test</AdTitle>
    <AdServingId>sid-1</AdServingId>
    <Impression>http://track.example.com/imp</Impression>
    <Creatives>
      <Creative>
        <UniversalAdId idRegistry="ad-id.org">UID-1</UniversalAdId>
        <Linear>
          <Duration>00:00:30</Duration>
          <MediaFiles>
            <MediaFile delivery="progressive" type="video/mp4"
                       width="1920" height="1080">
              http://cdn.example.com/ad.mp4
            </MediaFile>
          </MediaFiles>
        </Linear>
      </Creative>
    </Creatives>
  </InLine></Ad>
</VAST>"#;

    fn reconstruct(xml: &str) -> String {
        let mut out = String::new();
        for piece in Scanner::new(xml) {
            match piece {
                XmlPiece::Start(tag) => out.push_str(tag.raw),
                XmlPiece::End { raw, .. } => out.push_str(raw),
                XmlPiece::Other(s) => out.push_str(s),
            }
        }
        out
    }

    #[test]
    fn scanner_is_lossless() {
        let xml = include_str!("../tests/fixtures/valid_simid_linear.xml");
        assert_eq!(reconstruct(xml), xml);
        assert_eq!(reconstruct(HTTP_VAST), HTTP_VAST);
        let with_pi = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- c --><VAST/>";
        assert_eq!(reconstruct(with_pi), with_pi);
    }

    #[test]
    fn upgrades_mediafile_url_to_https() {
        let result = fix(HTTP_VAST);
        assert!(result.xml.contains("https://cdn.example.com/ad.mp4"));
        assert!(!result.xml.contains("http://cdn.example.com/ad.mp4"));
        assert!(result
            .applied
            .iter()
            .any(|f| f.rule_id == "VAST-2.0-mediafile-https"));
    }

    #[test]
    fn upgrades_impression_url_to_https() {
        let result = fix(HTTP_VAST);
        assert!(result.xml.contains("https://track.example.com/imp"));
        assert!(result
            .applied
            .iter()
            .any(|f| f.rule_id == "VAST-2.0-tracking-https"));
    }

    #[test]
    fn https_urls_are_not_modified() {
        let xml = HTTP_VAST.replace("http://cdn", "https://cdn");
        let result = fix(&xml);
        assert!(!result
            .applied
            .iter()
            .any(|f| f.rule_id == "VAST-2.0-mediafile-https"));
        assert!(result.xml.contains("https://cdn.example.com/ad.mp4"));
        assert!(!result.xml.contains("httpss://"));
    }

    #[test]
    fn removes_conditional_ad_attribute() {
        let xml = r#"<VAST version="4.1">
  <Ad id="1" conditionalAd="true"><InLine>
    <AdSystem>Demo</AdSystem>
    <AdTitle>Test</AdTitle>
    <AdServingId>sid-1</AdServingId>
    <Impression>https://t.example.com/imp</Impression>
    <Creatives/>
  </InLine></Ad>
</VAST>"#;
        let result = fix(xml);
        assert!(!result.xml.contains("conditionalAd"));
        assert!(result
            .applied
            .iter()
            .any(|f| f.rule_id == "VAST-4.0-conditionalad"));
    }

    #[test]
    fn repaired_xml_is_well_formed() {
        let result = fix(HTTP_VAST);
        let doc = crate::parse::parse(&result.xml);
        assert!(doc.parse_error.is_none(), "{:?}", doc.parse_error);
    }

    #[test]
    fn no_applied_fixes_on_clean_document() {
        let clean = HTTP_VAST
            .replace("http://cdn", "https://cdn")
            .replace("http://track", "https://track");
        let result = fix(&clean);
        assert!(result.applied.is_empty());
        assert_eq!(result.xml, clean);
    }

    #[test]
    fn fix_result_remaining_only_contains_unfixable_issues() {
        let result = fix(HTTP_VAST);
        let has_https_remaining = result
            .remaining
            .iter()
            .any(|i| i.id == "VAST-2.0-mediafile-https" || i.id == "VAST-2.0-tracking-https");
        assert!(!has_https_remaining);
    }

    #[test]
    fn does_not_insert_type_on_non_simid_icf() {
        let xml = include_str!("../tests/fixtures/warn_interactive_no_type_no_api.xml");
        let result = fix(xml);
        assert!(
            !result.xml.contains("type=\"text/html\""),
            "non-SIMID ICF must not get type inserted:\n{}",
            result.xml
        );
        assert!(!result
            .applied
            .iter()
            .any(|f| f.rule_id == "SIMID-1.0-simid-type-required"));
    }

    #[test]
    fn does_not_rewrite_existing_javascript_mime() {
        let xml = include_str!("../tests/fixtures/err_simid_type_javascript.xml");
        let result = fix(xml);
        assert!(result.xml.contains("type=\"application/javascript\""));
        assert!(!result.xml.contains("type=\"text/html\""));
        assert!(!result
            .applied
            .iter()
            .any(|f| f.rule_id == "SIMID-1.0-simid-type-required"));
        assert!(result
            .remaining
            .iter()
            .any(|i| i.id == "SIMID-1.0-simid-type-required"));
    }

    #[test]
    fn rewrites_variable_duration_true_intent_values() {
        for name in [
            "warn_simid_variable_duration.xml",
            "warn_simid_variable_duration_one.xml",
            "warn_simid_variable_duration_true_case.xml",
        ] {
            let xml = std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/fixtures")
                    .join(name),
            )
            .unwrap();
            let result = fix(&xml);
            assert!(
                result.xml.contains("variableDuration=\"true\""),
                "{name} should become true:\n{}",
                result.xml
            );
            assert!(result
                .applied
                .iter()
                .any(|f| f.rule_id == "SIMID-1.0-simid-variable-duration-value"));
        }
    }

    #[test]
    fn does_not_rewrite_variable_duration_false() {
        let xml = include_str!("../tests/fixtures/warn_simid_variable_duration_false.xml");
        let result = fix(xml);
        assert!(result.xml.contains("variableDuration=\"false\""));
        assert!(!result
            .applied
            .iter()
            .any(|f| f.rule_id == "SIMID-1.0-simid-variable-duration-value"));
    }

    #[test]
    fn upgrades_uppercase_http_scheme() {
        let xml = include_str!("../tests/fixtures/err_simid_url_https_uppercase.xml");
        let result = fix(xml);
        assert!(result
            .xml
            .contains("https://creative.example.com/simid.html"));
        assert!(!result.xml.to_ascii_lowercase().contains("http://creative"));
        assert!(result
            .applied
            .iter()
            .any(|f| f.rule_id == "SIMID-1.0-simid-url-https"));
    }
}
