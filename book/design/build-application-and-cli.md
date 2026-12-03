# Commands and Build Flow {#build-application-and-cli}

Projects use `anchorbook` to call engine operations from a terminal or CI and `mdbook build` to produce the rendered Book. A project's Rust tests can call the same library operations. [Project Integration](project-integration.md) describes how a project supplies the engine and configures these entry points. The [system operations](system-overview.md#operations) also cover initializing a new Book, adopting an existing one, and materializing managed content.

| Entry point | What the caller receives |
| --- | --- |
| `anchorbook bootstrap` | Install or update the engine-owned entry instructions for agents as described in [Project Integration](project-integration.md). |
| `anchorbook contract` | The working contract packaged with the engine. `--config PATH` selects guidance for the project's phase. See [Contract delivery](system-overview.md#contract-delivery). |
| `anchorbook check --config PATH` | Findings about the Book's layout, navigation, and configured roles. [Structural Checking](structural-checking.md) defines the rules and [Checking Diagnostics](check-diagnostics.md) defines the report and exit status. |
| `anchorbook verify --config PATH` | Evidence by anchor and criterion, and the results of checking completion claims. See [Running Verification](verification-evidence.md). |
| `anchorbook proof --config PATH` | The outcome of running the project's configured proof targets. See [CI proof gate](verification-evidence.md#ci-proof-gate). |
| `mdbook build` | The rendered Book. mdBook invokes `anchorbook md` as its [preprocessor](record-rendering.md#mdbook-integration). |

During a build, the preprocessor checks the Book's structure before rendering. When the project configures build evidence, verification runs first and hands its completed report to the rendering step. The [build evidence handoff](verification-evidence.md#book-build-evidence) defines how the build checks that the report matches its inputs.
