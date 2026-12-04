//! Explicit acceptance of an already-built mdBook; never part of ordinary tests.
use anchor_book::{Record, RecordData, VerificationMethod, read_records};
use percent_encoding::percent_decode_str;
use scraper::{ElementRef, Html, Selector};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use url::Url;

#[path = "support/book.rs"]
mod book;
#[allow(dead_code)]
#[path = "support/checking.rs"]
mod fixture;

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Field text as a reader sees it: inline code, emphasis, and link markup removed.
fn plain(text: &str) -> String {
    use pulldown_cmark::Event;
    let mut out = String::new();
    for event in pulldown_cmark::Parser::new(text) {
        match event {
            Event::Text(value)
            | Event::Code(value)
            | Event::Html(value)
            | Event::InlineHtml(value) => out.push_str(&value),
            Event::SoftBreak | Event::HardBreak => out.push(' '),
            _ => {}
        }
    }
    normalize(&out)
}

#[test]
fn field_text_preserves_literal_punctuation() {
    assert_eq!(
        plain(
            "The `XDG_*` variables, `[item](path)`, and 2 * 3 use **strong** and *emphasis* with [a link](https://example.com)."
        ),
        "The XDG_* variables, [item](path), and 2 * 3 use strong and emphasis with a link."
    );
}

fn text(element: ElementRef<'_>) -> String {
    normalize(&element.text().collect::<Vec<_>>().join(" "))
}

/// Text of an element with its inline elements joined as written, so code spans
/// and links next to punctuation read as they do in the source.
fn inline_text(element: ElementRef<'_>) -> String {
    normalize(&element.text().collect::<String>())
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("valid test selector")
}

struct Page {
    html: Html,
    ids: BTreeMap<String, usize>,
}

impl Page {
    fn read(path: &Path) -> Self {
        let source = fs::read_to_string(path).expect("read rendered page");
        let html = Html::parse_document(&source);
        let mut ids = BTreeMap::new();
        for element in html.select(&selector("[id]")) {
            *ids.entry(element.attr("id").unwrap().to_owned())
                .or_default() += 1;
        }
        Self { html, ids }
    }

    fn records(&self) -> BTreeMap<&str, ElementRef<'_>> {
        let mut records = BTreeMap::new();
        for element in self.html.select(&selector("section.ab-record")) {
            let id = element.attr("id").expect("record has identity");
            assert!(
                records.insert(id, element).is_none(),
                "duplicate record {id}"
            );
            assert_eq!(self.ids.get(id), Some(&1), "unique record target {id}");
        }
        records
    }
}

fn read_pages(directory: &Path, pages: &mut BTreeMap<PathBuf, Page>) {
    for entry in fs::read_dir(directory).expect("read rendered directory") {
        let entry = entry.expect("read rendered entry");
        let kind = entry.file_type().expect("read rendered entry type");
        let path = entry.path();
        if kind.is_dir() {
            read_pages(&path, pages);
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "html") {
            pages.insert(path, Page::read(&entry.path()));
        }
    }
}

