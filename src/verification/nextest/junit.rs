//! Read the JUnit format emitted by nextest. Only an unambiguous testcase in a
//! complete report whose outcomes agree with the process status supplies evidence.
use super::TestOutcome;
use roxmltree::{Document, Node};
use std::collections::BTreeMap;

pub(super) type Cases = BTreeMap<(String, String), TestOutcome>;

pub(super) fn parse(xml: &str, tests_failed: bool) -> Result<Cases, String> {
    let document = Document::parse(xml).map_err(|error| error.to_string())?;
    let root = document.root_element();
    validate_structure(root)?;

    let mut cases = BTreeMap::new();
    let mut totals = Counts::default();
    for suite in root.children().filter(Node::is_element) {
        let mut counts = Counts::default();
        for case in suite
            .children()
            .filter(|node| node.has_tag_name("testcase"))
        {
            let identity = |key| {
                case.attribute(key)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
                    .ok_or_else(|| format!("testcase is missing {key}"))
            };
            let key = (identity("classname")?, identity("name")?);
            let outcome = counts.record(case)?;
            cases
                .entry(key)
                .and_modify(|seen| *seen = None)
                .or_insert(Some(outcome));
        }
        counts.check(suite)?;
        totals.tests += counts.tests;
        totals.failures += counts.failures;
        totals.errors += counts.errors;
        totals.skipped += counts.skipped;
    }
    totals.check(root)?;
    if tests_failed != (totals.failures > 0 || totals.errors > 0) {
        return Err(format!(
            "runner status disagrees with {} failed and {} errored testcases",
            totals.failures, totals.errors
        ));
    }
    Ok(cases
        .into_iter()
        .filter_map(|(id, outcome)| outcome.map(|outcome| (id, outcome)))
        .collect())
}

/// Output, properties, and retry history can accompany a case. They cannot
/// introduce another suite, testcase, or final outcome.
fn validate_structure(root: Node<'_, '_>) -> Result<(), String> {
    if root.tag_name() != "testsuites".into() {
        return Err("expected a testsuites root element".into());
    }
    for parent in root.descendants().filter(Node::is_element) {
        let container = parent.tag_name().name();
        for child in parent.children() {
            if child.is_text()
                && matches!(
                    container,
                    "testsuites" | "testsuite" | "testcase" | "properties"
                )
                && child.text().is_some_and(|text| !text.trim().is_empty())
            {
                return Err(format!("unexpected text inside {container}"));
            }
            if !child.is_element() {
                continue;
            }
            let name = child.tag_name().name();
            let allowed = match container {
                "testsuites" => name == "testsuite",
                "testsuite" => matches!(
                    name,
                    "testcase" | "properties" | "system-out" | "system-err"
                ),
                "testcase" => matches!(
                    name,
                    "failure"
                        | "error"
                        | "skipped"
                        | "properties"
                        | "system-out"
                        | "system-err"
                        | "flakyFailure"
                        | "flakyError"
                        | "rerunFailure"
                        | "rerunError"
                ),
                "properties" => name == "property",
                "flakyFailure" | "flakyError" | "rerunFailure" | "rerunError" => {
                    matches!(name, "stackTrace" | "system-out" | "system-err")
                }
                _ => false,
            };
            if !allowed || child.tag_name().namespace().is_some() {
                return Err(format!("unexpected {name} element inside {container}"));
            }
        }
    }
    Ok(())
}

#[derive(Default)]
struct Counts {
    tests: usize,
    failures: usize,
    errors: usize,
    skipped: usize,
}

impl Counts {
    fn record(&mut self, case: Node<'_, '_>) -> Result<TestOutcome, String> {
        let mut status = None;
        let mut failed_rerun = false;
        for child in case.children().filter(Node::is_element) {
            let name = child.tag_name().name();
            match name {
                "failure" | "error" | "skipped" => {
                    if status.replace(name).is_some() {
                        return Err("testcase has multiple final outcomes".into());
                    }
                }
                "rerunFailure" | "rerunError" => failed_rerun = true,
                _ => {}
            }
        }
        self.tests += 1;
        Ok(match status {
            Some("failure") => {
                self.failures += 1;
                TestOutcome::Failed
            }
            Some("error") => {
                self.errors += 1;
                TestOutcome::Failed
            }
            _ if failed_rerun => return Err("rerun failure without a failed testcase".into()),
            Some(_) => {
                self.skipped += 1;
                TestOutcome::Skipped
            }
            None => TestOutcome::Passed,
        })
    }

