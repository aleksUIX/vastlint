use vastlint_core::{validate, Severity, VastVersion};

fn tag(nonlinear: bool, payload: &str) -> String {
    let (xml, url) = if nonlinear {
        (
            include_str!("fixtures/ok_ctv_overlay_simid_4_4.xml"),
            "https://cdn.example.com/ad/nonlinear-simid.html",
        )
    } else {
        (
            include_str!("fixtures/valid_simid_linear.xml"),
            "https://creative.example.com/simid.html",
        )
    };
    xml.replace("version=\"4.1\"", "version=\"4.4\"")
        .replace(&format!("<![CDATA[{url}]]>"), payload)
}

#[test]
fn accepts_one_payload_in_both_creative_types() {
    assert!(!VastVersion::V4_4.is_draft());
    for nonlinear in [false, true] {
        for payload in [
            "https://cdn.example.org/ad.html",
            "data:text/html;base64,PGh0bWw+",
            "<!-- comment -->\n<HTMLResource><![CDATA[<html>ad</html>]]></HTMLResource><?test ok?>",
            "<HTMLResource>&lt;html&gt;ad&lt;/html&gt;</HTMLResource>",
            "<HTMLResource>&#xA0;</HTMLResource>",
        ] {
            let result = validate(&tag(nonlinear, payload));
            assert!(
                result.issues.iter().all(|i| i.severity != Severity::Error),
                "{payload}: {:?}",
                result.issues
            );
        }
    }
}

#[test]
fn rejects_bad_payload_on_the_file_in_both_creative_types() {
    for nonlinear in [false, true] {
        for payload in [
            "",
            "  <!-- no payload -->",
            "<HTMLResource/>",
            "<HTMLResource>\n&#x9;<![CDATA[ ]]></HTMLResource>",
            "https://example.org/ad<HTMLResource/>",
            "<HTMLResource>one</HTMLResource><![CDATA[https://example.org/ad]]>",
            "<HTMLResource>one</HTMLResource><HTMLResource>two</HTMLResource>",
            "&#xA0;<HTMLResource>one</HTMLResource>",
            "<HTMLResource><html/></HTMLResource>",
            "<StaticResource>one</StaticResource>",
            "<IFrameResource>one</IFrameResource>",
            "<x:HTMLResource xmlns:x='urn:vendor'>one</x:HTMLResource>",
            "<HTMLResource xmlns='urn:vendor'>one</HTMLResource>",
            "data:text/html,",
            "data:text/javascript,foo",
            "data:text/html",
            "garbage",
            "💡💡",
            "http://cdn.example.org/ad.html",
        ] {
            let result = validate(&tag(nonlinear, payload));
            let errors: Vec<_> = result
                .issues
                .iter()
                .filter(|i| i.severity == Severity::Error)
                .collect();
            assert_eq!(errors.len(), 1, "{payload}: {:?}", result.issues);
            let expected = match payload {
                "" | "  <!-- no payload -->" => "SIMID-1.0-simid-url-empty",
                "http://cdn.example.org/ad.html" => "SIMID-1.0-simid-url-https",
                "data:text/javascript,foo" => "SIMID-1.0-simid-url-data-html",
                _ => "VAST-4.4-simid-payload",
            };
            assert_eq!(errors[0].id, expected, "{payload}");
            assert!(
                errors[0]
                    .path
                    .as_deref()
                    .unwrap()
                    .ends_with("/InteractiveCreativeFile[0]"),
                "{payload}: {errors:?}"
            );
        }
    }
}

#[test]
fn resolves_the_vast_namespace_and_preserves_legacy_schema_rules() {
    let xml = tag(false, "<v:HTMLResource>ad</v:HTMLResource>").replace(
        "<VAST ",
        "<VAST xmlns='http://www.iab.com/VAST' xmlns:v='http://www.iab.com/VAST' ",
    );
    assert!(validate(&xml)
        .issues
        .iter()
        .all(|i| i.severity != Severity::Error));
    let old = xml.replace("version=\"4.4\"", "version=\"4.3\"");
    assert!(validate(&old)
        .issues
        .iter()
        .any(|i| i.id == "VAST-2.0-text-only-element"));
    let patch = xml.replace("version=\"4.4\"", "version=\"4.4.1\"");
    assert!(validate(&patch)
        .issues
        .iter()
        .any(|i| i.id == "VAST-2.0-root-version-value"));
}
