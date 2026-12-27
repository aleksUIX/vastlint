//! Security rules.
//!
//! Flags HTTP URLs in contexts where HTTPS is strongly expected: media files,
//! impression pixels, and tracking URLs. Also flags bare non-URL content where
//! a URL is required.

use super::emit;
use crate::parse::{Node, VastDocument};
use crate::{DetectedVersion, Issue, Severity, ValidationContext};

pub(crate) const URL_ELEMENTS: &[&str] = &[
    "Impression",
    "Error",
    "ClickThrough",
    "ClickTracking",
    "CustomClick",
    "IconClickThrough",
    "IconClickTracking",
    "IconViewTracking",
    "NonLinearClickThrough",
    "NonLinearClickTracking",
    "CompanionClickThrough",
    "CompanionClickTracking",
    "Viewable",
    "NotViewable",
    "ViewUndetermined",
    "VASTAdTagURI",
];

pub(crate) fn is_http_url(value: &str) -> bool {
    value
        .get(..7)
        .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
}

pub fn check(
    doc: &VastDocument,
    _version: &DetectedVersion,
    ctx: &ValidationContext,
    issues: &mut Vec<Issue>,
) {
    let Some(vast) = doc.vast_root() else { return };

    for (ad_idx, ad) in vast.children_named("Ad").enumerate() {
        let ad_path = format!("/VAST/Ad[{}]", ad_idx);

        if let Some(inline) = ad.child("InLine") {
            check_url_elements(inline, &mut format!("{}/InLine", ad_path), ctx, issues);
        }
        if let Some(wrapper) = ad.child("Wrapper") {
            check_url_elements(wrapper, &mut format!("{}/Wrapper", ad_path), ctx, issues);
        }
    }
}

/// Recursively check all known URL-bearing elements within a subtree.
fn check_url_elements(
    node: &Node,
    path: &mut String,
    ctx: &ValidationContext,
    issues: &mut Vec<Issue>,
) {
    maybe_warn_on_non_cdata_uri(node, path, ctx, issues);

    // Check MediaFile URLs.
    if node.name == "MediaFile" {
        check_url_value(&node.text, path, ctx, issues);
        // VAST-2.0-mediafile-https
        // Info: media files should be served over HTTPS in modern environments.
        if is_http_url(&node.text) {
            emit(
                ctx,
                issues,
                "VAST-2.0-mediafile-https",
                Severity::Warning,
                "<MediaFile> URL uses HTTP instead of HTTPS — may be blocked in secure contexts",
                Some(path.to_owned()),
                "IAB VAST 2.0 §2.3.5.2",
                Some(node),
            )
        }
    }

    // Check Tracking elements (event-based pixels).
    if node.name == "Tracking" {
        check_url_value(&node.text, path, ctx, issues);
        if is_http_url(&node.text) {
            emit(
                ctx,
                issues,
                "VAST-2.0-tracking-https",
                Severity::Warning,
                "Tracking URL uses HTTP instead of HTTPS — may be blocked in secure contexts",
                Some(path.to_owned()),
                "IAB VAST 2.0 §2",
                Some(node),
            )
        }
    }

    // Check named URL elements.
    if URL_ELEMENTS.contains(&node.name.as_str()) {
        check_url_value(&node.text, path, ctx, issues);
        if is_http_url(&node.text) {
            emit(
                ctx,
                issues,
                "VAST-2.0-tracking-https",
                Severity::Warning,
                "Tracking/click URL uses HTTP instead of HTTPS — may be blocked in secure contexts",
                Some(path.to_owned()),
                "IAB VAST 2.0 §2",
                Some(node),
            )
        }
    }

    // Recurse.
    for (i, child) in node.children.iter().enumerate() {
        use std::fmt::Write;
        let n = path.len();
        write!(path, "/{}[{}]", child.name, i).unwrap();
        check_url_elements(child, path, ctx, issues);
        path.truncate(n);
    }
}

fn maybe_warn_on_non_cdata_uri(
    node: &Node,
    path: &str,
    ctx: &ValidationContext,
    issues: &mut Vec<Issue>,
) {
    if !node.children.is_empty() || node.text.is_empty() || node.text_has_cdata {
        return;
    }

    if !looks_like_uri(&node.text) {
        return;
    }

    emit(
        ctx,
        issues,
        "VAST-2.0-url-cdata",
        Severity::Warning,
        "URI value is not wrapped in CDATA",
        Some(path.to_owned()),
        "IAB VAST 2.0 §2",
        Some(node),
    );
}

/// Check that a string is a plausible URL (not empty, starts with a known
/// scheme). Uses the `url` crate for full parse validation.
pub(super) fn check_url_value(
    value: &str,
    path: &str,
    ctx: &ValidationContext,
    issues: &mut Vec<Issue>,
) {
    if value.is_empty() {
        emit(
            ctx,
            issues,
            "VAST-2.0-url-empty",
            Severity::Error,
            "URL field is empty — expected a URI",
            Some(path.to_owned()),
            "IAB VAST 2.0 §2",
            None,
        );
        return;
    }

    // Allow data: URIs (valid in InteractiveCreativeFile per VAST 4.3).
    if value.starts_with("data:") {
        return;
    }

    // Allow about:blank (valid placeholder per spec for Impression elements).
    if value == "about:blank" {
        return;
    }

    if !looks_like_uri(value) {
        emit(
            ctx,
            issues,
            "VAST-2.0-url-invalid",
            Severity::Warning,
            "URL field does not appear to be a valid URI",
            Some(path.to_owned()),
            "IAB VAST 2.0 §2",
            None,
        )
    }
}

fn looks_like_uri(value: &str) -> bool {
    if value.is_empty() {
        return false;
    }

    if value.starts_with("data:") || value == "about:blank" {
        return true;
    }

    url::Url::parse(value).is_ok()
}
