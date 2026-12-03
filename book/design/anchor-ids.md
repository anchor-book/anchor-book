# Anchor IDs

An anchor ID names the property an anchor guarantees and identifies it throughout the Book. References, evidence links, fragments, diagnostics, and search results use that same ID. Its kind code distinguishes the anchor from a requirement or a decision wherever the ID appears.

## Record and criterion IDs

The [record heading](anchor-definitions.md#heading) gives each record a unique ID. The ID is the only place the heading states the kind.

| Kind | Code | What the name identifies | Example |
| --- | --- | --- | --- |
| Anchor | `A` | The guaranteed property, beginning with its capability word | `A-check-observation-only` |
| Requirement | `R` | The required outcome or constraint | `R-observation-only` |
| Decision | `D` | The selected approach | `D-separate-check-and-repair` |

A hyphen separates the kind code from the name. The name starts with a lowercase ASCII letter and consists of lowercase ASCII letters and digits in hyphen-separated words. The full ID matches `^[ARD]-[a-z][a-z0-9]*(-[a-z0-9]+)*$`. `D-utf8-paths` is valid. `D-12` and `R-2026-01` start their names with digits and fail validation.

Anchors that constrain the same capability share a first word, such as `check`, `records`, `render`, or `verify`. The project's design chapters establish those words. Name an anchor for the behavior it guarantees. Its tests and implementation can change while the guarantee holds.

A criterion ID names what verification establishes and is unique within its anchor. It omits the kind code and the anchor's capability word. For example, `file-preservation` is a criterion of `A-check-observation-only`. An [evidence link](verification-evidence.md#evidence-links) joins them as `A-check-observation-only#file-preservation`.

## Naming and stability

Choose a name that identifies its meaning alone. Most names need two to five words. Dates, version numbers, statuses, owners, and chapter locations do not belong in IDs. Write each ID in a code span in both records and prose so a search for `` `D- `` finds intended mentions of decisions.

An ID stays with its record when the title, file, or position changes. If a proposed ID misdescribes its record, correct it together with its references, evidence links, and fragment links. When a guarantee, required outcome, or decision changes meaning, give the new record its own ID and reserve the original ID for its original meaning.

The [record reader](anchor-definitions.md#A-records-named-identifiers) checks ID syntax and the kind codes permitted in each reference field. Reviewers judge whether the name describes the record accurately.