fn check_record(record: &Record, element: ElementRef<'_>) {
    let rendered = text(element);
    let inline = inline_text(element);
    let has = |value: &str| {
        assert!(
            rendered.contains(&plain(value)) || inline.contains(&plain(value)),
            "record {} missing field: {value}",
            record.id()
        );
    };
    has(record.id());
    has(record.title());
    assert!(
        element.select(&selector(".ab-status")).next().is_none(),
        "{}",
        record.id()
    );
    for reference in record.references() {
        has(&reference.id);
    }
    match record.data() {
        RecordData::Anchor(anchor) => {
            has(&anchor.property);
            let criteria: Vec<_> = element.select(&selector(".ab-criteria > li")).collect();
            assert_eq!(
                criteria.len(),
                anchor.criteria.len(),
                "criteria for {}",
                record.id()
            );
            for (criterion, item) in anchor.criteria.iter().zip(criteria) {
                let ids: Vec<_> = item
                    .select(&selector("code.ab-criterion-id"))
                    .map(text)
                    .collect();
                assert_eq!(ids, [criterion.id.as_str()], "criterion identity");
                let statement: Vec<_> = item
                    .select(&selector(".ab-text"))
                    .map(inline_text)
                    .collect();
                assert_eq!(
                    statement,
                    [plain(&criterion.statement)],
                    "criterion statement"
                );
                let scope: Vec<_> = item
                    .select(&selector(".ab-proof-scope dd"))
                    .map(inline_text)
                    .collect();
                let expected: Vec<_> = criterion
                    .scope
                    .iter()
                    .flat_map(|s| {
                        [&s.domain, &s.boundary, &s.assumptions, &s.exclusions].map(|t| plain(t))
                    })
                    .collect();
                assert_eq!(scope, expected, "proof scope of {}", criterion.id);
                // Independent expected labels, not the production renderer's mapping.
                let methods = criterion
                    .verification
                    .iter()
                    .map(|method| match method {
                        VerificationMethod::Proof => "proof",
                        VerificationMethod::Test => "test",
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let labels: Vec<_> = item.select(&selector("p")).map(text).collect();
                assert_eq!(
                    labels,
                    [format!("Required verification: {methods}")],
                    "criterion methods"
                );
            }
        }
        RecordData::Requirement(requirement) => {
            has(&requirement.statement);
            has(&requirement.source);
        }
        RecordData::Decision(decision) => {
            has(&decision.choice);
            has(&decision.rationale);
            for alternative in &decision.alternatives {
                has(alternative);
            }
            has(&decision.reconsider_when);
        }
    }
}

fn check_links(pages: &BTreeMap<PathBuf, Page>) -> usize {
    let mut checked = 0;
    for (path, page) in pages {
        let base = Url::from_file_path(path).expect("absolute rendered path");
        for link in page.html.select(&selector("a[href]")) {
            let href = link.attr("href").unwrap();
            // Match the previous check's scope: relative local links only.
            // External and site-root URLs need a deployed-site check, not network access here.
            if href.starts_with('/') || Url::parse(href).is_ok() {
                continue;
            }
            let resolved = base
                .join(href)
                .unwrap_or_else(|error| panic!("{href}: {error}"));
            let target = resolved.to_file_path().expect("relative local link");
            assert!(target.exists(), "{}: missing target {href}", path.display());
            if let (Some(target_page), Some(fragment)) = (pages.get(&target), resolved.fragment()) {
                let fragment = percent_decode_str(fragment)
                    .decode_utf8()
                    .expect("UTF-8 fragment");
                assert!(
                    target_page.ids.contains_key(fragment.as_ref()),
                    "{}: missing fragment {href}",
                    path.display()
                );
            }
            checked += 1;
        }
    }
    checked
}

fn built_book() -> PathBuf {
    std::env::var_os("ANCHORBOOK_TEST_OUTPUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/anchorbook"))
        .canonicalize()
        .expect("rendered Book directory; run mdbook build first")
}

#[test]
#[ignore = "rendered-Book acceptance; run mdbook build, then this test with --ignored"]
fn rendered_book_records_and_links() {
    let output = built_book();
    let sources = book::load();
    let chapters = book::chapters(&sources);
    let inventory = read_records(&chapters).expect("valid Book records");
    assert!(!inventory.is_empty(), "expected records in this Book");
    let mut pages = BTreeMap::new();
    read_pages(&output, &mut pages);
    assert!(!pages.is_empty(), "no rendered HTML");

    for chapter in &chapters {
        let path = output.join(chapter.path).with_extension("html");
        let page = pages
            .get(&path)
            .unwrap_or_else(|| panic!("missing page {}", chapter.path.display()));
        let expected: BTreeMap<_, _> = inventory
            .records()
            .filter(|record| record.location().path() == chapter.path)
            .map(|record| (record.id(), record))
            .collect();
        let actual = page.records();
        assert_eq!(
            actual.keys().collect::<Vec<_>>(),
            expected.keys().collect::<Vec<_>>(),
            "records in {}",
            chapter.path.display()
        );
        for (id, record) in expected {
            check_record(record, actual[id]);
        }
    }

    let print = pages
        .get(&output.join("print.html"))
        .expect("combined print page");
    let actual = print.records();
    let expected: BTreeSet<_> = inventory.records().map(Record::id).collect();
    assert_eq!(
        actual.keys().copied().collect::<BTreeSet<_>>(),
        expected,
        "print inventory"
    );
    for record in inventory.records() {
        check_record(record, actual[record.id()]);
    }
    for link in print.html.select(&selector("a.ab-record-link")) {
        let href = link.attr("href").expect("record link destination");
        let id = href
            .strip_prefix('#')
            .unwrap_or_else(|| panic!("print record link leaves view: {href}"));
        assert!(expected.contains(id), "print link target {href}");
    }
    let links = check_links(&pages);
    println!(
        "Rendered acceptance passed: {} complete records, unique print targets, {links} local links.",
        inventory.len()
    );
}

/// anchorbook: A-render-navigable-anchor-graph#record-navigation
/// anchorbook: A-render-navigable-anchor-graph#text-navigation
#[test]
#[ignore = "rendered-Book acceptance; run mdbook build first"]
fn readers_can_find_the_graph_and_follow_every_definition_in_print() {
    let output = built_book();
    let route = "explore/anchor-graph.html";
    for entry in ["index.html", "toc.html"] {
        let page = Page::read(&output.join(entry));
        assert!(
            page.html
                .select(&selector(&format!("a[href='{route}']")))
                .any(|a| text(a).contains("Explore the Anchor Graph")),
            "{entry}"
        );
    }
    let page = Page::read(&output.join("print.html"));
    let records = page.records();
    let entries: Vec<_> = page.html.select(&selector(".graph-entry")).collect();
    assert_eq!(entries.len(), records.len());
    for entry in entries {
        let target = entry.attr("id").unwrap();
        let id = target.strip_prefix("ab-graph-").unwrap();
        let card = records.get(id).expect("graph record has a definition");
        assert_eq!(page.ids[target], 1);
        assert_eq!(page.ids[&format!("ab-graph-text-{id}")], 1);
        let definition = entry.select(&selector(".graph-definition")).next().unwrap();
        let graph = card.select(&selector(".ab-graph-link")).next().unwrap();
        assert_eq!(definition.attr("href").unwrap(), format!("#{id}"));
        assert_eq!(graph.attr("href").unwrap(), format!("#{target}"));
        let criteria: Vec<_> = card.select(&selector(".ab-criteria > li")).collect();
        let links: Vec<_> = entry.select(&selector(".graph-criteria a")).collect();
        assert_eq!(links.len(), criteria.len(), "{id}");
        for (link, criterion) in links.iter().zip(criteria) {
            let fragment = format!("ab-criterion-{id}--{}", text(*link));
            assert_eq!(page.ids[&fragment], 1);
            assert_eq!(link.attr("href"), Some(format!("#{fragment}").as_str()));
            assert_eq!(criterion.attr("id"), Some(fragment.as_str()));
        }
    }
}

/// anchorbook: A-select-book-theme#configured-choices
#[test]
#[ignore = "native theme acceptance; requires mdBook on PATH and this Book's theme assets"]
fn named_theme_assets_reach_nested_chapters() {
    let book = fixture::Book::new();
    let project = Path::new(env!("CARGO_MANIFEST_DIR"));
    let asset = |path: &str| fs::read_to_string(project.join(path)).unwrap();
    book.write("docs/SUMMARY.md", "# Summary\n\n- [Chapter](sub/page.md)\n");
    book.write("docs/sub/page.md", "# Chapter\n");
    book.write(
        "docs/assets/book-themes.js",
        &asset("book/assets/book-themes.js"),
    );
    book.write("theme/head.hbs", &asset("theme/head.hbs"));
    let robot_head = asset("theme/books/robot-rainbow/head.hbs");
    book.write("theme/books/robot-rainbow/head.hbs", &robot_head);
    book.write(
        "theme/books/field-notes/head.hbs",
        &robot_head.replace("robot-rainbow", "field-notes"),
    );
    let robot = "theme/books/robot-rainbow/style.css";
    let notes = "theme/books/field-notes/style.css";
    book.write(robot, &asset(robot));
    book.write(
        notes,
        ":root[data-book-theme=field-notes] { --fg: maroon; }",
    );

    for (directory, default, styles) in [
        ("theme", "mdbook", vec![]),
        ("theme/books/robot-rainbow", "robot-rainbow", vec![robot]),
        ("theme/books/field-notes", "field-notes", vec![robot, notes]),
        ("theme", "mdbook", vec![robot, notes]),
    ] {
        book.write(
            "book.toml",
            &format!(
                "{}\n[output.html]\ntheme = {directory:?}\nadditional-css = {styles:?}\n",
                fixture::RENDERER
            ),
        );
        let build = std::process::Command::new("mdbook")
            .arg("build")
            .arg(&book.root)
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let output = book.path("generated/site");
        for file in ["index.html", "sub/page.html", "toc.html", "print.html"] {
            let path = output.join(file);
            let page = Page::read(&path);
            let source_names: Vec<_> = page
                .html
                .select(&selector("meta[name=book-stylesheet]"))
                .map(|m| m.attr("content").unwrap())
                .collect();
            assert_eq!(source_names, styles, "{file}");
            let switcher = page
                .html
                .select(&selector("script[data-book-default]"))
                .next()
                .unwrap();
            assert_eq!(switcher.attr("data-book-default"), Some(default), "{file}");
            assert_eq!(
                fs::canonicalize(path.parent().unwrap().join(switcher.attr("src").unwrap()))
                    .unwrap(),
                output.join("assets/book-themes.js")
            );
            let sheets: Vec<_> = page
                .html
                .select(&selector("link[rel=stylesheet]"))
                .filter_map(|link| link.attr("href"))
                .filter(|href| href.contains("theme/books/"))
                .collect();
            assert_eq!(sheets.len(), styles.len(), "{file}");
            for href in sheets {
                assert!(
                    path.parent().unwrap().join(href).is_file(),
                    "{file}: {href}"
                );
            }
        }
    }
}
