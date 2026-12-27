use vastlint_core::{fix, inspect_document, validate};

fn read(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/fixtures/{name}.xml",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn wrapper(uri: &str) -> String {
    read("valid_4.2").replace("<![CDATA[https://example.com/vast.xml]]>", uri)
}

fn has(xml: &str, id: &str) -> bool {
    validate(xml).issues.iter().any(|i| i.id == id)
}

#[test]
fn namespace_is_not_a_fetch_url() {
    let xml = read("valid_2.0").replace("<VAST ", "<VAST xmlns='http://www.iab.com/VAST' ");
    let r = fix(&xml);
    assert!(r.applied.is_empty());
    assert_eq!(r.xml, xml);
}

#[test]
fn preserve_inline_html() {
    let xml = simid("<![CDATA[<p>http://example.com</p>]]>");
    assert_eq!(fix(&xml).xml, xml);
}

#[test]
fn decode_wrapper_url() {
    assert_eq!(
        inspect_document(&wrapper("https://example.com/?a=1&amp;b=2"))
            .wrapper_uri
            .as_deref(),
        Some("https://example.com/?a=1&b=2")
    );
}

#[test]
fn do_not_use_an_impression_as_the_next_hop() {
    assert_eq!(inspect_document(&wrapper("")).wrapper_uri, None);
}

#[test]
fn ignore_vendor_media_type() {
    let xml = read("valid_2.0").replace(
        "type=\"video/mp4\"",
        "xmlns:v='urn:vendor' v:type='video/mp4'",
    );
    assert!(has(&xml, "VAST-2.0-mediafile-type"));
}

#[test]
fn attribute_order_is_immaterial() {
    let tag = |attrs: &str| read("valid_2.0").replace("version=\"2.0\"", attrs);
    let a = tag("xmlns:v='urn:vendor' v:version='9.9' version='2.0'");
    let b = tag("xmlns:v='urn:vendor' version='2.0' v:version='9.9'");
    assert_eq!(validate(&a).input_status, validate(&b).input_status);
}

fn simid(payload: &str) -> String {
    read("valid_simid_linear")
        .replace("version=\"4.1\"", "version=\"4.4\"")
        .replace(
            "<![CDATA[https://creative.example.com/simid.html]]>",
            &format!("<HTMLResource>{payload}</HTMLResource>"),
        )
}

fn vmap(v: &str) -> String {
    format!(
        r#"<vmap:VMAP xmlns:vmap="http://www.iab.net/videosuite/vmap" version="1.0"><vmap:AdBreak timeOffset="start" breakType="linear"><vmap:AdSource id="1"><vmap:VASTAdData>{}</vmap:VASTAdData></vmap:AdSource></vmap:AdBreak></vmap:VMAP>"#,
        &v[v.find("<VAST ").unwrap()..]
    )
}

#[test]
fn accept_inline_simid_inside_vmap() {
    let xml = simid("ad");
    assert!(!has(&xml, "VAST-4.4-simid-payload"));
    assert!(!has(&vmap(&xml), "VAST-4.4-simid-payload"));
}

#[test]
fn reject_foreign_simid_inside_vmap() {
    let xml = simid("ad").replace(
        "<HTMLResource>",
        "<HTMLResource xmlns='http://www.iab.net/videosuite/vmap'>",
    );
    assert!(has(&xml, "VAST-4.4-simid-payload"));
    assert!(has(&vmap(&xml), "VAST-4.4-simid-payload"));
}

#[test]
fn only_one_wrapper() {
    let xml = read("valid_4.2").replace("</Wrapper>", "</Wrapper><Wrapper/>");
    assert!(!validate(&xml).summary.is_valid());
}

#[test]
fn only_one_inline() {
    let xml = read("valid_2.0").replace("</InLine>", "</InLine><InLine/>");
    assert!(!validate(&xml).summary.is_valid());
}

