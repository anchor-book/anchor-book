use super::{
    GraphPage,
    html::{escape, required_methods},
    links,
};
use crate::records::{Record, RecordData, RecordInventory};
use pulldown_cmark::{Event, Parser, TagEnd};
use std::{collections::BTreeMap, fmt::Write, path::Path};

/// A viewer selection and a definition need distinct targets in mdBook's print page.
pub(super) fn fragment(id: &str) -> String {
    format!("ab-graph-{id}")
}

fn text_link(out: &mut String, record: &Record) {
    write!(
        out,
        "<li><a href=\"#ab-graph-text-{0}\">{1} <small>({0})</small></a></li>",
        record.id(),
        escape(record.title())
    )
    .expect("writing to String");
}

/// The excerpt is plain text. Formatted links and fields live in the definition.
fn excerpt(markdown: &str) -> String {
    let mut text = String::new();
    for event in Parser::new(markdown) {
        match event {
            Event::Text(value)
            | Event::Code(value)
            | Event::Html(value)
            | Event::InlineHtml(value) => text.push_str(&value),
            Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Paragraph) => text.push('\n'),
            _ => {}
        }
    }
    escape(text.trim_end())
}

fn relationships<'a>(
    out: &mut String,
    label: &str,
    class: &str,
    empty: &str,
    ids: impl ExactSizeIterator<Item = &'a str>,
    inventory: &RecordInventory,
) {
    write!(out, "<div class=\"{class}\"><strong>{label}</strong>").expect("writing to String");
    if ids.len() == 0 {
        write!(out, "<p>{empty}</p>").expect("writing to String");
    } else {
        out.push_str("<ul>");
        for id in ids {
            text_link(out, inventory.get(id).expect("validated citation"));
        }
        out.push_str("</ul>");
    }
    out.push_str("</div>");
}

pub(super) fn viewer(
    page: &GraphPage<'_>,
    inventory: &RecordInventory,
    routes: &BTreeMap<&Path, Vec<String>>,
) -> String {
    if inventory.is_empty() {
        return "\n\n<p>This Book has no anchors, decisions, or requirements yet.</p>\n".into();
    }

    let citations: usize = inventory.records().map(|r| r.references().len()).sum();
    let mut out = format!(
        "\n\n<section class=\"ab-graph\" id=\"ab-graph-home\" aria-label=\"Anchor Graph\">\n\
         <div class=\"graph-toolbar\"><span>{} records · {citations} citations</span>\
         <a class=\"graph-map-only\" href=\"#ab-graph-index\">Text index</a>\
         <a class=\"graph-text-only\" href=\"#ab-graph-home\">Open map</a></div>\n",
        inventory.len()
    );
    out.push_str(include_str!("assets/graph.html").trim());
    out.push_str("\n<section class=\"graph-text\" aria-label=\"Graph as text\"><h2 id=\"ab-graph-index\">Text index</h2><ul>");
    for record in inventory.records() {
        text_link(&mut out, record);
    }
    out.push_str("</ul>\n");
    for record in inventory.records() {
        let id = record.id();
        let (kind, statement) = match record.data() {
            RecordData::Anchor(a) => ("Anchor", &a.property),
            RecordData::Decision(d) => ("Decision", &d.choice),
            RecordData::Requirement(r) => ("Requirement", &r.statement),
        };
        let path = record.location().path();
        let definition = links::relative(&routes[page.source], &routes[path], id);
        write!(
            out,
            "<article class=\"graph-entry\" id=\"{}\" data-kind=\"{kind}\">\
             <h3><span id=\"ab-graph-text-{id}\">{}</span></h3>\
             <p>{kind} · <code>{id}</code> · <span class=\"graph-chapter\">{}</span></p>\
             <p class=\"graph-statement\">{}</p>",
            fragment(id),
            escape(record.title()),
            escape(page.names[path]),
            excerpt(statement)
        )
        .expect("writing to String");
        relationships(
            &mut out,
            "Cites",
            "graph-cites",
            "This record cites no authority.",
            record.references().iter().map(|r| r.id.as_str()),
            inventory,
        );
        relationships(
            &mut out,
            "Cited by",
            "graph-cited-by",
            "No record cites this one.",
            inventory.backlinks(id).iter().map(String::as_str),
            inventory,
        );
        if let RecordData::Anchor(anchor) = record.data() {
            out.push_str("<section class=\"graph-criteria\"><h4>Verification criteria</h4><ul>");
            for criterion in &anchor.criteria {
                let target = links::criterion_fragment(id, &criterion.id);
                let href = links::relative(&routes[page.source], &routes[path], &target);
                write!(
                    out,
                    "<li><a href=\"{}\">{}</a> <small>Required verification: {}</small></li>",
                    escape(&href),
                    escape(&criterion.id),
                    required_methods(criterion)
                )
                .expect("writing to String");
            }
            out.push_str("</ul></section>");
        }
        writeln!(
            out,
            "<p><a class=\"graph-definition\" href=\"{}\">Open in chapter</a> · \
             <a href=\"#ab-graph-index\">Text index</a></p></article>",
            escape(&definition)
        )
        .expect("writing to String");
    }
    out.push_str(concat!(
        "</section></section>\n\n<style>\n",
        include_str!("assets/graph.css"),
        "\n</style>\n\n<script>\n",
        include_str!("assets/graph.js"),
        "\n</script>\n"
    ));
    out
}
