# Book Themes

A Book theme controls the reading surface, typography, navigation, and treatment of records and diagrams. The author chooses the available themes in `book.toml`. Readers choose an appearance in the toolbar and can follow the same chapter and record links in every theme.

## Anchors

> **`A-select-book-theme`**: **A named theme follows the reader through the Book**
> Property: A Book using the theme switcher opens in its configured default. Readers can select a registered theme or the standard mdBook appearance without leaving the current passage. Where browser storage is available, their choice applies on subsequent visits to that Book. A missing choice falls back to the current default.
> Authority: `R-swappable-book-themes`
> - Criterion `configured-choices` [test]: Build Books with zero, one, and two named themes. Check that the published pages identify the registered choices and configured default, including the standard appearance. Change the default independently of stylesheet order.
> - Criterion `reading-continuity` [test]: Switch by keyboard in a nested chapter and check that the fragment, focus, and open disclosures persist. Follow a record link and reload to check the Book-scoped preference. Remove the saved choice and check that the current default applies. With storage blocked, switching still works. With scripts disabled or in print, the content remains readable.

## Registering a theme

To add the switcher to another Book, copy `book/assets/book-themes.js` to `assets/book-themes.js` inside its Markdown source directory. At the project root, include `theme/head.hbs`, the theme directories you want under `theme/books/`, and any shared stylesheets you list in `additional-css`.

In `book.toml`, mdBook’s `theme` setting selects the default theme directory. Register each choice by listing `theme/books/<name>/style.css` in `additional-css`. The directory name is the theme’s stable identity, written in lowercase words separated by hyphens. The toolbar displays `robot-rainbow` as **Robot Rainbow**.

```toml
[output.html]
theme = "theme/books/robot-rainbow"
additional-css = [
    "theme/layout.css",
    "theme/navigation.css",
    "theme/diagrams.css",
    "theme/books/robot-rainbow/style.css",
]
```

To offer a second theme, add its stylesheet to the list. Change `theme` to its directory to make it the default. Set `theme = "theme"` to open in the standard **mdBook** appearance while still offering the registered choices. A new Book with no registered themes opens in the standard mdBook appearance and uses mdBook’s color-scheme control. Shared styles such as `navigation.css` apply to every choice. These settings belong to the [HTML renderer configuration](configuration.md).

## Reader controls

The **Book theme** selector applies the design to the current page. The paintbrush controls mdBook's **color scheme**, including the system preference. Robot Rainbow follows that scheme for the page and its diagrams. mdBook supplies the matching code highlighting.

The switcher reads the registered source names before the page paints. It restores a saved name only if the current Book still offers it. The preference is scoped to the Book's root path on its origin, so two Books served by the same host can have different selections. If storage is unavailable, switching still works for the current page. With scripting disabled the author’s default stylesheet applies directly, including in the table of contents.

## Writing a theme

Each theme directory contains `style.css` and mdBook’s `head.hbs` partial. Copy the two-line partial from `theme/books/robot-rainbow/` and change `data-book-default` to the new name. The partial passes the original TOML paths to the shared switcher in `book/assets/book-themes.js`. This keeps saved names stable when mdBook fingerprints published stylesheets.

Scope the stylesheet to the selected name and include the default selector for reading without scripting. A theme called `field-notes` could start here.

```css
@media screen {
    :root[data-book-theme="field-notes"],
    :root:not([data-book-theme]):has(script[data-book-default="field-notes"]) {
        --bg: light-dark(#fffaf1, #1c2028);
        --fg: light-dark(#212836, #e9e2d4);
        --links: light-dark(#045c76, #8ddbeb);
    }
}
```

Use mdBook's color variables for components shared with the renderer. Scope screen-specific surfaces and navigation to `@media screen` so the printed Book keeps its ink-friendly layout. The switcher changes a single attribute on the document. Existing record fragments, disclosure controls, and keyboard focus stay in place. [Record Rendering](record-rendering.md#reader-presentation) defines those interactions and the fields available in print.

## Robot Rainbow

The palette comes from the robot illustration in [Anchoring Our Mental Model](https://nappingtoheavymetal.com/post/2026-10-10-anchoring-our-mental-model/). The blue sky (`#409cf3`) and turquoise cloud (`#32d6ee`) carry through the chapter headings and navigation. The plume supplies gold (`#ffc43f`), coral (`#f1532d`), rose (`#db4c91`), and orchid (`#9145b9`). Thin rules and record edges carry the bright colors. Dark blue ink on warm paper carries the prose, with lighter ink on a deep blue surface in dark mode.

The [Anchor Graph](anchor-graph.md#records-and-citations) uses the same colors as the record cards. The Mermaid classes `record-anchor`, `record-decision`, and `record-requirement` give those nodes sky, orchid, and rose fills. Ordinary flowchart steps also use sky. Gold picks out decision diamonds and sequence notes. In [sequence diagrams](record-rendering.md#mdbook-integration), teal arrows carry messages and orchid frames group alternatives and loops. Wide diagrams scroll inside their panels. Switching the Book theme restyles the diagram in place.