#[test]
fn typo_is_not_a_no_ad_response() {
    assert!(!validate(r#"<VAST version="4.2"><Ads/></VAST>"#)
        .issues
        .is_empty());
}

#[test]
fn preserve_internal_whitespace() {
    let xml = read("valid_2.0").replace("00:00:30", "00:0&#32;0:30");
    assert!(has(&xml, "VAST-2.0-duration-format"));
}

#[test]
fn one_empty_uri_one_diagnostic() {
    assert_eq!(
        validate(&wrapper(""))
            .issues
            .iter()
            .filter(|i| i.id == "VAST-2.0-url-empty")
            .count(),
        1
    );
}

#[test]
fn mixed_case_http_warning() {
    let xml = read("valid_2.0").replace("https://example.com/video", "HtTp://example.com/video");
    assert!(has(&xml, "VAST-2.0-mediafile-https"));
}

#[test]
fn repair_only_changes_the_leading_scheme() {
    let xml = wrapper("<!-- http://comment --> <![CDATA[  HTtp://a.test/?to=http://b.test/ ]]>")
        .replace("<Wrapper>", "<Wrapper><!-- conditionalAd='true' -->")
        .replace("</Wrapper>", "<Extensions><Extension type='vendor'><Tracking>http://v.test/</Tracking></Extension></Extensions></Wrapper>");
    let result = fix(&xml);
    assert_eq!(result.xml, xml.replace("HTtp://a.test", "https://a.test"));
    assert_eq!(result.applied.len(), 1);
    assert_eq!(result.applied[0].rule_id, "VAST-2.0-tracking-https");
    assert!(fix(&result.xml).applied.is_empty());
}

#[test]
fn split_scheme_does_not_rewrite_later_query_text() {
    let xml = wrapper("ht<![CDATA[tp://a.test/?to=]]>http://b.test/");
    let result = fix(&xml);
    assert_eq!(result.xml, xml);
    assert!(result.applied.is_empty());
}

#[test]
fn invalid_xml_is_left_untouched() {
    let xml = wrapper("http://a.test/").replace("</Wrapper>", "");
    assert_eq!(fix(&xml).xml, xml);
    assert_eq!(inspect_document(&xml).wrapper_uri, None);
}

#[test]
fn inspect_decodes_adjacent_text_and_ignores_private_fields() {
    let xml = wrapper("https://a.test/?x=1&amp;<![CDATA[y=2]]>")
        .replace("Test AdServer","A &amp; B")
        .replace("</Wrapper>","<Extensions><Extension type='private'><VASTAdTagURI>https://b.test/</VASTAdTagURI></Extension></Extensions></Wrapper>");
    let meta = inspect_document(&xml);
    assert_eq!(meta.ad_system, "A & B");
    assert_eq!(meta.wrapper_uri.as_deref(), Some("https://a.test/?x=1&y=2"));
}

#[test]
fn ambiguous_wrapper_uri_is_not_followed() {
    let xml = wrapper("https://a.test/").replace(
        "</VASTAdTagURI>",
        "</VASTAdTagURI><VASTAdTagURI>https://b.test/</VASTAdTagURI>",
    );
    assert_eq!(inspect_document(&xml).wrapper_uri, None);
}

#[test]
fn root_rule_allows_empty_responses_and_foreign_metadata() {
    for body in [
        "",
        "<m:Meta xmlns:m='urn:meta'/>",
        "<Error>https://a.test/</Error>",
    ] {
        assert!(!has(
            &format!("<VAST version='4.2'>{body}</VAST>"),
            "VAST-2.0-root-unknown-child"
        ));
    }
    let res = validate("<VAST version='4.2'>\n<Ads/></VAST>");
    let issue = res
        .issues
        .iter()
        .find(|i| i.id == "VAST-2.0-root-unknown-child")
        .unwrap();
    assert_eq!(issue.line, Some(2));
    assert_eq!(issue.path.as_deref(), Some("/VAST/Ads"));
    assert!(!res.summary.is_valid());
}

#[test]
fn uppercase_tracking_and_verification_http_are_detected() {
    let xml = read("valid_4.3_with_verification")
        .replace(
            "https://example.com/impression",
            "HTTP://example.com/impression",
        )
        .replace("https://verification.", "HtTp://verification.");
    assert!(has(&xml, "VAST-2.0-tracking-https"));
    assert!(has(&xml, "VAST-4.1-js-resource-https"));
}

#[test]
fn embedded_vast_uses_its_own_default_namespace() {
    let xml = simid("test").replace("<VAST ", "<VAST xmlns='http://www.iab.com/VAST' ");
    assert!(!has(&vmap(&xml), "VAST-4.4-simid-payload"));
    assert!(has(
        &vmap(&xml.replace("<HTMLResource>", "<HTMLResource xmlns=''>")),
        "VAST-4.4-simid-payload"
    ));
}

#[test]
fn multiple_url_siblings_retain_distinct_paths() {
    let xml = wrapper("http://a.test/").replace("https://example.com/impression", "http://b.test/");
    let res = validate(&xml);
    let paths: Vec<_> = res
        .issues
        .iter()
        .filter(|i| i.id == "VAST-2.0-tracking-https")
        .map(|i| i.path.as_deref().unwrap())
        .collect();
    assert_eq!(
        paths,
        [
            "/VAST/Ad[0]/Wrapper/VASTAdTagURI[1]",
            "/VAST/Ad[0]/Wrapper/Impression[2]"
        ]
    );
}

#[test]
fn indentation_after_cdata_is_trimmed_only_at_the_end() {
    let xml = "<DAAST version='1.0'><AdTitle><![CDATA[Audio]]>  <![CDATA[spot]]>\n    </AdTitle><Description><![CDATA[A]]> &#38; B\n  </Description></DAAST>";
    let doc = vastlint_core::_test_parse(xml);
    assert_eq!(doc.parse_error, None);
    assert_eq!(doc.root.children[0].text, "Audio  spot");
    assert_eq!(doc.root.children[1].text, "A & B");
}
