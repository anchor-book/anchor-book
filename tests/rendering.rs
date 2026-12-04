//! Presentation and actual-process mdBook protocol checks using independent input.
use anchor_book::{
    adapters::mdbook::preprocess,
    records::Chapter,
    rendering::{RenderChapter, render_chapters},
};
use serde_json::{Value, json};
use std::{
    io::Write,
    path::Path,
    process::{Command, Output, Stdio},
};
const RECORDS: &str = include_str!("fixtures/records.md");
fn chapter(source: &str, path: &str, content: &str) -> Value {
    json!({"Chapter":{"name":"Fixture", "content":content, "number":null,
        "path":path,"source_path":source,"sub_items":[],"parent_names":[],"extra":"preserved"}})
}
// A structurally valid Book, so the process boundary reaches rendering.
fn request(items: Vec<Value>) -> Value {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/valid-book");
    json!([{"root":root,"config":{"preprocessor":{"anchorbook":{"config":"anchorbook.toml"}}},
        "renderer":"html","mdbook_version":"0.5.4"}, {"items":items,"custom":{"preserve":true}}])
}
fn run(args: &[&str], input: &str) -> Output {
    let mut process = Command::new(env!("CARGO_BIN_EXE_anchorbook"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    process.wait_with_output().unwrap()
}
/// anchorbook: A-render-records-in-context#preservation-and-escaping
#[test]
fn renders_all_fields_and_preserves_unrelated_content() {
    let prefix = "# Chapter\n\nProse remains.\n\n```mermaid\ngraph LR\nA-->B\n```\n\n";
    let literal = format!("\n````text\n{RECORDS}````\n");
    let source = format!("{prefix}{RECORDS}{literal}");
    let output = render_chapters(&[RenderChapter {
        source: Chapter::new(Path::new("a.md"), &source),
        output_path: Path::new("a.md"),
        roadmap: false,
    }])
    .unwrap()
    .remove(0);
    assert!(output.starts_with(prefix));
    let (body, presentation) = split_presentation(&output);
    assert!(body.ends_with(&literal));
    assert!(!body.contains("<span class=\"ab-status\">"));
    assert_presentation(presentation);
    assert_eq!(output.matches("<section class=\"ab-record ").count(), 3);
    for field in [
        "Preserve input",
        "Reading leaves the supplied source unchanged.",
        "The reader is observational.",
        "Use an in-memory reader",
        "Accept supplied chapters.",
        "Separate acquisition from validation.",
        "Read paths inside the validator.",
        "A new adapter needs to acquire input differently.",
        "Inputs do not change",
        "Parsing observes the input without changing it.",
        "source-comparison",
        "Compare input before and after validation.",
        "Referenced by",
        "<details",
        "<summary>",
    ] {
        assert!(output.contains(field), "missing {field}");
    }
    assert!(output.contains("href=\"#R-preserve-input\""));
    assert!(output.contains("href=\"#A-immutable-input\""));
    for (identity, heading) in [
        ("A-immutable-input", "Authority"),
        ("D-pure-reader", "Requirements"),
    ] {
        let section = output
            .split(&format!("id=\"{identity}\""))
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        assert!(section.contains(&format!("<h4>{heading}</h4>")));
    }
}
/// anchorbook: A-render-records-in-context#record-presentation
/// anchorbook: A-render-records-in-context#preservation-and-escaping
#[test]
fn anchor_headers_control_complete_collapsed_details() {
    use scraper::{Html, Selector};

    let title = "Inputs & <script>remain inert</script>";
    let source = RECORDS
        .replace("`A-immutable-input`**:", "`A-immutable-input`** (draft):")
        .replace("Inputs do not change", title);
    let output = run(
        &["md"],
        &request(vec![chapter("a.md", "a.md", &source)]).to_string(),
    );
    assert!(output.status.success(), "{:?}", output.stderr);
    let book: Value = serde_json::from_slice(&output.stdout).unwrap();
    let html = Html::parse_fragment(book["items"][0]["Chapter"]["content"].as_str().unwrap());
    let select = |css| Selector::parse(css).unwrap();
    let anchor = html
        .select(&select("section#A-immutable-input"))
        .next()
        .unwrap();
    let details = anchor
        .select(&select("details.ab-anchor-details"))
        .next()
        .expect("anchor has a native disclosure");
    assert!(details.attr("open").is_none(), "collapsed on initial load");
    assert_eq!(details.parent().map(|node| node.id()), Some(anchor.id()));
    let summary = details.select(&select("summary")).next().unwrap();
    assert_eq!(summary.parent().map(|node| node.id()), Some(details.id()));
    let title_text: String = summary
        .select(&select(".ab-anchor-title"))
        .next()
        .unwrap()
        .text()
        .collect();
    assert_eq!(title_text, title);
    assert_eq!(summary.select(&select("script")).count(), 0);
    assert!(summary.select(&select(".ab-status")).next().is_none());
    let permalink = summary.select(&select("a.ab-permalink")).next().unwrap();
    assert_eq!(permalink.attr("href"), Some("#A-immutable-input"));
    assert_eq!(permalink.text().collect::<String>(), "A-immutable-input");
    assert_eq!(summary.select(&select(".ab-field")).count(), 0);
    let content: String = details.text().collect();
    for field in [
        "Parsing observes the input without changing it.",
        "Authority",
        "R-preserve-input",
        "D-pure-reader",
        "Verification criteria",
        "Compare input before and after validation.",
        "Required verification: test",
    ] {
        assert!(
            content.contains(field),
            "missing collapsible field: {field}"
        );
    }
    assert_eq!(details.select(&select("section.ab-record")).count(), 0);
    assert_eq!(html.select(&select("details.ab-anchor-details")).count(), 1);
    assert_eq!(html.select(&select("section.ab-record")).count(), 3);
}
/// anchorbook: A-render-records-in-context#preservation-and-escaping
#[test]
fn record_disclosures_preserve_surrounding_details() {
    use scraper::{Html, Selector};

    // A permissive HTML parser repairs unmatched closing tags in standalone
    // records. Inside authored details, an extra closing tag instead closes
    // the reader's group and moves subsequent records and prose outside it.
    let source = format!(
        "<details id=\"authored-group\" open><summary>Related design</summary>\n\n{RECORDS}\n<p id=\"inside-after-records\">Still in the group.</p>\n</details>\n<p id=\"outside-group\">After the group.</p>\n"
    );
    let output = run(
        &["md"],
        &request(vec![chapter("a.md", "a.md", &source)]).to_string(),
    );
    assert!(output.status.success(), "{:?}", output.stderr);
    let book: Value = serde_json::from_slice(&output.stdout).unwrap();
    let html = Html::parse_fragment(book["items"][0]["Chapter"]["content"].as_str().unwrap());
    let select = |css| Selector::parse(css).unwrap();
    let group = html.select(&select("#authored-group")).next().unwrap();
    let records: Vec<_> = group
        .select(&select("section.ab-record"))
        .map(|record| record.attr("id").unwrap())
        .collect();
    assert_eq!(
        records,
        ["R-preserve-input", "D-pure-reader", "A-immutable-input"]
    );
    let after_records = html
        .select(&select("#inside-after-records"))
        .next()
        .unwrap();
    assert_eq!(
        after_records.parent().map(|node| node.id()),
        Some(group.id())
    );
    let after_group = html.select(&select("#outside-group")).next().unwrap();
    assert_eq!(
        after_group.parent().map(|node| node.id()),
        group.parent().map(|node| node.id()),
        "following prose remains outside the authored disclosure"
    );
}
/// anchorbook: A-render-records-in-context#preservation-and-escaping
#[test]
fn escaped_fields_are_inert_and_empty_requirements_are_explicit() {
    let text = RECORDS
        .replace(
            "Preserve input",
            "<script>alert('x')</script> & <img onerror='x'>",
        )
        .replace("> Requirements: `R-preserve-input`", "> Requirements: none")
        .replace(
            "> Source: The reader is observational.",
            "> Source: line one\n> # not a heading\n> <script>bad()</script>",
        );
    let response = preprocess(&request(vec![chapter("a.md", "a.md", &text)]).to_string()).unwrap();
    let book: Value = serde_json::from_str(&response).unwrap();
    let content = book["items"][0]["Chapter"]["content"].as_str().unwrap();
    let (html, presentation) = split_presentation(content);
    assert_presentation(presentation);
    assert!(!html.contains("<script>"));
    assert!(!html.contains("<style>"));
    assert!(!html.contains("<img"));
    assert!(html.contains("&lt;script&gt;"));
    assert!(html.contains("&amp;"));
    assert!(
        html.contains(
            "line one&#10;&#10;# not a heading&#10;&#10;&lt;script&gt;bad()&lt;/script&gt;"
        )
    );
    assert!(html.contains("No recorded requirements."));
}
/// anchorbook: A-render-records-in-context#inline-text
#[test]
fn field_text_renders_inline_markdown_and_links_record_identifiers() {
    let text = RECORDS.replace(
        "> Statement: Reading leaves the supplied source unchanged.",
        "> Statement: Reading leaves `the source` *unchanged*, **always**; see [the guide](guide/intro.md#start), [the site](https://example.com/a?b=1), and <https://example.org>.\n> It serves `D-pure-reader` and `A-immutable-input#source-comparison`, not `R-unknown` or `A-missing#x`.\n> Raw <b>bold</b>, ~~struck~~, ![an image](x.png), [a script](javascript:alert(1)), [rooted](/abs.md), and \\*escaped\\* stay literal; AT&amp;T is one entity.",
    );
    let output = run(
        &["md"],
        &request(vec![
            chapter("a.md", "a.md", &text),
            chapter("guide/intro.md", "guide/intro.md", "# Guide"),
        ])
        .to_string(),
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let book: Value = serde_json::from_slice(&output.stdout).unwrap();
    let html = book["items"][0]["Chapter"]["content"].as_str().unwrap();
    let field = html
        .split("<h4>Requirement</h4>")
        .nth(1)
        .unwrap()
        .split("</div>")
        .next()
        .unwrap();
    for expected in [
        "Reading leaves <code>the source</code> <em>unchanged</em>, <strong>always</strong>; see ",
        "<a href=\"guide/intro.html#start\">the guide</a>",
        "<a href=\"https://example.com/a?b=1\">the site</a>",
        "<a href=\"https://example.org\">https://example.org</a>",
        "&#10;&#10;It serves <a class=\"ab-record-link\" href=\"#D-pure-reader\" title=\"Use an in-memory reader\"><code>D-pure-reader</code></a> and ",
        "<a class=\"ab-record-link\" href=\"#A-immutable-input\" title=\"Inputs do not change\"><code>A-immutable-input#source-comparison</code></a>",
        ", not <code>R-unknown</code> or <code>A-missing#x</code>.",
        "Raw &lt;b&gt;bold&lt;/b&gt;, ~~struck~~, ![an image](x.png), [a script](javascript:alert(1)), [rooted](/abs.md), and *escaped* stay literal; AT&amp;T is one entity.",
    ] {
        assert!(field.contains(expected), "missing {expected}\n{field}");
    }
    assert!(!field.contains("<b>") && !field.contains("<img"));
    assert!(!field.contains("href=\"javascript:") && !field.contains("href=\"/abs"));
}

/// anchorbook: A-render-records-in-context#relationship-navigation
#[test]
fn nested_chapters_routes_and_metadata_survive_process_boundary() {
    let split = RECORDS.find("> **`D-pure-reader`").unwrap();
    let mut parent = chapter("original.md", "authority/é & rules.md", &RECORDS[..split]);
    parent["Chapter"]["sub_items"] = json!([chapter(
        "child-source.md",
        "design/nested/anchor.md",
        &RECORDS[split..]
    )]);
    let input = request(vec![
        json!({"PartTitle":"Part"}),
        json!("Separator"),
        parent,
    ]);
    let original = input.to_string();
    let result = run(&["md"], &original);
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty());
    let mut actual: Value = serde_json::from_slice(&result.stdout).unwrap();
    let first = actual["items"][2]["Chapter"]["content"].as_str().unwrap();
    assert!(first.contains("href=\"../design/nested/anchor.html#A-immutable-input\""));
    let second = actual["items"][2]["Chapter"]["sub_items"][0]["Chapter"]["content"]
        .as_str()
        .unwrap();
    assert!(second.contains("href=\"../../authority/%C3%A9%20%26%20rules.html#R-preserve-input\""));
    actual["items"][2]["Chapter"]["content"] = input[1]["items"][2]["Chapter"]["content"].clone();
    actual["items"][2]["Chapter"]["sub_items"][0]["Chapter"]["content"] =
        input[1]["items"][2]["Chapter"]["sub_items"][0]["Chapter"]["content"].clone();
    assert_eq!(actual, input[1]);
    assert_eq!(input.to_string(), original);
}

/// anchorbook: A-render-validated-records#protocol-and-independence
#[test]
fn targetless_heading_preserves_numbering_and_renders_its_children() {
    let mut child = chapter("anchors.md", "anchors.md", RECORDS);
    child["Chapter"]["number"] = json!([4, 1]);
    let section = json!({"Chapter": {
        "name": "Section", "number": [4], "content": "", "source_path": null, "path": null,
        "parent_names": [], "sub_items": [child]
    }});
    let input = request(vec![section, chapter("after.md", "after.md", "After\n")]);
    let output = run(&["md"], &input.to_string());
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut actual: Value = serde_json::from_slice(&output.stdout).unwrap();
    let content = &mut actual["items"][0]["Chapter"]["sub_items"][0]["Chapter"]["content"];
    assert!(
        content
            .as_str()
            .unwrap()
            .contains("id=\"A-immutable-input\"")
    );
    *content = json!(RECORDS);
    assert_eq!(actual, input[1]);
}

#[test]
fn protocol_failure_has_no_partial_output() {
    let valid = request(vec![chapter("a.md", "a.md", RECORDS)]);
    let mut cases = vec!["invalid json".into(), "[]".into(), "[{},{}]".into()];
    for pointer in [
        "/0/renderer",
        "/0/mdbook_version",
        "/0/root",
        "/0/config/preprocessor/anchorbook/config",
        "/1/items",
        "/1/items/0/Chapter/content",
        "/1/items/0/Chapter/path",
        "/1/items/0/Chapter/source_path",
        "/1/items/0/Chapter/sub_items",
    ] {
        let mut input = valid.clone();
        *input.pointer_mut(pointer).unwrap() = Value::Null;
        cases.push(input.to_string());
    }
    let mut content_without_paths = valid.clone();
    content_without_paths[1]["items"][0]["Chapter"]["source_path"] = Value::Null;
    content_without_paths[1]["items"][0]["Chapter"]["path"] = Value::Null;
    cases.push(content_without_paths.to_string());
    for field in ["source_path", "path"] {
        let mut partial = valid.clone();
        partial[1]["items"][0]["Chapter"]["content"] = json!("");
        partial[1]["items"][0]["Chapter"][field] = Value::Null;
        cases.push(partial.to_string());
    }
    for version in ["0.4.52", "0.5.2"] {
        let mut wrong_version = valid.clone();
        wrong_version[0]["mdbook_version"] = json!(version);
        cases.push(wrong_version.to_string());
    }
    for route in [
        "../outside.md",
        "/absolute.md",
        "https://site/path.md",
        "scheme:chapter.md",
        "a\\b.md",
        "a\nb.md",
        "a\rb.md",
        "a\tb.md",
        "",
        "a/./b.md",
    ] {
        let mut input = valid.clone();
        input[1]["items"][0]["Chapter"]["path"] = json!(route);
        cases.push(input.to_string());
    }
    cases.push(
        request(vec![
            chapter("a.md", "a.md", RECORDS),
            chapter("b.md", "a.html", "plain"),
        ])
        .to_string(),
    );
    cases.push(
        request(vec![
            chapter("a.md", "a.md", RECORDS),
            chapter("a.md", "b.md", "plain"),
        ])
        .to_string(),
    );
    cases.push(
        request(vec![chapter(
            "a.md",
            "a.md",
            &RECORDS.replace("`**:", "`** (final):"),
        )])
        .to_string(),
    );
    cases.push(
        request(vec![chapter(
            "a.md",
            "a.md",
            &RECORDS.replace(
                "> Requirements: `R-preserve-input`",
                "> Requirements: `R-missing`",
            ),
        )])
        .to_string(),
    );
    cases.push(request(vec![json!({"Unexpected":{}})]).to_string());
    for input in cases {
        let result = run(&["md"], &input);
        assert!(!result.status.success(), "accepted {input}");
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(
            stderr.contains("render.invalid-input") || stderr.contains("record."),
            "{stderr}"
        );
    }
}
#[test]
fn capability_probe_and_arguments_have_defined_statuses() {
    for (args, code) in [
        (vec!["md", "supports", "html"], 0),
        (vec!["md", "supports", "pdf"], 1),
        (vec!["md", "supports"], 2),
        (vec!["md", "extra"], 2),
        (vec!["md", "supports", "html", "extra"], 2),
    ] {
        let output = run(&args, "");
        assert_eq!(output.status.code(), Some(code));
        assert!(output.stdout.is_empty());
    }
    let empty = run(&["md"], &request(vec![]).to_string());
    assert!(empty.status.success());
}

#[test]
fn renders_required_methods_per_criterion_without_claiming_results() {
    let text = RECORDS.replace(
        "> - Criterion `source-comparison` [test]: Compare input before and after validation.",
        "> - Criterion `source-comparison` [proof, test]: Compare input before and after validation.\n>   - Domain: Every *input*.\n>   - Boundary: The reader.\n>   - Assumptions: None.\n>   - Exclusions: Integration, covered by `second`.\n> - Criterion `second` [test]: Exercise the boundary.",
    );
    let output = run(
        &["md"],
        &request(vec![chapter("a.md", "a.md", &text)]).to_string(),
    );
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let book: Value = serde_json::from_slice(&output.stdout).unwrap();
    let html = book["items"][0]["Chapter"]["content"].as_str().unwrap();
    assert!(html.contains("<li id=\"ab-criterion-A-immutable-input--source-comparison\"><code class=\"ab-criterion-id\">source-comparison</code><div class=\"ab-text\">Compare input before and after validation.</div><dl class=\"ab-proof-scope\"><dt>Domain</dt><dd>Every <em>input</em>.</dd><dt>Boundary</dt><dd>The reader.</dd><dt>Assumptions</dt><dd>None.</dd><dt>Exclusions</dt><dd>Integration, covered by <code>second</code>.</dd></dl><p>Required verification: proof, test</p></li>"), "{html}");
    assert!(html.contains("<li id=\"ab-criterion-A-immutable-input--second\"><code class=\"ab-criterion-id\">second</code><div class=\"ab-text\">Exercise the boundary.</div><p>Required verification: test</p></li>"));
    assert!(!html.contains("Verified"));
    assert!(!html.contains("Passed"));
    assert!(!html.contains(">Accepted<"));
}

#[test]
fn invalid_verification_fails_preprocessing_without_success_json() {
    for replacement in ["", "[]", "[test, test]", "[verus]"] {
        let text = RECORDS.replace("[test]", replacement);
        let output = run(
            &["md"],
            &request(vec![chapter("a.md", "a.md", &text)]).to_string(),
        );
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let diagnostics = String::from_utf8_lossy(&output.stderr);
        assert!(
            diagnostics.contains("record.invalid-definition"),
            "{diagnostics}"
        );
        assert!(diagnostics.contains("a.md"), "{diagnostics}");
    }
}

/// anchorbook: A-records-valid-authority#production-integration
#[test]
fn uncited_decision_authority_failure_reaches_the_real_adapter() {
    let source = RECORDS
        .split("> **`A-immutable-input`")
        .next()
        .unwrap()
        .replace(
            "> Requirements: `R-preserve-input`",
            "> Requirements: `R-missing`",
        );
    let result = run(
        &["md"],
        &request(vec![chapter("a.md", "a.md", &source)]).to_string(),
    );
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    let diagnostics = String::from_utf8_lossy(&result.stderr);
    assert!(diagnostics.contains("record.invalid-reference"));
    assert!(diagnostics.contains("R-missing: authority definition does not exist"));
}

/// anchorbook: A-records-valid-authority#production-integration
/// anchorbook: A-records-valid-authority#resolved-authority
#[test]
fn anchor_authority_failures_reach_the_real_adapter() {
    let missing = RECORDS.replace(
        "> Authority: `R-preserve-input`;",
        "> Authority: `R-absent`;",
    );
    let result = run(
        &["md"],
        &request(vec![chapter("a.md", "a.md", &missing)]).to_string(),
    );
    assert!(!result.status.success());
    assert!(result.stdout.is_empty(), "no partial Book JSON");
    let diagnostics = String::from_utf8_lossy(&result.stderr);
    assert!(
        diagnostics.contains("record.invalid-reference"),
        "{diagnostics}"
    );
    assert!(diagnostics.contains("a.md"), "{diagnostics}");
}

/// anchorbook: A-project-no-imposed-dependencies#renderer-versions
#[test]
fn undeclared_mdbook_versions_are_rejected_naming_the_supported_ones() {
    use anchor_book::adapters::mdbook::SUPPORTED_MDBOOK_VERSIONS;
    for version in SUPPORTED_MDBOOK_VERSIONS {
        let mut input = request(vec![chapter("a.md", "a.md", RECORDS)]);
        input[0]["mdbook_version"] = json!(version);
        assert!(
            run(&["md"], &input.to_string()).status.success(),
            "{version}"
        );
    }
    for version in ["0.5.5", "0.6.0", "0.5.3", "0.4.52"] {
        let mut input = request(vec![chapter("a.md", "a.md", RECORDS)]);
        input[0]["mdbook_version"] = json!(version);
        let output = run(&["md"], &input.to_string());
        assert!(!output.status.success(), "{version} accepted");
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(&format!("mdBook {version} is not supported")),
            "{stderr}"
        );
        assert!(
            stderr.contains(&format!(
                "supported mdBook versions: {}",
                SUPPORTED_MDBOOK_VERSIONS.join(", ")
            )),
            "{stderr}"
        );
    }
}

/// Split a rendered chapter into its content and the trailing presentation block.
fn split_presentation(output: &str) -> (&str, &str) {
    let at = output
        .rfind("\n\n<style>\n")
        .expect("a chapter with records ends with its presentation block");
    output.split_at(at)
}

/// The block styles records and milestones and expands details for printing,
/// once per page, and nothing follows it.
fn assert_presentation(block: &str) {
    assert_eq!(block.matches("<style>").count(), 1);
    assert_eq!(block.matches("<script>").count(), 1);
    for rule in [
        ".ab-record {",
        ".ab-milestone {",
        ".ab-details summary",
        "@media print",
    ] {
        assert!(block.contains(rule), "missing {rule}");
    }
    assert!(block.contains("beforeprint"));
    assert!(block.contains("window.anchorbookPresentation"));
    assert!(block.ends_with("</script>\n"));
}

#[test]
fn only_chapters_with_records_or_milestones_carry_the_presentation() {
    let plain = "# Plain\n\nNo records here.\n";
    let output = render_chapters(&[
        RenderChapter {
            source: Chapter::new(Path::new("a.md"), RECORDS),
            output_path: Path::new("a.md"),
            roadmap: false,
        },
        RenderChapter {
            source: Chapter::new(Path::new("plain.md"), plain),
            output_path: Path::new("plain.md"),
            roadmap: false,
        },
    ])
    .unwrap();
    assert_presentation(split_presentation(&output[0]).1);
    assert_eq!(output[1], plain);
}

/// anchorbook: A-render-navigable-anchor-graph#graph-fidelity
/// anchorbook: A-render-navigable-anchor-graph#record-navigation
/// anchorbook: A-render-navigable-anchor-graph#text-navigation
#[test]
fn viewer_and_record_cards_share_the_validated_citations_and_output_routes() {
    use scraper::{Html, Selector};

    let records = RECORDS.replace("Inputs do not change", "Inputs & <em>stay</em> intact").replace(
        "> Property: Parsing observes the input without changing it.",
        "> Property: Parsing observes the input without changing it.\n> A second *paragraph* uses `code`.",
    ).replace(
        "> - Criterion `source-comparison` [test]: Compare input before and after validation.",
        "> - Criterion `source-comparison` [proof]: Compare input before and after validation.\n\
         >   - Domain: Inputs.\n>   - Boundary: The reader.\n>   - Assumptions: None.\n\
         >   - Exclusions: Shared behavior, covered by `A-another#same`.",
    );
    let extra = "> **`A-another`**: **Another anchor**\n> Property: Read input.\n\
                 > Authority: `D-pure-reader`\n> - Criterion `same` [test]: Compare.\n\
                 > - Criterion `source-comparison` [test]: Read twice.\n\n\
                 > **`R-isolated`**: **Independent requirement**\n> Statement: It stands alone.\n> Source: Fixture.\n";
    let mut input = request(vec![
        chapter("engine/records.md", "rendered/a b.md", &records),
        chapter("more.md", "other.md", extra),
        chapter("explore/README.md", "visitor/map/index.md", "# Our map\n"),
    ]);
    input[1]["items"][0]["Chapter"]["name"] = json!("Renamed chapter");
    let content = |book: &Value, index: usize| {
        Html::parse_fragment(book["items"][index]["Chapter"]["content"].as_str().unwrap())
    };
    let output = |value: &Value| -> Value {
        serde_json::from_str(&preprocess(&value.to_string()).unwrap()).unwrap()
    };
    let selector = |s: &str| Selector::parse(s).unwrap();
    let without = output(&input);
    assert_eq!(without["items"][2]["Chapter"]["content"], "# Our map\n");
    assert_eq!(
        content(&without, 0)
            .select(&selector("a.ab-graph-link"))
            .count(),
        0
    );
    input[0]["config"]["preprocessor"]["anchorbook"]["anchor-graph-page"] =
        json!("explore/README.md");
    let with = output(&input);
    let viewer = content(&with, 2);
    let roots: Vec<_> = viewer
        .select(&selector(".graph-entry"))
        .map(|e| e.attr("id").unwrap())
        .collect();
    assert_eq!(
        roots,
        [
            "ab-graph-A-another",
            "ab-graph-A-immutable-input",
            "ab-graph-D-pure-reader",
            "ab-graph-R-isolated",
            "ab-graph-R-preserve-input"
        ]
    );
    let targets = |id: &str, class: &str| -> Vec<String> {
        viewer
            .select(&selector(&format!("#ab-graph-{id} .{class} a")))
            .map(|a| {
                a.attr("href")
                    .unwrap()
                    .strip_prefix("#ab-graph-text-")
                    .unwrap()
                    .to_owned()
            })
            .collect()
    };
    for (id, outgoing, incoming) in [
        (
            "A-immutable-input",
            vec!["R-preserve-input", "D-pure-reader"],
            vec![],
        ),
        ("A-another", vec!["D-pure-reader"], vec![]),
        (
            "D-pure-reader",
            vec!["R-preserve-input"],
            vec!["A-another", "A-immutable-input"],
        ),
        (
            "R-preserve-input",
            vec![],
            vec!["A-immutable-input", "D-pure-reader"],
        ),
        ("R-isolated", vec![], vec![]),
    ] {
        assert_eq!(targets(id, "graph-cites"), outgoing);
        assert_eq!(targets(id, "graph-cited-by"), incoming);
    }
    let anchor = viewer
        .select(&selector("#ab-graph-A-immutable-input"))
        .next()
        .unwrap();
    let excerpt = anchor.select(&selector(".graph-statement")).next().unwrap();
    assert_eq!(
        excerpt.text().collect::<String>(),
        "Parsing observes the input without changing it.\nA second paragraph uses code."
    );
    let criteria = |id: &str| -> Vec<(String, String)> {
        viewer
            .select(&selector(&format!("#ab-graph-{id} .graph-criteria li")))
            .map(|li| {
                let a = li.select(&selector("a")).next().unwrap();
                (a.attr("href").unwrap().into(), li.text().collect())
            })
            .collect()
    };
    assert_eq!(
        criteria("A-immutable-input"),
        [(
            "../../rendered/a%20b.html#ab-criterion-A-immutable-input--source-comparison".into(),
            "source-comparison Required verification: proof".into(),
        )]
    );
    assert_eq!(
        criteria("A-another"),
        [
            (
                "../../other.html#ab-criterion-A-another--same".into(),
                "same Required verification: test".into()
            ),
            (
                "../../other.html#ab-criterion-A-another--source-comparison".into(),
                "source-comparison Required verification: test".into()
            ),
        ]
    );
    assert!(criteria("D-pure-reader").is_empty());
    assert!(criteria("R-isolated").is_empty());
    assert_eq!(
        anchor
            .select(&selector(".graph-chapter"))
            .next()
            .unwrap()
            .text()
            .collect::<String>(),
        "Renamed chapter"
    );
    assert_eq!(
        anchor
            .select(&selector("h3 span"))
            .next()
            .unwrap()
            .text()
            .collect::<String>(),
        "Inputs & <em>stay</em> intact"
    );
    assert!(anchor.select(&selector("em")).next().is_none());
    assert_eq!(
        anchor
            .select(&selector(".graph-definition"))
            .next()
            .unwrap()
            .attr("href"),
        Some("../../rendered/a%20b.html#A-immutable-input")
    );
    let cards = content(&with, 0);
    let criterion = cards
        .select(&selector(
            "#ab-criterion-A-immutable-input--source-comparison",
        ))
        .next()
        .unwrap();
    assert!(
        criterion
            .text()
            .any(|s| s == "Compare input before and after validation.")
    );
    assert_eq!(
        cards
            .select(&selector("#A-immutable-input .ab-graph-link"))
            .next()
            .unwrap()
            .attr("href"),
        Some("../visitor/map/index.html#ab-graph-A-immutable-input")
    );

    input[1]["items"][1]["Chapter"]["content"] =
        json!(extra.replace("`D-pure-reader`", "`D-missing`"));
    assert!(
        preprocess(&input.to_string())
            .unwrap_err()
            .to_string()
            .contains("D-missing")
    );
}

/// anchorbook: A-render-navigable-anchor-graph#graph-fidelity
#[test]
fn viewer_selection_requires_a_local_chapter_and_handles_an_empty_inventory() {
    let mut input = request(vec![chapter(
        "graph.md",
        "map.md",
        "# A Book without records",
    )]);
    for setting in [json!(false), Value::Null, json!(""), json!("  ")] {
        input[0]["config"]["preprocessor"]["anchorbook"]["anchor-graph-page"] = setting;
        assert!(
            preprocess(&input.to_string())
                .unwrap_err()
                .to_string()
                .contains("anchor-graph-page must name a source chapter")
        );
    }
    for setting in [
        json!("../graph.md"),
        json!("/graph.md"),
        json!("missing.md"),
        json!("map.md"),
    ] {
        input[0]["config"]["preprocessor"]["anchorbook"]["anchor-graph-page"] = setting;
        assert!(preprocess(&input.to_string()).is_err());
    }
    input[0]["config"]["preprocessor"]["anchorbook"]["anchor-graph-page"] = json!("graph.md");
    let result: Value = serde_json::from_str(&preprocess(&input.to_string()).unwrap()).unwrap();
    assert!(
        result["items"][0]["Chapter"]["content"]
            .as_str()
            .unwrap()
            .contains("no anchors, decisions, or requirements")
    );
}