    fn check(&self, element: Node<'_, '_>) -> Result<(), String> {
        for (name, actual) in [
            ("tests", self.tests),
            ("failures", self.failures),
            ("errors", self.errors),
            ("skipped", self.skipped),
        ] {
            if let Some(value) = element.attribute(name)
                && value.parse::<usize>() != Ok(actual)
            {
                return Err(format!(
                    "{} declares {name}={value:?}, testcases give {actual}",
                    element.tag_name().name()
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unique_cases_and_their_final_outcomes_count() {
        let xml = r#"<?xml version="1.0"?>
<testsuites tests="9" errors="1" failures="1" skipped="1">
  <testsuite name="p::t" tests="3" failures="1" errors="1" skipped="0">
    <properties><property name="seed" value="1"/></properties>
    <testcase name="a::passes" classname="p::t" time="0.1">
      <properties><property name="attempt" value="1"/></properties>
    </testcase>
    <testcase name="a::fails" classname="p::t"><failure>boom</failure><rerunFailure/></testcase>
    <testcase name="errors" classname="p::t"><error message="x"/></testcase>
  </testsuite>
  <testsuite name="p" tests="6" failures="0" errors="0" skipped="1">
    <testcase name="skipped" classname="p"><skipped/></testcase>
    <testcase name="output" classname="p"><system-out><![CDATA[<failure/>]]></system-out></testcase>
    <testcase name="retried" classname="p"><flakyError><stackTrace>x</stackTrace></flakyError></testcase>
    <testcase name="twice" classname="p"/>
    <testcase name="twice" classname="p"/>
    <!-- <testcase name="comment" classname="p"/> -->
    <testcase
      name='escaped&#38;' classname='p&lt;x&gt;'/>
  </testsuite>
</testsuites>"#;
        let cases = parse(xml, true).unwrap();
        let get =
            |class: &str, name: &str| cases.get(&(class.to_owned(), name.to_owned())).copied();
        assert_eq!(get("p::t", "a::passes"), Some(TestOutcome::Passed));
        assert_eq!(get("p::t", "a::fails"), Some(TestOutcome::Failed));
        assert_eq!(get("p::t", "errors"), Some(TestOutcome::Failed));
        assert_eq!(get("p", "skipped"), Some(TestOutcome::Skipped));
        assert_eq!(get("p", "output"), Some(TestOutcome::Passed));
        assert_eq!(get("p", "retried"), Some(TestOutcome::Passed));
        assert_eq!(get("p", "twice"), None);
        assert_eq!(get("p", "comment"), None);
        assert_eq!(get("p<x>", "escaped&"), Some(TestOutcome::Passed));
        assert_eq!(cases.len(), 7);
    }

    #[test]
    fn empty_runs_are_valid_and_ambiguous_or_misplaced_results_are_unusable() {
        assert!(parse("<testsuites tests='0'/>", false).unwrap().is_empty());
        for xml in ["", "<testcase name=\"x\"", "<testsuites/><testsuites/>"] {
            assert!(parse(xml, false).is_err(), "{xml}");
        }
        for body in [
            "<testcase name='n'/>",
            "<testcase classname='c'/>",
            "<testcase name='n' classname='c'><error/><skipped/></testcase>",
            "<testcase name='n' classname='c'><rerunFailure/></testcase>",
            "<testcase name='n' classname='c'><system-out><failure/></system-out></testcase>",
            "<properties><testcase name='n' classname='c'/></properties>",
            "<testcase name='n' classname='c'/><skipped/>",
        ] {
            let xml = format!("<testsuites><testsuite>{body}</testsuite></testsuites>");
            for tests_failed in [false, true] {
                assert!(parse(&xml, tests_failed).is_err(), "{xml}");
            }
        }
    }
}
