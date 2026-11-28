use super::{Error, error};
use crate::content_identity::fnv1a;
use std::{ops::Range, path::Path};

const PREFIX: &str = "anchorbook:bootstrap";
const START: &str = "<!-- anchorbook:bootstrap:start v1 -->";
const GENERATED: &str = "<!-- anchorbook:bootstrap:generated engine=";
const END: &str = "<!-- anchorbook:bootstrap:end -->";

fn occurrences(bytes: &[u8], needle: &[u8]) -> Vec<usize> {
    bytes
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, b)| (b == needle).then_some(i))
        .collect()
}

fn line(bytes: &[u8], at: usize) -> Range<usize> {
    let start = bytes[..at]
        .iter()
        .rposition(|b| *b == b'\n')
        .map_or(0, |i| i + 1);
    let end = bytes[at..]
        .iter()
        .position(|b| *b == b'\n')
        .map_or(bytes.len(), |i| at + i + 1);
    start..end
}

fn line_text<'a>(bytes: &'a [u8], range: &Range<usize>) -> Option<&'a str> {
    std::str::from_utf8(&bytes[range.clone()])
        .ok()
        .map(|s| s.trim_end_matches(['\r', '\n']))
}

pub(super) fn existing(path: &Path, bytes: &[u8]) -> Result<Option<Range<usize>>, Error> {
    let positions = occurrences(bytes, PREFIX.as_bytes());
    if positions.is_empty() {
        return Ok(None);
    }
    let invalid = || {
        error(
            path,
            Some(
                1 + bytes[..positions[0]]
                    .iter()
                    .filter(|b| **b == b'\n')
                    .count(),
            ),
            "malformed or duplicate bootstrap markers; reconcile the owned section before updating",
        )
    };
    if positions.len() != 3 {
        return Err(invalid());
    }
    let start = line(bytes, positions[0]);
    let metadata = line(bytes, positions[1]);
    let end = line(bytes, positions[2]);
    if line_text(bytes, &start) != Some(START)
        || line_text(bytes, &end) != Some(END)
        || start.end != metadata.start
        || metadata.end > end.start
    {
        return Err(invalid());
    }
    let (version, digest) = line_text(bytes, &metadata)
        .and_then(|s| s.strip_prefix(GENERATED))
        .and_then(|s| s.strip_suffix(" -->"))
        .and_then(|s| s.split_once(" fnv1a64="))
        .ok_or_else(invalid)?;
    if version.is_empty()
        || !version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
        || digest.len() != 16
        || !digest
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(invalid());
    }
    let body = std::str::from_utf8(&bytes[metadata.end..end.start]).map_err(|_| invalid())?;
    if fnv1a(body.replace("\r\n", "\n").as_bytes()) != digest {
        return Err(error(
            path,
            Some(
                1 + bytes[..metadata.end]
                    .iter()
                    .filter(|b| **b == b'\n')
                    .count(),
            ),
            "managed bootstrap text was edited; move local instructions outside the markers and restore the generated body before updating",
        ));
    }
    Ok(Some(start.start..end.end))
}

pub(super) fn block(body: &str, version: &str, newline: &str) -> Vec<u8> {
    format!(
        "{START}\n{GENERATED}{version} fnv1a64={} -->\n{body}{END}\n",
        fnv1a(body.as_bytes())
    )
    .replace('\n', newline)
    .into_bytes()
}

pub(super) fn migrate(path: &Path, bytes: &[u8], passage: &[u8]) -> Result<Range<usize>, Error> {
    if passage.is_empty() {
        return Err(error(path, None, "the migration passage must not be empty"));
    }
    let matches = occurrences(bytes, passage);
    if matches.len() != 1 {
        return Err(error(
            path,
            None,
            "the exact migration passage must occur once; it is missing, changed, or ambiguous",
        ));
    }
    let start = matches[0];
    let end = start + passage.len();
    if (start != 0 && bytes[start - 1] != b'\n') || (end != bytes.len() && bytes[end - 1] != b'\n')
    {
        return Err(error(
            path,
            None,
            "the migration passage must select whole lines",
        ));
    }
    Ok(start..end)
}

pub(super) fn newline(bytes: &[u8]) -> &'static str {
    match bytes.iter().position(|b| *b == b'\n') {
        Some(i) if i > 0 && bytes[i - 1] == b'\r' => "\r\n",
        _ => "\n",
    }
}
