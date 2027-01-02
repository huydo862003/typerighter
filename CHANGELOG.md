## [0.78.2] - 2027-01-02

### Fixed

- crates/typedown-server
  - Suppress bare scope symbols, resource names, and boolean keywords inside quoted string literals during completion

## [0.78.1] - 2027-01-02

### Fixed

- packages/typerighter
  - Handle `T[]` array shorthand in `convertPrimitiveTypeToSchema` so union props like `deck?: string | string[]` on builtin components (e.g. `flashcard`) are preserved in `builtin-components.json`

## [0.78.0] - 2027-01-02

### Added

- crates/typedown-server, editors/nvim, editors/vscode
  - Add frontmatter-wide forward-link code action (handles scalar and list-of-resource fields, disambiguates multiple fields with a `Select` prompt)
  - Copy matching non-computed source frontmatter fields (including unsaved editor edits and subtype-compatible types) when scaffolding linked resources
  - Edit existing target frontmatter in place for backward links (scalar, block list, flow list, and missing fields)
  - Add interactive prompt wizard with numbered `Select` choices (`1,2,3` or exact value), validation roundtrip, and back navigation in Neovim and VSCode; add filename tab-completion relative to the source file directory in Neovim
  - Suggest declared schema field names inside `follow("...")` and `follow_back(Schema, "...")`
  - Prefix wrapped `fref` completion labels with `<Schema>: `

### Fixed

- crates/typedown-lang, crates/typedown-server
  - Block assignments to computed fields on schema instances (`computed-field-assignment`) and exclude computed fields from forward/backward link candidates
  - Respect list vs scalar field types when generating backward link templates
  - Generate `# _label` from the deslugified, capitalized filename instead of the schema name for linked resources and empty-file snippets
  - Suppress `fref` suggestions inside string literal and string-literal-union fields (such as `tags`)
  - Fix `resolve_relative_path` leading slash at vault root, whole-token matching in `resolve_backward_link_field`, silent empty field fallback, and URI scheme fallback for new files

## [0.77.2] - 2027-01-02

### Performance

- crates/typedown-server, crates/typedown-types
  - Borrow `project.value(&self.db).files` in `Analysis::file_rope` instead of cloning the full map on every lookup
  - Use `FxBuildHasher` for `lasso::ThreadedRodeo` in `IStr` instead of `RandomState`
  - Lazily load `file_rope` in `publish_diagnostics_for_project` only when a file has diagnostics or lint is enabled

## [0.77.1] - 2027-01-02

### Performance

- crates/typedown-server, crates/typedown-lang
  - Debounce full-vault diagnostics on schema, config, create, and delete events via a dedicated thread
  - Run full-vault diagnostics on a dedicated bounded rayon thread pool so interactive LSP requests stay responsive
  - Reduce `host.write()` contention by parsing text notifications before acquiring the write lock and using `host.read().snapshot()` on `didSave`
  - Handle config file diagnostics directly on `didOpen`/`didChange` and avoid cloning the project files map

## [0.77.0] - 2027-01-02

### Performance

- crates/typedown-lang, crates/typedown-server, crates/typedown-types
  - Migrate all internal state to interned strings (IStr), eliminating redundant allocations across the type system, AST, name resolver, and evaluator
  - Use FxHash-based collections (HashMap, HashSet, DashMap) for faster hashing
  - Optimize children iterator and Ord implementation

## [0.76.1] - 2026-12-29

### Performance

- crates/typedown-lang, packages/typerighter
  - Optimize ssg rendering
  - Intern short strings, avoid interning long strings
  - Cache nodes/tokens' hashes

## [0.76.0] - 2026-12-27

### Added

- crates/typedown-lang, packages/typerighter
  - Support review mode for glossary index

## [0.75.6] - 2026-12-25

### Fixed

- crates/typedown-lang
  - Formatter and linter should flag extra indent
  - Remove some shortcode

## [0.75.5] - 2026-12-21

### Added

- packages/typerighter
  - Support :emoji: shortcodes for emojis

## [0.75.4] - 2026-12-20

### Fixed

- packages/typerighter
  - Fix margin of image preview in frontmatter

## [0.75.3] - 2026-12-15

### Fixed

- editors/vscode
  - Preview panel not respecting project root

## [0.75.2] - 2026-12-15

### Fixed

- editors/vscode
  - Preview panel not respecting base path

## [0.75.1] - 2026-12-14

### Misc

- editors/vscode
  - Make vscode engine compatible with @types/vscode

## [0.75.0] - 2026-12-14

### Performance

- crates/typedown-incremental, crates/typedown-lang
  - Rewrite engine, simplify internals & speed up using task-based concurrency
- packages/typerighter
  - Batch RPC requests in build

## [0.74.3] - 2026-12-09

### Performance

- crates/typedown-server
  - Parallelize various rpc methods
- crates/typedown-incremental
  - Avoid some allocations on hot path

## [0.74.2] - 2026-12-09

### Fixed

- crates/typedown-lang
  - Critical fix where evaluate_typ is reverted to a plain function

## [0.74.1] - 2026-12-08

### Fixed

- crates/typedown-lang
  - Footnote refs and definitions with multi-token labels (e.g. `[^l2]`, `[^my-note]`) now parse correctly
  - Formatter no longer drops footnote definitions
  - Consecutive footnote definitions no longer require blank lines between them

## [0.74.0] - 2026-12-08

### Added

- packages/typerighter, crates/typedown-lang
  - Allow deep links to pdf

## [0.73.3] - 2026-12-08

### Fixed

- packages/typerighter
  - Text selection should cover full text in pdf viewer

## [0.73.2] - 2026-12-08

### Added

- crates/typedown-server
  - Footnote hover (shows definition text on `[^label]`)
  - Footnote completion (suggests existing labels when typing `[^`)
- packages/typerighter
  - Pele replaces Mermaid for diagram rendering (CSS-variable-themed SVG)
  - Container queries for side-panel-aware responsive layout
  - Diagram tooltips on toolbar buttons
  - `<mark>` dark theme styling

### Changed

- packages/typerighter
  - Diagram click no longer opens overlay (button only)
  - Diagram wheel pans without Ctrl (Ctrl+wheel zooms)
  - Diagram cursor changed from zoom to grab
  - PDF viewer loads pdfjs from CDN instead of bundling
  - Viewport media queries converted to container queries (9 files)

### Fixed

- packages/typerighter
  - PDF text layer selection alignment
  - Knowledge graph repaints on page navigation
  - D2 diagrams use transparent background
  - Edge label text halo prevents overlap with lines
  - Image dimension resolution for relative paths

## [0.73.1] - 2026-12-08

### Fixed

- packages/typerighter
  - Scaffolding of lazy.nvim plugin
  - Skip sample content when scaffolding with typedown.yaml

## [0.73.0] - 2026-12-07

### Added

- crates/typedown-lang
  - Wiki links (`[[Note]]`, `[[Note|Display]]`, `[[Note#Heading]]`, `[[Note#^blockid]]`) with go-to-definition, find-references, and rename support
  - Document headings and block IDs tracked as symbols; wiki links resolve to them
  - `==highlight==` syntax renders as `<mark>` with CSS styling
  - `%%comment%%` syntax stripped from all output (HTML, markdown, plain text)
  - Footnotes `[^label]` with inline refs, block definitions, and rendered `<section class="td-footnotes">` with backrefs
  - Footnote go-to-definition, find-references, rename, broken ref and unused definition diagnostics
  - Obsidian-style callouts `> [!note]` and `> [!warning] Title` parsed natively as `MdContainerBlock`
  - Vault file index (`VaultFileIndex`) for O(log n) wiki link resolution with Obsidian-style heuristics
- crates/typedown-server
  - Single-pass body linting for broken wiki links, broken footnote refs, and unused footnote definitions
  - Footnotes integrated into name resolution system (symbols, referee, resolution index)
- editors/vscode
  - `Ctrl+G` forwarded to preview webview for knowledge graph toggle
  - Paste asset handler uses `workspace.fs` for proper file watcher notifications
  - `detectPackageManager` and `findProjectRoot` utilities
  - Preview resolves project root from active file, not workspace folder
  - TextMate highlighting for `==highlight==`, `%%comment%%`, `[^footnote]`, and `[^label]: definition`
- editors/zed
  - Highlight and comment tree-sitter highlighting
- packages/typerighter
  - Side panel infrastructure (`TdSidePanel` + `useSidePanel`) with side-by-side and overlay modes
  - PDF viewer using native browser iframe (zero bundle size)
  - Knowledge graph opens in side panel on large screens, overlay on smaller
  - Shared breakpoints composable (`useBreakpoint`, `useCanSidePanel`)
  - CSS for `<mark>` highlights, `.td-footnotes` section, `.td-wiki-link-broken` styling
  - Knowledge graph: centered on init, `requestIdleCallback` deferred loading, NaN zoom guard

### Changed

- crates/typedown-lang
  - **Breaking**: Container shorthand syntax changed from `[[name {props}]]` to `[[[name {props}]]]` (triple brackets) to disambiguate from wiki links
  - `file_document_symbols` unified into single AST walk (was 3 separate queries), moved to `name_resolver/`
  - `slugify` moved to `typedown-types` crate, re-exported from `db::utils`
  - `db::utils` split into `format.rs`, `path.rs`, `vault.rs`
  - `find_file_by_resource_name` renamed from `find_file_by_note_name`
- crates/typedown-server
  - Internal files (`_types`, `_partials`) excluded from knowledge graph
- packages/typerighter
  - Knowledge graph: `autoPauseRedraw(false)` for immediate scroll/pan interactivity

## [0.72.6] - 2026-12-06

### Added

- crates/typedown-lang
  - Inline formatting (bold, italic, strikethrough) supported inside link text
  - Tests for link text with inline elements, unclosed bold, and mixed formatting
- packages/typerighter
  - Apple touch icon generated during scaffold (`npx typerighter init`)
  - Very small screen layout (< 24rem): hide non-essential header chrome, scale headings
  - Prev/next titles clamped to 3 lines

### Fixed

- crates/typedown-lang
  - Formatter no longer inserts blank line before nested list in parent item
- crates/typedown-server
  - Extensionless links resolve to `.td` only (`.md` does not fallback to `.md.td`)
- packages/typerighter
  - Properties box scrolls instead of clipping on small screens

## [0.72.5] - 2026-12-04

### Added

- editors/vscode
  - LSP crash recovery via LanguageClient errorHandler (up to 3 restarts)
  - LSP and RPC server stderr captured for crash diagnostics
  - Preview opens to the currently active file
  - Preview resolves typerighter from node_modules/.bin, falls back to npx via which/where
- crates/typedown-server
  - Cancelled panic hook in LSP binary (matches RPC server)
  - Cache dump timeout and panic catch in multiproject save (matches RPC server)
- packages/typerighter
  - Very small screen layout (< 24rem): hide non-essential header chrome

### Fixed

- crates/typedown-server
  - LSP server error no longer drops cache without saving
  - Typo in env var check (`vaule` -> `value`)
- editors/vscode
  - Preview navigateTo converts Uri to workspace-relative path
  - Preview resolves `.cmd` extension on Windows
  - Preview shows actionable error on exit code 127
- packages/typerighter
  - Header overflow on mobile (flex-shrink, min-width, overflow)
  - Properties box scrolls instead of clipping on small screens
  - Prev/next titles clamped to 3 lines

## [0.72.4] - 2026-12-04

### Fixed

- editors/vscode
  - Revert auto insert enter for wrapping, but enable vscode auto wrap instead

## [0.72.3] - 2026-12-04

### Fixed

- editors/vscode
  - Preview panel: spawn dev server with `shell: true` on all platforms, fixing `ENOENT` on Arch Linux and other systems where `npx` is managed by nix/nvm/fnm

## [0.72.2] - 2026-12-03

### Added

- editors/vscode
  - Preview button in editor title bar for `.td` files
  - LaTeX injection for math spans (colorful `\frac`, `\text`, etc.)
  - Token colors for math, headings, code spans, links, containers, checkboxes, tables
  - Display math `$$...$$` on a single line now highlighted

### Fixed

- crates/typedown-lang
  - Diagnostic messages now start with a capital letter
  - Paragraph continuation preserves spaces inside inline code spans
- crates/typedown-server
  - LSP handles SIGTERM gracefully, saves cache before exit
- editors/vscode
  - Syntax highlighting grammar fixes applied to json5 source (were lost on rebuild)
  - LSP server process killed on extension dispose (no zombie processes)
  - `build:local` removes old binary before copy to avoid ETXTBSY
  - Table highlighting works with leading whitespace
  - Container `:::` supports nested containers in grammar
  - Inline math `$` no longer matches `$$`

## [0.72.1] - 2026-12-03

### Fixed

- editors/vscode
  - Syntax highlighting grammar fixes now applied to json5 source (were lost on rebuild from json5)
  - LSP server process killed when extension disposes (no more zombie processes after closing VS Code)

## [0.72.0] - 2026-12-03

### Added

- editors/vscode
  - Live preview panel with singleton dev server (`Typedown: Open Preview`)
  - Decorations for code blocks, math blocks, containers (colored by type), and blockquotes
  - Syntax highlighting for `typedown.yaml` / `typedown.yml` config files

### Fixed

- crates/typedown-lang
  - Paragraph continuation preserves spaces inside inline code and math spans
- editors/vscode
  - `$$` math block detection broken by inline `$` matching
  - Code block syntax injection broken by `{3,5-7}` line range annotation
  - Link/image URL no longer shows underline decoration
  - Container `:::`, slot separator `===`, and `[[shorthand]]` get distinct punctuation colors
  - Auto-wrap avoids stale line references with multi-cursor edits
  - Enter keybinding does not intercept Copilot inline suggestions
  - Preview iframe CSP allows localhost dev server
  - Preview server cleanup works on Windows (taskkill /T)
  - Decoration updates debounced to avoid per-keystroke full scan

## [0.71.6] - 2026-12-03

### Added

- editors/vscode
  - Ordered list continuation increments number on Enter (1. -> 2. -> 3.)
  - Auto-wrap long paragraph lines at configurable column (`typedown.autoWrap.enabled`, `typedown.autoWrap.column`)

### Fixed

- crates/typedown-lang
  - Paragraph continuation lines joined without space in markdown export
  - Mid-line `- ` after bold text no longer parsed as a bullet list
- packages/typerighter
  - Multiple inline knowledge graphs on same page share kapsule state
  - Knowledge graph zoomToFit on empty data produces NaN zoom
- examples
  - Add knowledge graph and paragraph continuation to project tracker

## [0.71.5] - 2026-12-02

- packages/typerighter
  - Remove justify alignment for list items

## [0.71.4] - 2026-11-30

### Added

- packages/typerighter
  - Knowledge graph: tooltips on zoom/focus buttons, fade transition on overlay, fullscreen button on inline graph
  - Knowledge graph: custom canvas renderer with pre-computed colors and neighbor highlighting
  - Ctrl+K opens collapsed sidebar and focuses search
  - Justify alignment for paragraphs and list items

### Fixed

- crates/typedown-lang
  - Mid-line `- ` after bold text (e.g. `**title** - content`) no longer parsed as a bullet list
  - Heading anchor uses `&nbsp;` to stay attached to last word without nesting `<a>` inside `<a>`
- crates/typedown-incremental
  - Flaky `old_finalized_sessions_are_removed` test uses same sort key as GC
- packages/typerighter
  - Knowledge graph: force-graph kapsule export requires double invocation (`module.default()`)
  - Knowledge graph: node click navigates correctly (`router.go` not `router.push`)
  - Knowledge graph: redundant watchers no longer restart simulation causing canvas smearing
  - Header no longer overflows on mobile pushing right icons offscreen
  - Increased spacing around images, graphs, diagrams, and embeds
  - Inline TOC padding increased for breathing room
- homepage
  - Added missing Neovim commands to editor setup docs (backlinks, forward links, toggle, etc.)

## [0.71.3] - 2026-11-27

### Fixed

- packages/typerighter
  - Broken vault build on windows due to path handling

## [0.71.2] - 2026-11-27

### Added

- packages/typerighter
  - Loading indicator for images, videos, and service/generic iframe embeds while loading
- editors
  - Auto-closing pairs for `:::`, `[[ ]]`, `${ }`, `()`, `""`, and `''` across Neovim, VS Code, and Zed

### Fixed

- crates/typedown-lang
  - Highlight the `fref()` call instead of file start `(0, 0)` when `fref()` is missing its required argument
  - Require whitespace, newline, or EOF after `.` in ordered list markers so decimals like `2.4x` do not trigger `missing-required-space`
- crates/typedown-server
  - Rank `fref(...)` completion suggestions by match quality (exact, prefix, substring, other) via `sort_text`
  - Suggest single literal constant values in addition to union enum members in value completions
- editors/nvim
  - Fix Lua syntax error in `vim.bo.formatlistpat`

## [0.71.1] - 2026-11-25

### Fixed

- packages/typerighter
  - Fix wrong router API call in knowledge graph

## [0.71.0] - 2026-11-25

### Added

- packages/typerighter
  - Knowledge graph: tooltips on all zoom/focus buttons
  - Knowledge graph: fade transition on overlay open/close
  - Knowledge graph: labels appear on hover neighbors and when zoomed in
  - Ctrl+K opens collapsed sidebar and focuses search

### Changed

- packages/typerighter
  - Knowledge graph: custom canvas renderer (no gradients/shadows) for better performance at scale
  - Knowledge graph: pre-computed neighbor sets and node colors to avoid per-frame work
  - Knowledge graph: simulation warmup offscreen with auto zoom-to-fit on engine stop
  - Knowledge graph: link culling when zoomed out on large graphs (300+ nodes)
  - Knowledge graph: hierarchy edges are solid, reference edges are dashed

### Fixed

- packages/typerighter
  - Knowledge graph: force-graph kapsule export requires double invocation (`module.default()`)
  - Knowledge graph: clicking a node navigated incorrectly (`router.go` -> `router.push`)
  - Knowledge graph: redundant watchers caused simulation restart and canvas smearing

## [0.70.1] - 2026-11-25

### Fixed

- packages/typerighter
  - Knowledge graph renders empty on first load: link graph virtual module now follows the site data pattern (async fetch with HMR push on completion)

## [0.70.0] - 2026-11-24

### Added

- crates/typedown-server
  - `typedown_build.link_graph` RPC endpoint returns vault pages and their inter-links
- packages/typerighter
  - Knowledge graph component (`[[knowledge-graph]]`) and Ctrl+G overlay
  - Deck set redesigned as table with full-viewport study mode
  - Three study modes: review, preview, cram
  - Multi-deck flashcards via `deck=["A", "B"]`
  - Deck ordering by numeric prefix
  - Flashcard Q&A rendered as HTML with math support

### Changed

- crates/typedown-server
  - Component resources for the changed file are included in content notifications, avoiding full vault re-scan on each edit
- packages/typerighter
  - Resource HMR patches the cache for the changed file only (O(1)) instead of re-fetching all resources via RPC

## [0.69.1] - 2026-11-24

### Fixed

- packages/typerighter
  - Make deck entry overflow auto

## [0.69.0] - 2026-11-24

### Added

- crates/typedown-lang
  - Component resource pipeline: extract structured data (slot text, prop values) from custom component containers at build time
  - `export_component_resources()` function to collect resources from a page body
- crates/typedown-server
  - `list_component_resources` RPC endpoint filtered by component type
- packages/rpc-client
  - `listComponentResources(componentType)` RPC client method
- packages/typerighter
  - `defineResource()` macro for Vue SFCs to declare extractable fields (slots and props)
  - `@typedown/resources?type=<name>` virtual module serving reactive `ShallowRef<Resource[]>` with HMR
  - Built-in `flashcard` component now declares a resource with `question`, `answer`, and `deck` fields
  - Built-in `deck-set` component consumes flashcard resources

### Changed

- crates/typedown-lang
  - Renamed `export_resource_html/markdown/nav/summary` to `export_page_resource_*` to distinguish from component resources
- packages/typerighter
  - `sm2.ts` moved from `components/custom/flashcard/` to `composables/flashcard/` (pure algorithm, not a component)

## [0.68.2] - 2026-11-23

### Added

- packages/typerighter
  - Breadcrumb and command palette show page `_label` instead of unslugified path
  - Command palette collapses long paths into first / ... / second-to-last / last

### Fixed

- crates/typedown-lang
  - Malformed containers with empty labels no longer produce invalid HTML tags
- crates/typedown-server
  - Format edit range uses byte offsets, fixing extraneous `:::` on files with multi-byte characters
  - All diagnostic offset clamping uses byte length instead of char length
  - `fref("./relative")` go-to-definition resolves relative to the file's directory
- packages/typerighter
  - Visible directory index pages no longer list hidden sub-directories or hidden pages
  - Hidden directory index pages show all their children including individually hidden ones
  - Nested details blocks styled correctly with consistent padding
  - Toggle list paragraph spacing consistent with outer content

## [0.68.1] - 2026-11-23

### Fixed

- crates/typedown-lang
  - Self-referential field override in subtypes (e.g. `PltBook.children: list[PltBook]`) no longer causes query cycle crash
  - YAML-standard `''` escape inside single-quoted strings now emits `UnexpectedToken` diagnostic instead of silently truncation

## [0.68.0] - 2026-11-21

### Added

- crates/typedown-server
  - Backlinks command (`_typerighter.backlinks`) finds all pages referencing a file
- editors/nvim
  - `:TypedownBacklinks` command shows pages linking to the current file in quickfix
- packages/typerighter
  - PDF file card for `![](file.pdf)` with download and open-in-new-tab buttons
  - Prev/next navigation for SSG-hidden pages scoped to their folder
  - Virtual index pages included in prev/next flow
  - Ctrl+A scoped to page content

### Fixed

- crates/typedown-lang
  - Block-level media (embeds, PDF cards) no longer wrapped in invalid `<p>` tags
  - Trailing whitespace lint offset drift on multi-line files
- crates/typedown-server
  - Diagnostic positions correct for files with multi-byte UTF-8 characters
  - `fref("/path")` with leading slash resolves from vault root
- packages/typerighter
  - Prev/next and edit link pinned to bottom of page
  - Toggle list padding and paragraph spacing consistent with outer content

## [0.67.2] - 2026-11-21

### Fixed

- packages/typerighter
  - More compact breadcrumb and show breadcrumb on small screens

## [0.67.1] - 2026-11-20

### Fixed

- crates/typedown-lang
  - Support blocks nested in paragraphs

## [0.67.0] - 2026-11-20

### Added

- crates/typedown-lang, packages/typerighter
  - Support media for pdf as file card

## [0.66.1] - 2026-11-20

### Fixed

- crates/typedown-server
  - Cascade _ssg settings

## [0.66.0] - 2026-11-20

### Added

- crates/typedown-server
  - Date, time, and datetime completion now suggests current date/time ("today" / "now") based on field type

### Fixed

- crates/typedown-server
  - SSG now updates reactively when vault files change
  - Hidden files are no longer included as directory entries in nav
  - Field name completion now triggers before the `:` separator
  - fref completion now inserts paths with `/` prefix, matching the validator requirement
  - SSG strips `.td` extension from resource URLs
  - Snippet insertion now ensures the frontmatter `---` fence is present
  - Unknown field diagnostic range now points to the field name correctly
  - Date fields with ISO string values (e.g. `_label: "2026-11-19"`) now render correctly in sidebar and SSG nav

### Changed

- crates/typedown-lang
  - Date/time/datetime validation migrated from regex to chrono; `regex` dependency removed

## [0.65.0] - 2026-11-19

### Added

- crates/typedown-server
  - **Create linked resource in markdown body** - code action now triggers in prose, inserts `${fref(...)}` with interpolation wrapping
  - **Backward link creation** - "Create new {Schema} linking back here" when other schemas reference the current file's type
  - **Schema picker prompt** - when schema can't be inferred from field type, prompts user to select from available schemas
  - **`:TypedownCreateLinkedResource`** (nvim) / **`Typedown: Create Linked Resource`** (VSCode) - dedicated commands for quick access
  - Filename slug from selected text in markdown body

### Changed

- crates/typedown-lang
  - Scaffolding skips computed fields, uses actual default values, comments out optional fields
  - All fref paths now have `/` prefix

## [0.64.6] - 2026-11-19

### Changed

- crates/typedown-lang
  - More consistent typechecking of schema files
  - Infer the types of `computed` and `default` more precisely, enable autocompletion

## [0.64.5] - 2026-11-18

### Fixed

- crates/typedown-lang
  - `follow_back` now traverses list fields and resolves lazy items when matching targets

## [0.64.4] - 2026-11-18

### Fixed

- crates/typedown-lang
  - Vault query should respect schema subtyping

## [0.64.3] - 2026-11-18

### Performance

- crates/typedown-lang
  - Optimize vault query with schema-targeted search and memoized index

## [0.64.2] - 2026-11-18

### Fixed

- crates/typedown-lang
  - Serialization should include computed and default fields

## [0.64.1] - 2026-11-18

### Fixed

- Type error when building

## [0.64.0] - 2026-11-18

### Added

- crates/typedown-lang, crates/typedown-server
  - **`_meta.lang`** - per-page language override via `_meta: { lang: "vi" }`
  - **`_ssg.show_in_search`** - exclude pages from client-side search via `_ssg: { show_in_search: false }`
  - **`_ssg.crawlable`** - prevent search engine indexing via `_ssg: { crawlable: false }`
  - **Schema-typed builtin fields** - `_ssg` and `_meta` are now proper schema types with defaults and type validation
  - **Lazy `FuncSignature`** - function params and return types use `LazyTyp` for deferred resolution
  - **Deferred computed closures** - computed field closures are evaluated lazily, avoiding cycles during schema construction

### Changed

- crates/typedown-lang
  - Unified builtin field handling in typechecker - builtin fields go through the same validation path as schema fields
  - `SchemaProperty` is now a `TdSchemaTyp` with `type`, `default`, and `computed` field descriptors
  - Computed return type validation moved from evaluate_typ to typecheck phase

## [0.63.2] - 2026-11-17 (retracted)

- packages/typerighter
  - Finetune the callout padding and paragraph spacings

## [0.63.1] - 2026-11-17 (retracted)

- packages/typerighter
  - Fix some spacing between elements

## [0.63.0] - 2026-11-16 (retracted)

### Changed

- packages/typerighter
  - Reduce spacing between bullet points

### Performance

- packages/typerighter, crates/typedown-server
  - Incremental HMR notification instead of client request flooding

## [0.62.0] - 2026-11-16 (retracted)

### Changed

- packages/typerighter
  - **KaTeX math rendering** - replaced Temml with KaTeX for math rendering; bundled fonts render consistently across all platforms
  - **Notion-inspired content spacing** - tightened vertical rhythm for paragraphs, headings, lists, blockquotes, and tables to match Notion's block spacing model
  - **Heading sizes** - h2/h3/h4 font sizes and line heights now match Notion (1.875em/1.5em/1.25em, line-height 1.3)
  - **List bullet cycling** - nested unordered lists cycle through disc, circle, square markers
  - **Callout border radius** - callout and toggle containers now have rounded corners
  - **Toggle list padding fix** - lists inside toggle/details no longer get double left padding

## [0.61.1] - 2026-11-15 (retracted)

### Added

- crates/typedown-lang, crates/typedown-server
  - **Hidden index hides subtree** - when a directory's `index.td` has `_ssg: { show_in_sidebar: false }`, all files and subdirectories under that directory are hidden from the sidebar

- packages/typerighter
  - **Hidden index hides subtree** - disk scan at startup mirrors the same two-pass cascade: hidden `index.td` suppresses its entire directory tree with no flash
  - **Lazy embed preload distance** - intersection observer `rootMargin` bumped from `200px` to `1000px` for earlier preloading of WASM-heavy embeds (Mermaid, D2)

## [0.61.0] - 2026-11-15 (retracted)

### Added

- crates/typedown-lang, crates/typedown-server
  - **`_ssg` builtin field** - pages with `_ssg: { show_in_sidebar: false }` are excluded from the sidebar while remaining routable
  - **`_imports` path validation** - import paths must start with `/`, `./`, or `../`; bare paths (e.g. `"_partials/foo.td"`) emit `InvalidImportPath` diagnostic
  - **LSP completion for `_imports` values** - vault file paths suggested when cursor is inside an `_imports` value string

- packages/typerighter
  - **Sidebar hidden pages** - pages with `_ssg: { show_in_sidebar: false }` are excluded from sidebar scan at startup (no flash)

## [0.60.0] - 2026-11-15 (retracted)

### Added

- packages/typerighter
  - **Page history navigation** - tracks visited pages in localStorage across sessions; `Ctrl+[` / `⌘[` go back and `Ctrl+]` / `⌘]` go forward through the custom history stack, independent of the browser's native back/forward
  - **Recently Accessed Pages in command palette** - opens with `⌘/`, shows recently visited pages in an empty-state group with full arrow-key navigation
  - **Hover prefetch debounce** - links now prefetch on `pointerover` with a 65ms intent delay and `closest('a')` traversal to handle child elements, reducing spurious prefetches
  - **Go back / Go next keyboard shortcuts dialog rows** - shortcuts dialog now lists `Ctrl+[` and `Ctrl+]` entries
  - **Command palette section icons** - each group (Navigate, View, This page, Recently Accessed Pages, Pages) now shows a small icon beside its label

## [0.59.1] - 2026-11-15 (retracted)

### Fixed

- packages/typerighter
  - Left sidebar should expand 10 items at a time instead of expanding all

## [0.59.0] - 2026-11-15 (retracted)

### Added

- packages/typerighter
  - Replace the emgithub github embed with a custom component

## [0.58.1] - 2026-11-14 (retracted)

### Fixed

- packages/typerighter
  - Left sidebar cannot be scrolled using gestures

## [0.58.0] - 2026-11-13 (retracted)

### Added

- packages/typerighter
  - `typerighter update` command: bumps vault dep, updates VS Code extension, runs Neovim plugin update
  - `setup-editor`: auto-appends config to init.lua and triggers headless nvim sync; falls back to printing snippet
  - `setup-editor`: verifies editor binaries are not aliases before using them
  - Background update check on startup with 24h TTL cache; prints notice on next run

## [0.57.6] - 2026-11-13 (retracted)

- crates/typedown
  - fref() suggestion inserting invalid fref path

## [0.57.5] - 2026-11-10 (retracted)

### Fixed

- packages/typerighter
  - Build paths are broken

## [0.57.4] - 2026-11-10 (retracted)

### Fixed

- packages/typerighter
  - Root page is directed to the other wrong directory root page
  - Suppress noisy 3rd party logs in non-verbose mode

## [0.57.3] - 2026-11-10 (retracted)

### Fixed

- packages/typerighter
  - **Sidebar SSR collapse not applying** - `import.meta.env.SSR` compiled to `false` in pre-built components, so collapsed tree nodes were always rendered server-side. Replaced with `typeof window === 'undefined'` for a runtime check that works correctly in pre-built packages
  - **Overview link not found by accessibility tools** - `aria-label` on the directory overview link used lowercase "overview", overriding the visible text and breaking `getByRole('link', { name: /Overview/ })` selectors. Capitalized to match visible text
  - **Canonical URL wrong for `/index` pages** - Pages at `/path/index` emitted `href="/path/index"` instead of `href="/path/"`. Fixed using `isIndexUrl` and `getParentUrl` shared utilities
  - **`--verbose` flag not propagating to timing logs** - `TYPEDOWN_VERBOSE` env var was set after context creation, so timing logs were silent even with `--verbose`. Now set before `createAppContext`
  - **Search and command palette missing accessible labels** - Site search input, command palette input, and command palette results lacked `aria-label` and `aria-selected` attributes. Added labels and selection state to all interactive inputs and results
  - **Mobile drawer not announced as dialog** - Mobile navigation drawer was missing `role="dialog"`, `aria-modal`, and `aria-label`, so screen readers did not announce it as a modal overlay

## [0.57.2] - 2026-11-09 (retracted)

### Fixed

- packages/typerighter
  - **Schema frontmatter missing in production builds** - Pages using typed schemas (e.g. `_type: Person`) rendered without their frontmatter properties table because the build did not fetch schema definitions from the RPC server

## [0.57.1] - 2026-11-09 (retracted)

### Fixed

- packages/typerighter
  - **Static build renders empty pages** - Pages built with `typerighter build` had empty titles, missing frontmatter, and no SEO metadata. Fixes `_meta` overrides and all page content in production builds
  - **Sidebar HMR not showing new files** - Adding a `.td` file in a directory with more than 10 entries did not show the new entry in the sidebar until a manual refresh

## [0.57.0] - 2026-11-08 (retracted)

### Added

- packages/typerighter
  - **`keyboard` icon** - Added `keyboard` to the built-in icon set (TypeScript theme and Rust icon registry)
  - **Scaffolded vault with examples** - `typerighter init` now generates a richer starter vault: `index.td` (quick-start guide with commands table and file structure), `notes/` section with `getting-started.td` (schema usage, body interpolation, fref) and `core-concepts.td` (schema syntax, fref, vault query reference), `_types/Note.td` schema alongside `Article.td`

- editors/vscode
  - **`typedown.yaml` language support** - `typedown.yaml` and `typedown.yml` are now recognized as a distinct language (`typedown-yaml`) with their own file icon (gear motif), activating the LSP and tree-sitter highlighting for the config file
  - **`typedown-yaml` icon** - New SVG icon for config files: same border and T-letter as the `.td` icon, gear on the right to signal configuration

- editors/nvim
  - **`typedown.yaml` filetype detection** - `typedown.yaml` and `typedown.yml` are detected as `typedown_yaml` filetype via `vim.filetype.add`
  - **`typedown_yaml` tree-sitter registration** - Parser registered via `vim.treesitter.language.register` for syntax highlighting in config files

- editors/zed
  - **`typedown.yaml` language** - `typedown_yaml` language activated for `typedown.yaml` and `typedown.yml` via `path_suffixes` in `config.toml`; LSP extended to cover config files

### Fixed

- crates/typedown-server
  - **LSP reconnection after vault switch** - `typedown-lsp` now loops over TCP connections: after a client disconnects, the server calls `accept_tcp` on the existing listener and serves the next client, carrying `Multiproject` state across reconnects. Fixes crash when switching vaults in the same editor instance
  - **`typedown-rpc` tuple destructure** - Updated `connect_tcp` call to unpack the new 4-element return tuple (`Connection`, `IoHandle`, `TcpListener`, `ShutdownSocket`)

- packages/typerighter
  - **`/index` returning not found** - `loadPageModule` referenced `siteData` before it was assigned (temporal dead zone). Fixed by introducing a `getSiteData` indirection that starts from `initialSiteData` and switches to `siteData.value` after `createTypedownApp` resolves
  - **`TdNotFound` component not rendered** - `createRouter` was never given a `fallbackComponent`, so the not-found page rendered raw data instead of the themed component. Passed `theme.NotFound` as `fallbackComponent`
  - **Duplicate not-found heading** - `notFoundPageData` had `title: 'Not Found'` which the layout rendered as `<h1>` while `TdNotFound` also rendered its own heading. Cleared `title` and `titleHtml` to empty strings

## [0.56.3] - 2026-11-08 (retracted)

### Fixed

- packages/typerighter
  - Contain the overscroll behavior of command pallete
  - Fix all flash of uninited state causing layout shifts
  - Simplify rendering of Modified of in pages
  - Expanded directory entry in left sidebar causes the collapse button to be pushed outside the sidebar

## [0.56.2] - 2026-11-07 (retracted)

### Fixed

- packages/typerighter
  - **TOC heading highlight off-by-one** - Clicking a TOC link now highlights the correct heading. Replaced `offsetParent` chain walk with `getBoundingClientRect` which handles sticky headers correctly
  - **Page scroll fighting with TOC** - Scrolling to the bottom of a page no longer bounces back. The TOC scroll uses manual `scrollTop` instead of `scrollIntoView` to avoid bubbling scroll events to the page

- editors/nvim
  - **Lazy.nvim submodule sync error** - Added `submodules = false` to the lazy.nvim plugin spec to skip the benchmark submodule on clone

## [0.56.1] - 2026-11-07 (retracted)

### Fixed

- packages/typerighter
  - **No more flash of unstyled state on first load** - The inline head script that reads dark mode and sidebar width from localStorage was silently empty due to tree-shaking. Replaced the side-effect registry with explicit exports so the script is always emitted

## [0.56.0] - 2026-11-07 (retracted)

### Added

- packages/typerighter
  - **Smooth theme toggle transition** - Switching between light and dark mode now animates background, text, and border colors over 240ms. Respects `prefers-reduced-motion`
  - **Context-aware sidebar windowing** - Directories with many pages show a 10-entry window centered on the current page, with "N more..." buttons above and below
  - **Benchmark badges** - Root README, npm README, and crate READMEs now show live binary size, JS gzip, and build speed badges from CI

- editors/nvim
  - **Pipe-safe table rendering** - The table renderer now uses tree-sitter queries to find pipe separators, so `|` inside code spans in table cells is no longer treated as a column boundary

- homepage
  - **Vault query documentation** - New page covering `vault.from_nodes`, `vault.from_node`, `filter`, `follow`, `follow_back` with a narrative showing how computed back-references replace manual maintenance
  - **Rendered demos** - Markdown body page now shows live output for code blocks, line highlighting, titles, line numbers, mermaid diagrams, D2 diagrams, lists, and a YouTube embed
  - **Use-case openings** - All pages in Getting Started, Typedown Syntax, and Custom Theming now open with what you can do, not what something is
  - **Reference sections** - Schemas and Frontmatter pages end with comprehensive quick-lookup tables
  - **Default and computed field docs** - Schemas page now covers `default` and `computed` field definitions with full examples

### Fixed

- packages/typerighter
  - **TOC rail indicators no longer overlay the header** - Rail z-index lowered below the header, indicators clipped within sticky bounds
  - **Floating TOC pre-scrolled to active heading** - TOC scroll uses `behavior: 'instant'` so the active heading is already in view when the panel fades in on hover
  - **IconRow dark mode** - Replaced non-existent CSS variables with actual theme tokens (`--color-td-ink`, `--color-td-line`)
  - **Theme toggle race condition** - Rapid toggles no longer accumulate stale timers; previous transition cleanup is cancelled on re-entry

- crates/typedown-lang
  - **Closure syntax in vault query fixtures** - Changed `|p| p.age > 18` to `(p) -> p.age > 18` in all filter test fixtures

### Changed

- .github
  - **Benchmark uses real-world vault** - CI now benchmarks against a 1.3k page vault submodule instead of the homepage, with per-page build speed (ms/page) and DX/UX split in PR comments

## [0.55.2] - 2026-11-06 (retracted)

### Fixed

- packages/typerighter
  - Duplicate origin in canonical url

## [0.55.1] - 2026-11-06 (retracted)

### Fixed

- crates/typedown-lang
  - **Strip leading H1 from rendered HTML** - The HTML exporter now strips the first H1 heading from the document body. The page layout already renders the title from `_label` or the filename, so an H1 in the source would appear duplicated. The plain text of the stripped heading is captured as page title metadata and exposed via `exported.title`. The H1 is not included in the headings list (it is the page title, not a TOC entry).
  - **Quoted string props in `[[]]` container shorthands** - The `[[label {key="value"}]]` shorthand now accepts quoted string values, matching the behaviour of full `:::label{...}` container blocks. Both forms call the same prop block parser; the fix removes the whitespace-handling mismatch in the shorthand path.
  - **Whitespace tolerance in `[[]]` shorthands** - `[[ label ]]` and `[[ label {props} ]]` with spaces inside the brackets now parse correctly. Previously the parser used `SKIP_NONE` after `[[`, causing a spurious "expected an identifier" diagnostic whenever the label was preceded by whitespace.

- packages/typerighter
  - **Fix horizontal overflow on small viewports** - Pages could overflow horizontally on narrow screens.
  - **Fix SEO naming consistency** - `generateSitemap`/`generateRobotsTxt`/`generateRssFeed` renamed to `buildSitemap`/`buildRobotsTxt`/`buildRssFeed` to match the `build*` convention used throughout. `canonicalUrl` now always includes the origin prefix. `isDirectoryIndex` removed from public-facing SEO APIs (computed internally).

## [0.55.0] - 2026-11-06 (retracted)

### Added

- packages/typerighter
  - Diagram viewer redesign: inline block with hover toolbar (language label, Preview/Code toggle, copy, expand), floating zoom control, pan/zoom hint
  - Fullscreen diagram preview: modal with header (title, language chip, code toggle, zoom controls, copy, SVG download, close), dotted grid canvas, keyboard shortcuts (Esc, +/-, 0)
  - Pan/zoom on diagram surfaces: click-to-expand, drag-to-pan, ctrl/cmd+wheel zoom, double-click zoom (modal), pointer capture with 4px click threshold
  - Code view for diagrams: monospace source with line numbers, toggled via segmented control in toolbar
  - SVG download: serializes rendered SVG with xmlns for standalone rendering

### Changed

- packages/typerighter
  - Diagram rendering rewritten from imperative DOM manipulation (diagram.ts) to Vue component (TdDiagram.vue) with reactive state, scoped styles, Lucide icons, and proper lifecycle cleanup
  - Lazy-embed bridge (mountDiagram.ts) uses `h()` + `render()` to mount TdDiagram from the IntersectionObserver pipeline
  - SVG dimensions parsed from markup string (viewBox preferred) instead of DOM queries
  - Placeholder styles (spinner, error border) moved to content.css; diagram styles are scoped in the component

## [0.54.0] - 2026-11-05 (retracted)

### Added

- crates/typedown-lang
  - Support graph query via `vault.from_node()` and `vault.from_nodes()` API

### Internal

- crates/typedown-lang
  - IMPORTANT: Variable types are now given proper identity so variable substitution can work unambiguously
  - Enhanced type inference pipeline for function and closure
  - Better infrastructure to support generic functions and types

## [0.53.2] - 2026-11-03 (retracted)

### Fixed

- crates/typedown-lang, packages/typerighter
  - Frontmatter properties panel not showing on pages with `_type: schema/product` structure
  - Date, datetime, and time fields rendered as `[object Object]` in properties panel
  - File reference fields in lists rendered as empty instead of links
  - `serialize_value` now requires project; nested frefs emit `{"$kind": "ref", "$ref": {"url": "...", "name": "..."}}` instead of inline objects
  - `$kind` reserved for infrastructure markers (`ref`, `type`); `_type` for semantic data types
  - `serialize_typ` emits `{"$kind": "type", "type": "..."}` with JSON Schema-compatible fields
  - `deserialize_value` accepts project and resolves `$kind: "ref"` URLs back to evaluated objects

## [0.53.1] - 2026-11-02 (retracted)

- packages/typerighter
  - Broken RPC contract on the client side

## [0.53.0] - 2026-11-02 (retracted)

### Added

- crates/typedown-lang, packages/typerighter
  - Support grid component

## [0.52.2] - 2026-11-01 (retracted)

### Added

- crates/typedown-server
  - Integration tests for concurrent multiproject loading and querying

### Fixed

- crates/typedown-lang (parser)
  - Tight nested lists (e.g. `- Parent\n    - Child`) now correctly nest as children instead of being treated as siblings. Sibling detection moved from item parser to list parser where indent level is correct.
  - 3+ level deep nesting preserved through formatting round-trips

- crates/typedown-lang (formatter)
  - Child blocks in list items always get a blank line separator (consistent across bullet, ordered, and task lists)

- crates/typedown-server
  - LSP no longer crashes when opening files from multiple projects. Transport layer gracefully handles connection resets instead of panicking.

- packages/typerighter
  - Navbar active item shows background highlight with smooth transition
  - Sidebar fref list icons align to first baseline instead of center

## [0.52.1] - 2026-11-01 (retracted)

### Fixed

- crates/typedown-lang
  - `fref()` with absolute paths (e.g. `fref("/design/concepts/affordance.td")`) resolved to null in frontmatter. `Path::join` with a leading `/` replaces the base path entirely, bypassing the vault root. Now uses `resolve_fref_path` consistently.

## [0.52.0] - 2026-11-01 (retracted)

### Added

- crates/typedown-lang
  - Centralized media embed system: `![](url)` detects URL type and renders as image, service embed, GitHub code snippet, or generic iframe
  - Supported services: YouTube, Spotify, Apple Music, Vimeo, CodePen, CodeSandbox, Figma, Excalidraw
  - Generic iframe fallback with sandbox for unknown external URLs
  - Loading spinner for embed placeholders (Mermaid, D2, GitHub, iframes)

- crates/typedown-lang
  - Loose list items: blank line + indented content nests inside parent item instead of breaking as sibling

### Fixed

- crates/typedown-lang
  - Parser infinite loop when container closing `:::` is at wrong indentation
  - Block-level `![](url)` not exported (missing `MdMedia` in `emit_block`)

- packages/typerighter
  - Lazy embed composables: replace provide/inject with direct parameter passing (inject can't see provide in same component)
  - Link color changed to warmer muted blue (#3D6B99)
  - Embed wrapper reserves space to prevent layout shift

## [0.51.1] - 2026-10-31 (retracted)

### Fixed

- crates/typwdown-lang
  - Infinite loop when parsing indentation-mismatched closing ::: of container blocks

## [0.51.0] - 2026-10-31 (retracted)

### Added

- crates/typedown-lang
  - `MdPrefix` CST node wrapping prefix tokens (blockquote `>`, list indent) for content filtering
  - `MdBlankLine` CST node for blank line separators between block elements

### Fixed

- crates/typedown-lang
  - Blockquote prefix now includes optional trailing space per CommonMark, fixing blockquote continuation in nested contexts
  - List item prefix width matches CommonMark marker width (`- ` = 2, `1. ` = 3, `10. ` = 4), fixing container/blockquote nesting inside lists
  - Container blocks track extra indentation, allowing `:::` indented beyond the parent prefix
  - Container slot properly consumes newline + prefix before next block element (was panicking)
  - LAX prefix matching no longer falsely continues blockquotes past blank lines
  - Formatter uses actual marker width for nested content indentation instead of fixed 2-space depth

## [0.50.0] - 2026-10-30 (retracted)

### Added

- packages/tree-sitter
  - Per-line code fence content tokens (`code_fence_content_line`) replacing monolithic `code_fence_content`, enabling syntax highlighting inside blockquotes and list items via `injection.combined`
- editors/nvim
  - Blockquote renderer: grey left gutter bar on every line, conceals `>` markers
  - Code block line range highlighting: `{2,5}` or `{1,3,5-8}` highlights specified content lines
  - Math block rendering: background and left gutter bar matching code blocks
  - Code fence delimiter concealment: `` ``` ``, `~~~`, `$$`, language text, and range indicators are concealed (anti-conceal on cursor line)
  - Language badge: right-aligned icon + name on code block opening line
  - Link rendering: underline-only for `fref()`, `[text](url)`, `![alt](url)` (replaced overlay text)
- editors/nvim, editors/vscode
  - Dev binary resolution picks the newer of `target/debug` and `target/release` by mtime

### Fixed

- packages/tree-sitter
  - Code fence blocks inside blockquotes, list items, and nested containers now parse and highlight correctly
  - Closing fence delimiter (`> ``` `) inside blockquotes was not detected by the monolithic content scanner
- editors/nvim
  - Closing code fence delimiter line was missing gutter and background highlight
  - Opening `$$` math delimiter was not concealed (node range spans to next line)
  - Smart action `<CR>` on markdown links now uses LSP definition instead of raw file open

## [0.49.0] - 2026-10-30 (retracted)

### Added

- packages/typerighter
  - GitHub embed: `![](https://github.com/owner/repo/blob/ref/path#L1-L10)` and gist URLs in media blocks render as embedded code snippets via emgithub
  - Code block line numbers: row-based layout via Shiki transformer with sticky number column
  - Lazy loading for D2, Mermaid, and GitHub embeds via `IntersectionObserver` (only loads when scrolled into view)
  - CDN module preloading (`<link rel="modulepreload">`) for D2 and Mermaid when placeholders exist on the page

### Fixed

- crates/typedown-lang
  - Block-level images (`![alt](url "title")` on its own line) were not exported - added `MdMedia` to `emit_block`
- packages/typerighter
  - D2 CDN version pinned to 0.1.32 to avoid breaking API change in 0.1.33
  - Dark mode code blocks now use warm neutral background instead of cold blue
  - Code block header styling updated to match design reference (language badge, compact header, border)

## [0.48.2] - 2026-10-29 (retracted)

### Fixed

- crates/typedown-lang
  - Bugs in parsing codeblock props with quotes

## [0.48.1] - 2026-10-29 (retracted)

### Fixed

- packages/typerighter
  - Codeblock light mode color

## [0.48.0] - 2026-10-28 (retracted)

### Added

- crates/typedown-lang, packages/typerighter
  - Image captions: `![alt](url "caption")` renders as `<figure>` with `<figcaption>`
  - Link titles: `[text](url "title")` adds a `title` attribute to the `<a>` tag
  - Diagram captions: `{title="..."}` on mermaid/d2 blocks renders a `<figcaption>` below the diagram
  - Code block props validation: `{title="..." line-numbers}` validated in the lexer, unknown props diagnosed
  - Code block `title()` and `has_line_numbers()` AST convenience methods
  - LSP autocompletion for code block props (`title`, `line-numbers`) inside `{...}`
  - LSP go-to-definition, references, and rename for markdown link/image URLs (`[text](path)`, `![alt](path)`)
  - `ReferenceKind::MdLink` in the resolution index for consistent tracking of markdown link references
  - `resolve_md_link_path` centralized URL-to-vault-path resolution with `base_path` stripping

- editors/nvim
  - Code block language badges with 100+ Nerd Font devicons
  - Frontmatter rendering: `---` delimiters replaced with thin horizontal rules, content dimmed
  - Bullet overlay strips leading whitespace from marker node to preserve indentation

- packages/typerighter
  - Code blocks revamped: `<figure>` + `<figcaption>` HTML with header bar, language label, and copy button with icon
  - Image `<figure>` + `<figcaption>` CSS styling

### Changed

- crates/typedown-lang
  - Code block `{...}` lexer accepts named props (`title`, `line-numbers`) alongside line ranges
  - Image/link title parsed as separate `MdText` node in the AST (not inline in URL text)

- editors/nvim
  - Code block language badge uses `right_align` position

- packages/typerighter
  - Frontmatter "more" button: hover shows accent color instead of background highlight

### Fixed

- crates/typedown-lang
  - `{title="..."}` on code blocks no longer produces `invalid-code-range-indicator` diagnostic
  - Tree-sitter scanner returns false on `\` so `\*` is not treated as emphasis
  - TextMate grammar: `md-escape` pattern moved before emphasis to prevent `\*` from italicizing

## [0.47.0] - 2026-10-28 (retracted)

### Added

- crates/typedown-lang, packages/typerighter
  - D2 diagram support: fenced code blocks with `d2` language render diagrams client-side via WASM (lazy-loaded from CDN, same pattern as Mermaid)
- editors/nvim
  - Code block language badges with 100+ language icons (Nerd Font)
- homepage
  - Documentation for Mermaid and D2 diagram syntax

## [0.46.4] - 2026-10-27 (retracted)

### Added

- editors/nvim
  - fref link rendering: `fref("path")` and `${fref("path")}` display as icon + name
  - Frontmatter rendering: `---` delimiters replaced with thin horizontal rules, content dimmed
  - Code block min-width padding and language badge with icon + name
  - Container left border repeats on wrapped visual lines

### Changed

- editors/nvim
  - Heading icons: `§` for H1, `󰫎` for H2, nerd font numbered icons for H3-H6
  - Heading icon highlight includes background color for contiguous appearance
  - All renderers use `virt_text_pos = "overlay"` instead of `conceal` (except tables)
  - Tables use `conceal` + `inline` for reliable character replacement on wrapped lines

## [0.46.3] - 2026-10-27 (retracted)

### Added

- editors/nvim
  - Smart action keybind: `<CR>` contextually follows links, toggles checkboxes, or folds toggle items
  - Multi-state checkboxes: cycle through `[ ]`, `[x]`, `[~]`, `[>]`, `[!]` with distinct icons and colors
  - fref link rendering: `fref("path")` and `${fref("path")}` display as icon + name
  - Sign column indicators for headings (H1-H6)
  - Code block min-width padding and language badge with icon + name
  - Table cell alignment (left/center/right) with proper junction characters
  - Tree-sitter folding support (`za`/`zo`/`zc` on containers, code blocks, etc.)

### Changed

- editors/nvim
  - All renderers use `virt_text_pos = "overlay"` instead of `conceal` (no longer requires `conceallevel`)
  - Range-based anti-conceal with per-element visibility control
  - Mode-aware rendering: insert mode clears all decorations, re-renders on mode change
  - Debounced text change re-renders (50ms) with changedtick dedup
  - Skip rendering for files over 5000 lines

### Fixed

- editors/nvim
  - Closing `:::` container delimiter not being hidden
  - First character of heading text trimmed by marker conceal
  - Missing space between bullet/checkbox icons and text
  - Tree-sitter query error for `block_scalar` in typedown_yaml highlights

## [0.46.2] - 2026-10-27 (retracted)

### Fixed

- editors/nvim
  - Broken tree-sitter parser plugin loading order

## [0.46.1] - 2026-10-27 (retracted)

### Fixed

- editors/nvim
  - Fix markdown rendering plugin
- packages/treesitter
  - Support list parsing
- editors/vscode
  - Update textmate grammar

## [0.46.0] - 2026-10-27 (retracted)

### Added

- editors/nvim
  - Markdown rendering: headings, bullets, checkboxes, code blocks, tables, containers, highlights, and toggle lists
  - Code action support

### Fixed

- editors/zed
  - Improved syntax highlighting for Typedown Markdown
- crates/typedown-lang
  - HTML export link handling improved; export no longer requires a feature flag
  - Container blocks inside blockquotes now format correctly

## [0.45.4] - 2026-10-27 (retracted)

### Fixed

- crates/typedown-lang
  - Formatter incorrectly indent the closing ```

## [0.45.3] - 2026-10-26 (retracted)

### Fixed

- crates/typedown-lang
  - Formatter removing `---` when formatting
  - Formatter dedent internal indentation in code blocks
  - Disallow bare paths in frefs

## [0.45.2] - 2026-10-25 (retracted)

### Performance

- crates/typedown-server
  - Use burnt sushi crate to speed up file matching
  - Exclude unnecessary folders when running integration tests

## [0.45.1] - 2026-10-24 (retracted)

### Fixed

- crates/typedown-lang
  - Support decimal (`2.5`) and negative (`-1`) number values in container block props
  - Emit diagnostic for unclosed dict `{` and list `[` literals

- crates/typedown-server
  - Fix rename service silently failing when any single file in a batch rename had issues

## [0.45.0] - 2026-10-19 (retracted)

### Fixed

- packages/typerighter
  - `typedown({ root })` now correctly serves pages in dev mode when the vault lives in a subdirectory of the host Vite project, previously the pages glob and `loadPageModule` path lookup were relative to Vite's project root rather than the typedown context root, causing all pages to show "Not Found"
  - Builtin component source paths in `.typedown/components.json` are now written as `typerighter/src/...` instead of `./src/...`, preventing them from being misread as paths relative to the consumer project

### Added

- packages/typerighter
  - E2e test fixture `vault-mounted` and `mounted.spec.ts` covering the `root` option: page content loads, titles resolve, unknown paths render the Vue app

## [0.44.2] - 2026-10-16 (retracted)

### Added

- packages/typerighter
  - Typecheck prop value
  - Support various JS expressions in prop value
  - Add autocompletion/go to definition for container

## [0.44.1] - 2026-10-15 (retracted)

### Changed

- packages/typerighter
  - Make index entry of folder more visible
  - Increase hit area of folder toggle in sidebar

## [0.44.0] - 2026-10-14 (retracted)

### Added

- packages/typerighter
  - Component contract uses JSON Schema notation for prop types (`{ "type": "string" }`, `{ "type": ["string", "null"] }` for optional)
  - `json-schema.ts` shared types: `JsonSchema`, `PrimitiveSchema`, `OptionalSchema`, `ArraySchema`, `DictSchema`, `ProductSchema`
  - Component contract sub-plugin: generates `.typedown/components.json` on dev server startup and watches for `.vue` file changes
  - `buildComponentContract` extracts prop schemas from Vue components via `vue-component-meta`
  - `serverStderr` exposed on test fixture for diagnostic assertions in e2e tests
  - E2e tests for component check diagnostics: unknown component, missing required prop, unknown prop

- crates/typedown-lang
  - `integrations/json_schema` module: `parse_json_schema` translates JSON Schema into typedown type objects (`TdTypEnum`)
  - `is_optional` and `unwrap_optional` helpers for Sum([T, null]) types
  - Support for array, dict, and product type schemas in the component contract

### Changed

- packages/typerighter
  - Component contract format: replaced `{ "type": "string", "required": false }` with JSON Schema `{ "type": ["string", "null"] }`
  - Moved `resolveUserComponents` and `buildComponentContract` from `codegen/components.ts` to `lib/components.ts`

- crates/typedown-lang
  - `get_component_contract` parses JSON Schema via `parse_json_schema` instead of reading flat type strings
  - `CustomComponentProp.type_name` renamed to `typ_name`
  - Removed empty `integrations/types.rs`

## [0.43.1] - 2026-10-14 (retracted)

### Fixed

- crates/typedown-lang
  - Generate type-safe props for number/boolean for custom container (TODO: datetime)

### Added

- crates/typedown-lang, packages/typerighter
  - Support not found component config

## [0.43.0] - 2026-10-13 (retracted)

### Added

- packages/typerighter
  - Custom layout: replace the default theme with your own Vue layout component via `theme.layout` in `typedown.yaml`
  - Layout slots: inject components into named slots of the default theme via `theme.layout.slots`
  - Export `useTheme` from `typerighter/client` for custom layout dark mode control
  - `NotFound` optional field on the `TypedownTheme` interface
  - Auto-generate `.typedown/components.json` from `theme.components` during build

- crates/typedown-lang, crates/typedown-server
  - Custom component validation: `check_custom_components` query validates component usage in `.td` files against `.typedown/components.json`
  - Component contract: `get_component_contract` query parses `.typedown/components.json` with prop type and required metadata
  - Layout config merged into single `layout: Option<TdCustomLayout>` field in the RPC contract

- packages/rpc-client
  - `TdCustomLayout` type with `component` and `slots` fields
  - `onComponentContractChanged` notification handler

### Changed

- crates/typedown-lang
  - `CustomComponentTyp.props` changed from `Vec<CustomComponentProp>` to `Option<Vec<CustomComponentProp>>`; `None` skips prop validation
  - Skip component validation entirely when `.typedown/components.json` is absent

- packages/typerighter
  - `generateThemeModule` accepts a single `layout` object instead of separate `themeLayout` and `themeLayoutSlots` params

### Fixed

- crates/typedown-server
  - `BTreeMap` to `HashMap` conversion for layout slots uses `.into_iter().collect()` instead of `.into()`

- homepage
  - `_icon: icon.paintbrush` replaced with valid `icon.brush` in theming reference

### Performance

- packages/typerighter
  - Reduced built bundle size
  - Lazily load Temml (math rendering)
  - Fonts emitted as external woff2 files instead of inlined

## [0.42.1] - 2026-10-12 (retracted)

### Fixed

- crates/typedown-incremental
  - Race condition on deserializing derived identities

## [0.42.0] - 2026-10-11 (retracted)

### Performance

- crates/typedown-incremental, crates/typedown-lang, packages/typerighter
  - Reduce cache size by removing the HIR layer
  - Improve cache performance
  - Improve prerendering speed

## [0.41.0] - 2026-10-10 (retracted)

### Fixed

- crates/typedown-incremental
  - Cache corruption after lazy-load optimization: re-executed queries now reuse the same derived struct entry IDs held by cached downstream queries, preventing spurious type errors across sessions
  - Identity maps seeded by the serial layer on both green and stale dep paths, keeping the query engine transparent to serialization

- crates/typedown-lang
  - Relative file references in `fref()` resolved correctly from the current file's directory
  - `fref` fields get syntax highlighting and completions in both YAML and inline expression positions

- crates/typedown-server
  - Completion: backtick-backtick-backtick triggers a fenced code block snippet instead of being left unhandled

- packages/typerighter
  - TOC and schema label HMR updates now propagate correctly to the client

## [0.40.7] - 2026-10-09 (retracted)

### Fixed

- crates/typedown-server
  - LSP: Double escapes in snippet

## [0.40.6] - 2026-10-04 (retracted)

### Fixed

- crates/typedown-lang
  - Remove circular dependencies

## [0.40.5] - 2026-10-04 (retracted)

### Fixed

- crates/typedown-lang
  - Duplicate property names in schema definitions emit a `DuplicateKey` diagnostic; the second definition is ignored
  - `file_ref.rs` functions documented with doc comments

- crates/typedown-server
  - LSP: filepath completions only trigger when cursor is inside a `fref()` argument, not for all schema-typed fields
  - LSP: enum and date completions inside an existing string literal no longer insert extra surrounding quotes
  - Schema HMR now clears only the transitive set of affected content files instead of the full cache

## [0.40.4] - 2026-09-29 (retracted)

### Fixed

- crates/typedown-lang
  - Formatter no longer deletes media in list items (`MdMedia` added to `MdBlockElement`)
  - Formatter body range clamped to rope length, preventing silent panic on large files
  - Headings with inline markup (links, bold, code) render rich HTML instead of plain text
  - External link icon in headings styled with `td-external-link-icon` class

- crates/typedown-server
  - Unexpected panics in request handlers are logged and return error responses instead of being silently swallowed by the thread pool
  - Notifications without a document URI (initialized, $/setTrace) no longer produce error logs

### Performance

- packages/typerighter
  - HMR search index uses incremental single-file reindex instead of full disk scan (100ms -> 3ms)
  - HMR site data fetch debounced so rapid edits trigger only one RPC round-trip
  - Sidebar data preserved during HMR fetch instead of clearing and flashing empty

## [0.40.3] - 2026-09-27 (retracted)

### Fixed

- crates/typedown-lang
  - Robust to unknown file in parse_file
  - Allow blocks to be nested in paragraphs

- packages/typerighter
  - Fix coloring of bullet point in widget list

## [0.40.2] - 2026-09-25 (retracted)

### Added

- Hover on `_type`/`_extends` values shows schema name and field list with types
- Hover on markdown links/images shows target label, schema, and path
- Hover on field values shows declared type instead of literal value
- Go-to-definition for markdown links and images, resolves relative paths from current file
- Config validation diagnostics published to editor for invalid typedown.yaml
- Completion: required/optional markers on field suggestions, required sorted first
- Completion: `_meta` snippet with tab stops, hidden when already present
- Completion: `fref` inserts `fref("$1")` with cursor inside quotes
- `_meta` builtin type validation (`title: string?`, `description: string?`, `image: string?`)
- `_meta` nullable, consistent with `_label`/`_icon`
- `_meta` data flows end-to-end from Rust extraction through RPC to HTML output
- Centralized URL resolution via `resolve_vault_url` and `prepend_base_path` in export/utils.rs
- HTML and markdown emitters resolve relative URLs in links and images
- `_meta.image` resolved on Rust side via `resolve_vault_url`
- `is_external_url` moved to shared `db::utils`
- Dangling link check in go-to-definition returns None for nonexistent targets

## [0.40.1] - 2026-09-24 (retracted)

### Fixed

- Include dist in rpc-client

## [0.40.0] - 2026-09-24 (retracted)

### Added

- **site.origin config** - New `site.origin` field in typedown.yaml (e.g. `origin: "example.com"`, defaults to https). When set, enables absolute URLs in sitemap, canonical links, Open Graph tags, and JSON-LD.
- **site.lang config** - New `site.lang` field for the HTML lang attribute, defaults to "en".
- **Sitemap improvements** - `<lastmod>` dates from file modification time. Absolute URLs when origin is configured.
- **robots.txt** - Auto-generated when origin is set, with sitemap reference. User's `public/robots.txt` takes priority.
- **RSS feed** - `feed.xml` generated when origin is set, containing the 50 most recently modified pages with title, excerpt, and date.
- **SEO meta tags** - `meta generator`, `meta robots`, `meta author`, `og:site_name`, `og:url`, RSS feed auto-discovery link.
- **JSON-LD structured data** - Article schema with headline, description, author, dateModified, and URL. BreadcrumbList schema for nested pages.
- **_meta builtin** - Per-page SEO overrides via `_meta: { title, description, image }`. Type-validated with autocompletion support.
- **SEO module** - New `seo/` directory with focused modules: `page.ts` (data extraction), `jsonld.ts` (structured data), `sitemap.ts` (sitemap/robots), `feed.ts` (RSS).
- **init prompts for origin** - `typerighter init` now asks for site origin with a note about sitemap/robots usage.

### Fixed

- **pnpm 12 on NixOS** - Updated `packageManager` from pnpm 11.9.0 to 12.3.4. The old version caused "dynamically linked executable" errors on NixOS.

### Dependencies

- bump html-escape 0.2.14 to 0.2.15
- bump vscode-languageclient 10.1.0 to 10.1.1
- bump unescaper 0.1.10 to 0.2.0
- bump @vitejs/plugin-vue 6.0.8 to 6.0.9
- bump @lucide/vue 1.44.0 to 1.47.0
- bump eslint 10.9.1 to 10.11.0
- bump vitest 5.0.0 to 5.0.1
- bump rust-overlay, nixpkgs

## [0.39.0] - 2026-09-23 (retracted)

### Fixed

* crates/typedown-lang
  - Syntax error messages now show descriptive labels ("an identifier", "a field name", "a value") instead of generic "a token" for 17 syntax kinds
  - Complete BTreeMap to HashMap migration for Project.files across all crates, eliminating expensive PathBuf component-by-component comparison

* crates/typedown-server
  - Frontmatter code action no longer generates duplicate `---` delimiters when markers already exist
  - Frontmatter code action includes `_label` and `_icon` with sensible defaults in schema template

### Perf

* crates/typedown-incremental
  - Cache write reduced from 29.5s to 30ms by wrapping dep graph, interned blobs, and query cache writes with BufWriter
  - Cache load: `promote_cached` uses `fingerprint_map` index for O(1) name lookups instead of scanning all dep graph nodes per ingredient
  - PathBuf `StableCompare` overridden to use raw byte comparison instead of component-by-component iteration

* packages/typerighter
  - SSG prerender parallelized with native worker_threads pool (45s to 8.6s for 1284 pages)
  - `WorkerPool` generic utility at `src/node/lib/worker-pool/` for distributing tasks across worker threads
  - Vue SSR uses `shallowRef` for siteData to avoid deep-proxying the content tree
  - CLI no longer hangs after build completes

## [0.38.1] - 2026-09-20 (retracted)

### Fixed

* packages/typerighter
  - Improve search result for more context and remove unnecessary groupings
  - Auto focus search box when sidebar opens

## [0.38.0] - 2026-09-20 (retracted)

### Fixed

* crates/typedown-incremental
  - Identity maps now seeded from previous session's cache, preventing duplicate entry IDs for derived structs (TdSchemaType, etc.) after cache roundtrip
  - No-hash query memos promoted during cache load so their derived identities survive across sessions
  - SKIPPED fingerprint deps re-executed during cross-session green check instead of blindly trusted
  - Dep graph serialization format extended with derived_identities per query memo

* packages/typerighter
  - Vault path resolution in Vite transform now uses path segment boundaries, fixing false matches when parent directory names contain the vault root name
  - `--port` flag now correctly passed to Vite dev server (was ignored due to string-to-number conversion and hardcoded default)
  - `--fresh` flag added to CLI, RPC, and LSP binaries to skip cache loading

* crates/typedown-server
  - `--root`, `--addr`, `--port`, `--fresh`, `--help` CLI flags added to typedown-rpc and typedown-lsp via pico-args
  - `TYPEDOWN_NO_CACHE` env var skips cache loading in both RPC and LSP servers

### Added

* packages/typerighter
  - Playwright e2e test suite: 13 tests across HMR, navigation, and server startup, run against both root and base-path fixtures
  - `data-testid` attributes on sidebar and content elements for robust test selectors
  - `path.stripPrefix` shared utility for safe vault-relative path extraction

* crates/typedown-server
  - 39 integration tests restructured into `cache/` (16 tests) and `multi_session/` (11 tests) modules
  - Multi-session flow tests: RPC-to-LSP, LSP-to-RPC, 3-session chains, concurrent dumps
  - `server_simulation` module with `run_rpc_queries`, `run_lsp_queries`, `collect_type_errors` helpers
  - Zero-type-error regression test for cache corruption bug
  - Cache roundtrip tests assert export headers are non-null and parse results have content

### Internal

- E2E workflow with Playwright on GitHub Actions

## [0.37.1] - 2026-09-19 (retracted)

### Fixed

* packages/typerighter
  - Dev server now serves `fref()` assets correctly when `base_path` is set
  - Removed unused debounced sidebar fetch

## [0.37.0] - 2026-09-19 (retracted)

### Refactored

* crates/typedown-server
  - Unified FS notifications: 4 content events collapsed into `content_updated` / `content_deleted` with post-batch stat verification
  - Schema notifications collapsed into `schema_updated` / `schema_deleted`
  - New directories scanned for files to fix inotify race condition
  - Removed event deduplication in favor of processing all events in order

* packages/typerighter
  - Single handler per notification type, every handler invalidates the individual file
  - Removed `renamed_to` field from content notifications

### Fixed

* packages/typerighter
  - Sidebar folder labels aligned with file icons
  - Reduced tree nesting indent (22px to 16px)
  - Hidden horizontal scrollbar on sidebar and drawer (`overflow-x: clip`)
  - Drawer header sticky on scroll
  - Sidebar search bar sticky above scrollable tree
  - Bottom breathing space on sidebar nav tree

## [0.36.0] - 2026-09-18 (retracted)

### Fixed

* crates/typedown-server
  - Send all FS events in order instead of deduplicating (fixes HMR when OS emits both Create and Modify)

* packages/typerighter
  - All content notifications (created, changed, deleted, renamed) now invalidate the individual file for HMR

## [0.35.0] - 2026-09-18 (retracted)

### Fixed

* crates/typedown-lang
  - Escape curly braces in HTML output to prevent Vue template interference

* packages/typerighter
  - File cache now invalidated on `content_created` events, fixing stale HMR after atomic writes
  - Reverted aggressive brace escaping that broke HMR
  - Frontmatter link icons align to first line of multiline text

## [0.34.3] - 2026-09-18 (retracted)

### Fixed

* crates/typedown-lang
  - Improve diagnostic messages

## [0.34.2] - 2026-09-16 (retracted)

### Fixed

* crates/typedown-lang
  - Intraword underscore (`a_b`) lexed as text per CommonMark rules

* packages/typerighter
  - Curly braces in content no longer eaten by Vue template compiler
  - Frontmatter link icons align to first line of multiline text

### Added

* crates/typedown-lang
  - `__` for bold and `___` for bold italic (matching `**`/`***`)

## [0.34.1] - 2026-09-16 (retracted)

### Fixed

* crates/typedown-incremental
  - Skip cache promotion for no_hash queries so they always recompute on reload

## [0.34.0] - 2026-09-16 (retracted)

### Feat

* crates/typedown-server, packages/typerighter
  - Support mermaid rendering with lazy load to avoid excessive bundled size

### Fixed

* crates/typedown-server, crates/typedown-incremental
  - Cache persistence: eagerly load all derived entries at startup to prevent dangling IDs across sessions
  - Cache dump wrapped in catch_unwind to clear corrupted cache instead of persisting it
  - Centralized cache directory path into `get_cache_dir`

## [0.33.2] - 2026-09-16 (retracted)

### Fixed

* packages/typerighter
  - Scale h3-h6 properly

## [0.33.1] - 2026-09-16 (retracted)

### Fixed

* crates/typedown-lang
  - Callout titles with quotes no longer split into separate tokens (e.g. `"frontend"` rendered correctly)

## [0.33.0] - 2026-09-16 (retracted)

### Fixed

* crates/typedown-server
  - File create/delete/rename now triggers sidebar and page updates (OS batching was merging Create+Modify into a single Modified event)
  - Dot access completions appear immediately when typing `.` (registered trigger characters)

## [0.32.7] - 2026-09-15 (retracted)

### Fixed

* packages/typerighter
  - Resizable mobile drawer with shared sidebar width
  - Wider default sidebar (272px to 300px)
  - Overscroll padding on sidebar for scrolling past last item
  - Resize handle clamped to 85vw on small screens

## [0.32.6] - 2026-09-15 (retracted)

### Fixes

* crates/typedown-lang
  -  Hash enum discriminant in StableHash for TdTypeEnum and TdObjectEnum

## [0.32.5] - 2026-09-15 (retracted)

### Fixes

* packages/typerighter
  - FOUC for fonts and modified time

## [0.32.4] - 2026-09-15 (retracted)

### Fixes

* packages/typerighter
  - Nested checkbox formatting

## [0.32.3] - 2026-09-15 (retracted)

### Documentation

* packages/typerighter
  - Broken link in README

## [0.32.2] - 2026-09-15 (retracted)

### Perf

* packages/typerighter
  - Avoid prerendering in parallel to prevent OOM on large vaults

## [0.32.1] - 2026-09-15 (retracted)

### Fixes

* crates/typedown-server
  - Invalidate diagnostics for typedown.yaml when it changes

* packages/typerighter
  - Allows scrolling into and cycling through search results

## [0.32.0] - 2026-09-15 (retracted)

### Feat

* packages/typerighter
  - Improve design of SSG

## [0.31.0] - 2026-09-14 (retracted)

### Fixed

* packages/typerighter, crates/typedown-lang, crates/typedown-server
  - File rename now updates sidebar, reroutes if viewing renamed page, and correctly invalidates incremental cache (stale type errors after rename)
  - File deletion reroutes to parent directory when viewing the deleted page
  - `index.td` now respects `_label` in page title
  - Sidebar metadata (`_label`, `_icon`) reactive on content changes
  - Glossary shows `description` and `summary` fields as excerpt
  - `${}` interpolation completions include scope variables (`self`, `fref`, etc.) alongside file suggestions
  - Code block overflow scrolling inside `details` callout
  - Schema rename properly invalidates client cache (delete old + create new)
  - macOS file rename events (`RenameMode::Any`) handled correctly
  - `RedNode::text()` pre-allocates buffer to avoid intermediate string allocations
  - Sidebar metadata refresh debounced to coalesce rapid saves
  - Page HMR detects when a real page replaces a directory index (e.g. `index.td` created)

## [0.30.8] - 2026-09-13 (retracted)

### Documentation

* packages/typerighter
  - Improve typerighter npm README

* editors/vscode
  - Improve vscode README and CHANGELOG

## [0.30.7] - 2026-09-13 (retracted)

### Fixes

* packages/typerighter
  - Direct accesses to fake directory index pages return 404

## [0.30.6] - 2026-09-12 (retracted)

### Features

* crates/typedown-lang
  - Add 55+ new icon entries across 7 categories:
    - Arrows and direction: `arrow_left`, `arrow_right`, `arrow_up`, `arrow_down`, `arrow_left_right`, `arrow_up_down`, `chevron_left`, `chevron_right`, `chevron_up`, `chevron_down`, `external_link`, `move`, `refresh`, `rotate`
    - Actions: `plus`, `minus`, `x`, `edit`, `save`, `download`, `upload`, `share`, `copy`, `print`, `filter`, `sort`, `undo`, `redo`, `log_in`, `log_out`
    - Media: `play`, `pause`, `stop`, `volume`
    - Layout: `list`, `grid`, `sidebar`, `menu`, `more`, `maximize`, `minimize`
    - Status: `success`, `warning`, `error`, `help`, `loading`
    - Combat and gaming: `sword`, `swords`, `crosshair`, `skull`
    - Connectivity: `wifi`, `bluetooth`, `power`

## [0.30.5] - 2026-09-12 (retracted)

* crates/typedown-server
  - Generic dot-access completion: `icon.` suggests icon names, works for any expression with fields
  - Expression completion: suggests variables in scope (builtins, file names, imports, closure params) in value positions

## [0.30.4] - 2026-09-12 (retracted)

### Fixes

* packages/typerighter
  - Prev and next navigation should prioritize index on top
  - Make TOC items preserve formatting
  - In prev and next cards, format index as folder title

## [0.30.3] - 2026-09-12 (retracted)

### Fixes

* crates/typedown-lang
  - Fix reactivity problems for sidebar and prev/next navigation

## [0.30.2] - 2026-09-12 (retracted)

### Fixes

* crates/typedown-lang
  - Preserve inline code, math, and interpolation i>

## [0.30.1] - 2026-09-12 (retracted)

### Fixes

* packages/typerighter
  - Dev server middleware now passes through Vite internal requests (`/@vite/client`, `/@id/...`) when `base_path` is set

## [0.30.0] - 2026-09-11 (retracted)

### Features

* crates/typedown-lang
  - `find_transitive_referrers`: find all files that transitively reference a given file via fref
  - Per-resource page data virtual module (`@typedown/pages?resource=<path>`) for granular HMR

* crates/typedown-server
  - `affectedFiles` field in content change notification for transitive fref invalidation
  - fref completions inside `${}` interpolation in markdown body
  - fref completion labels now show human-readable `_label` instead of file paths

* packages/typerighter
  - TOC hot reload via per-resource virtual module
  - Transitive HMR: changing a file invalidates all files that reference it
  - Sidebar scroll container with `overscroll-behavior: contain`
  - Skip-to-content link and keyboard-accessible sidebar resize
  - Header and footer use subtle background color for visual separation

### Fixes

* crates/typedown-lang
  - Preserve special characters (`.`, `:`, `#`, `+`) in TOC heading titles
  - Skip non-content files (SVGs, assets) in `references()` to avoid lexer panics
  - Move fref icon inside `<a>` tag to fix rendering inside `<p>` elements

* packages/typerighter
  - Remove `max-width` centering on content area
  - Heading scroll-margin-top accounts for sticky header offset

* editors/nvim
  - Better error messages in `TypedownPasteAsset` for clipboard and file write failures

## [0.29.0] - 2026-09-11 (retracted)

### Fixes

* crates/typedown-lang
  - Restore HirValueKind to non-discriminantly-only stable hashing to avoid broken cache

* crates/typedown-incremental
  - Enable cache dumping again

## [0.28.2] - 2026-09-11 (retracted)

### Fixes

* packages/typerighter
  - Broken assets transform

## [0.28.1] - 2026-09-11 (retracted)

### Fixes

* crates/typedown-incremental
  - Temporarily disable cache dumping to investigate broken cache loading

## [0.28.0] - 2026-09-10 (retracted)

### Features

* crates/typedown-lang
  - Support relative fref paths (`./` and `../`) resolved from the current file's directory

### Perf

* crates/typedown-incremental
  - Lax return type constraint on derived queries (accept any Id type, not just DerivedId)

* crates/typedown-lang
  - Optimize scope and runtime: interned scopes, streamlined symbol/HIR accessors, reduced overhead in ingredient storage (10min+ -> 3sec on large vaults)

### Fixes

* crates/typedown-lang
  - Allow indexing on string literal types (`"abc"[0]` no longer reports "not indexable")
  - Report missing `)` diagnostic when a call expression is interrupted by an outer context (e.g. `${fref('./...')}` with misplaced quote)

* editors/nvim
  - Rename `:TypedownPaste` to `:TypedownPasteAsset`
  - Use relative fref path (`./_assets/...`) in pasted asset references
  - Show warning when no supported image is found in clipboard

## [0.27.1] - 2026-09-09 (retracted)

### Perf

* crates/typedown-lang
  - Deduplicate singleton scopes to reduce cache bloat
  - Optimize stable hash of HIR
  - Use revision-based counter to perform more optimized LRU eviction

## [0.27.0] - 2026-09-08 (retracted)

### Features

* crates/typedown-lang
  - Support linked images / badge syntax: `[![alt](img-url)](link-url)`
  - Body-only files (no frontmatter) now produce a proper empty product instead of null

### Perf

* crates/typedown-lang
  - O(1) `StableHash` for `RedNode` via `FileRedNode` wrapper (offset + kind + text_len instead of recursive tree walk)

* crates/typedown-server
  - Timeout cache dump to prevent hanging on large vaults (10s limit)
  - Graceful SIGINT handling via `ctrlc` for cache persistence

* packages/typerighter
  - Instant sidebar via disk scan (bypass RPC for initial load)
  - Lazy site data loading (app mounts immediately, sidebar fills via HMR)
  - Disk-based search indexing (1251 RPC calls replaced with `globSync`)
  - Eagerly populate site data and search index in production builds

### Fixes

* crates/typedown-lang
  - Add `noopener` to all external link `rel` attributes

* crates/typedown-server
  - Gracefully handle write stream failure in TCP transport

* packages/typerighter
  - Auto-detect `basePath` from `typedown.yaml` for preview and dev commands
  - Fix HMR issues for sidebar virtual module
  - Support multiple notification handlers in RPC client
  - Eagerly fetch site data and search index during production builds

## [0.26.0] - 2026-09-07 (retracted)

### Perf

* crates/typedown-incremental
  - Split ingredient storage into typed arrays with composite DepId
  - Replace decoder DashMap with Vec<AtomicU64> for lock-free deserialization
  - Bulk-write StableHash for str/OsStr instead of byte-by-byte
  - Identity hasher for integer-keyed DashMaps
  - AtomicU32 verified_at to avoid write locks in green check
  - Point-lookup green check instead of set collection
  - Enable thin LTO for release builds

### Fixes

* crates/typedown-lang
  - Fix schema export including internal fields
  - Remove unused Set<T> wrapper

## [0.25.0] - 2026-09-06 (retracted)

### Fixes

* crates/typedown-lang
  - Failed exporting schemaless files

* packages/rpc-client
  - Use a handrolled rpc client

### Perf

* crates/typedown-server
  - Drop jsonrpsee and uses multithreading instead of tokio

## [0.24.1] - 2026-09-05 (retracted)

### Fixes

* crates/typedown-lang
  - Exported html for custom container contains unclosed templates

## [0.24.0] - 2026-09-05 (retracted)

### Perf

* packages/typerighter
  - Search indexing reads directly from disk instead of going through RPC, ~100x faster for large vaults
  - Virtual modules (site data, pages, search index) loaded lazily on first access instead of blocking startup

### Fixes

* packages/typerighter
  - Search bar styling

## [0.23.0] - 2026-09-05 (retracted)

### Features

* packages/typerighter
  - Add site footer with author and license from `typedown.yaml`
  - Add keyboard shortcut system (`Ctrl+K` / `Cmd+K` to toggle search)
  - Support `site.nav` links in `typedown.yaml` for header navigation

* crates/typedown-lang
  - Support `site.nav` config with icon syntax (`icon.book`)

### Refactor

* crates/typedown-lang
  - Parse `typedown.yaml` config via native typedown YAML parser, drop `yaml-rust2`
  - Replace markdown-it with Rust HTML emitter for markdown-to-HTML conversion

* packages/typerighter
  - Replace markdown-it pipeline with lightweight post-processor (shiki + Temml only)
  - Drop 14 npm dependencies (`markdown-it`, `@mdit-vue/*`, `@mdit/plugin-*`, `katex`, etc.)

### Fixes

* packages/typerighter
  - Fix `page.frontmatter` access error
  - Fix left sidebar overflow-x
  - Fix search toggle focus on `Ctrl+K` / `Cmd+K`
  - Use template refs for search toggle instead of DOM class query

## [0.22.2] - 2026-09-03 (retracted)

### Perf

* packages/typerighter
  - Avoid waterfall when fetching search indexes, site data, etc.

### Fixes

* packages/typerighter
  - `index.html` is no longer required and is ignored

## [0.22.1] - 2026-09-03 (retracted)

### Chore

* crates/typedown-server
  - Switch Linux release binary to static linking (musl) for NixOS/Alpine compatibility

## [0.22.0] - 2026-09-03 (retracted)

### Chore

* editors/vscode
  - Rename publisher to `huydo862003`
  - Add missing metadata
  - Unify the vscode extension to use 1 vsix variant to bypass vscode marketplace hassels

## [0.21.1] - 2026-09-02 (retracted)

### Perf

* packages/typerighter
  - Remove all dead dependencies

### Chore

* packages/typerighter
  - Bump packages to resolve vulnerabilities

## [0.21.0] - 2026-09-02 (retracted)

### Feat

* packages/typerighter
  - `typedown({ root })`: mount a vault as a subpath of an existing Vite app. Scopes bundled `vue()` to vault files, serves pages at `base_path` in dev via `configureServer` middleware, runs isolated build via `closeBundle`
  - `typerighter init` accepts `--name`, `--title`, `--description`, `--yes` flags for non-interactive scaffolding
  - `typerighter build <dir>` now resolves `<dir>` as the project root (passes resolved root to RPC server)

### Fixes

* crates/typedown-lang
  - Inline code blocks (`` `{ a: b }` ``) no longer emit invalid code range indicator diagnostics

## [0.20.4] - 2026-09-02 (retracted)

### Fixes

* crates/typedown-lang
  - Icon handling in markdown body

## [0.20.3] - 2026-09-01 (retracted)

### Perf

* crates/typedown-lang
  - Add `export_resource_meta`: lightweight metadata export that skips `json::to_json` and markdown body export

* crates/typedown-server
  - Add `list_sidebar` RPC endpoint returning only sidebar-relevant fields (filepath, schema, label, icon, metadata)

* packages/typerighter
  - `fetchSiteData` uses `listSidebar` for content tree instead of `listFilesGroupedBySchema`

## [0.20.2] - 2026-09-01 (retracted)

### Feat

* packages/typerighter
  - By default, folders sort above files in sidebar (unless explicitly ordered with numeric prefix)
  - Schemaless files support `_label` and `_icon`

* crates/typedown-server
  - Add `schemaLabel` to `TdContentSummary`, `TdBuiltResource`, and `TdSchemaInfo`
  - JSON serialization includes builtins for `TdSchemaObj` and `TdProductObj`

* packages/typerighter
  - Display `schemaLabel` in page eyebrow (falls back to raw schema name)
  - Folder icon inherits from index file's `_icon`
  - Folder label inherits from index file's `_label`
  - Sidebar interleaves files and folders sorted by numeric prefix

## [0.20.1] - 2026-09-01 (retracted)

### Fixes

* crates/typedown-incremental
  - **Fix false cycle panics during concurrent query execution**: cancelled queries left stale `Computing` state in the query cache, causing other threads to detect false dependency cycles and panic. Wrap query execution in `catch_unwind` to ensure `Computing` entries are always cleaned up on cancellation.

## [0.20.0] - 2026-09-01 (retracted)

### Feat

* crates/typedown-lang
  - Support schema label and icon
  - Enhance consistencies of type system regarding internal fields

## [0.19.0] - 2026-08-31 (retracted)

### Feat

* crates/typedown-lang
  - Support `|` operator for enum

## [0.18.0] - 2026-08-31 (retracted)

### Feat

* crates/typedown-lang
  - **Page icons**: add `_icon` built-in field with dedicated `Icon` type and `icon` built-in module
  - LSP autocompletion for `_icon` values with all available icon names

* packages/typerighter
  - Render page icons in sidebar nav (replaces generic file icon when set)
  - Render page icons in page header (only when explicitly set)

### Fixes

* crates/typedown-lang
  - **Formatter deleting `$$` and code blocks**: `MathBlock` and `CodeBlock` were missing from `MdBlockElement` AST wrapper, causing the formatter to silently drop them when nested inside list items

## [0.17.5] - 2026-08-31 (retracted)

### Fixes

* packages/typerighter
  - FOUD issues when accessing the website

## [0.17.4] - 2026-08-31 (retracted)

### Fixes

* packages/typerighter
  - Broken font imports

## [0.17.3] - 2026-08-31 (retracted)

### Perf

* packages/typerighter
  - Optimize css loading by splitting fonts out of main.css

## [0.17.2] - 2026-08-31 (retracted)

### Fixes

* crates/typedown-lang
  - Don't strip _label when export header

## [0.17.1] - 2026-08-31 (retracted)

### Fixes

* packages/typerighter
  - Properly copy public dir to output

## [0.17.0] - 2026-08-31 (retracted)

### Feat

* crates/typedown-lang
  - **Excess field check**: schema-typed mappings now report unknown fields that are not declared in the schema

* crates/typedown-incremental
  - **Cache GC**: identity map cleanup, LRU eviction (`LRU_CAPACITY = 1024`), field data cleanup on stale entries
  - **Fallible getters**: `try_<field>` on all struct types (input, derived, interned), returns `None` on dead data
  - `specialize!` proc macro: stable autoderef-based dispatch (no nightly)

### Refactor

* **Remove nightly Rust**: replace `FieldEncodable`/`FieldDecodable` (nightly `specialization`) with `field_encode`/`field_decode` default methods on `Encodable`/`Decodable`
  - Switch `rust-toolchain.toml` to stable
  - Update flake.nix, CI workflows, and all DEVELOPMENT.md docs

* crates/typedown-lang
  - `base_path` config moved from `build.base_path` to `site.base_path`

### Fixes

* packages/typerighter
  - **Base path routing**: client-side navigation now preserves `base_path` in browser URL
  - `normalizeHref` uses segment-boundary check to prevent partial prefix stripping
  - `withBase` guards against paths missing leading `/`
  - Search results wrapped in `withBase` for correct navigation
  - CLI `--base` no longer defaults to `/`, allowing `site.base_path` from config to take effect

## [0.16.0] - 2026-08-27 (retracted)

### Feat

* crates/typedown-server
  - **Inlay hints**: display inferred types and resolved references inline in the editor
  - **Create linked resource** command: create a new file from an `fref()` that doesn't resolve yet
  - Enhanced completions, hover, go-to-definition, and code actions for typedown frontmatter

* crates/typedown-lang
  - Functions now receive project context for project-aware evaluation

* packages/tree-sitter
  - Properly highlight kebab-case identifiers in containers

* editors/nvim
  - Lint and format commands
  - Image paste command

* editors/vscode
  - `createLinkedResource` command support

* Syntax highlighting (all editors)
  - Type keyword highlighting in postfix expressions

* homepage
  - New documentation site with guides and references

## [0.15.1] - 2026-08-26 (retracted)

### Fixes

* crates/typedown-rpc
  - FS watcher scoped to vault root, no longer triggers on build output in `dist/`
  - Custom error code (`-32002`) for query cancellation, exported from WASM as `RPC_CANCELLED_CODE`
  - `rpc_err` returns structured JS `Error` with `.code` property
  - Custom panic hook suppresses "Box<dyn Any>" stderr noise for expected cancellation panics

* packages/typerighter
  - `TypedownContext` retries RPC calls transparently on cancellation (up to 3 attempts)

* editors/vscode
  - Fixed paste handler: `SnippetString` escaping so `${fref("...")}` is inserted as literal text

## [0.15.0] - 2026-08-26 (retracted)

### Breaking changes

* crates/typedown-lang
  - **Schema inheritance** (`_extends`): schemas can extend other schemas (#105)
  - **Schema/product type split**: separate schema types from structural product types, remove structural type (#106)
  - **Modules** (`_imports`): `_<name>/` directories are internal (excluded from content discovery), `_imports` meta-field for scoped file imports (#110)

### Fixes

* crates/typedown-lang
  - Schemaless files now return product type instead of schema type

* crates/typedown-lsp
  - `fref()` completions and go-to-definition now resolve paths relative to vault root, not project root

* crates/typedown-rpc
  - RPC server no longer crashes when editing files (catch `Cancelled` panics from incremental query cancellation)
  - Content notifications now send vault-relative paths (fixes cache invalidation in TypedownContext)
  - FS watcher task wrapped in cancellation guard (prevents silent watcher death)

* packages/typerighter
  - Schema change now clears `cachedFilesGroupedBySchema` (prevents stale sidebar data)
  - Exclude index files from directory listings
  - Layout and glossary row improvements
  - Clamp the the prev/next line in button

### Feat

* packages/typerighter
  - Site data (content tree, schemas, directory listings) extracted into `@typedown/site-data` virtual module with HMR support
  - Page glob (`import.meta.glob`) extracted into `@typedown/pages` virtual module with HMR support
  - Sidebar, search index, and page list all update without full page reload on file create/delete/schema change
  - `siteData` provided as `shallowRef` for Vue reactivity
  - Added HMR architecture documentation and pitfalls to README

## [0.14.1] - 2026-08-25 (retracted)

* packages/typerighter
  - Generate description for glossary

## [0.14.0] - 2026-08-25 (retracted)

* packages/typerighter
  - Improve type system
  - Improve layout, frontmatter
  - Add glossary view

## [0.13.0] - 2026-08-24 (retracted)

* packages/typerighter
  - Add github corner icon if there's a repo config

## [0.12.2] - 2026-08-24 (retracted)

* packages/typerighter
  - Properly track active toc item highlighting

## [0.12.1] - 2026-08-24 (retracted)

* packages/typerighter
  - Fix build failure: type schema files in `_types/` now correctly serve the not-found page instead of crashing the bundler
  - Vault diagnostics in dev mode now print after the server URL instead of before
  - Vault check runs async after server starts, no longer blocking startup
  - Improve transform error logging: errors now include file path and message

## [0.12.0] - 2026-08-24 (retracted)

BREAKING CHANGE: Retouch vault configuration and organization
- Remove `assets_dir` config
- Remove `content_dir` and `schema_dir` config
- Unify to 1 `root_dir` config

## [0.11.5] - 2026-08-23 (retracted)

* packages/typerighter
  - Properly layout the show more button in a frontmatter list

## [0.11.4] - 2026-08-22 (retracted)

* packages/tree-sitter
  - Add syntax highlighting for ? postfix operator

## [0.11.3] - 2026-08-22 (retracted)

* packages/typerighter
  - Style frontmatter widget list as list of bullet point instead of inline list

## [0.11.2] - 2026-08-22 (retracted)

* packages/typerighter
  - Fix broken static asset serving in vite dev server

## [0.11.1] - 2026-08-22 (retracted)

* packages/typerighter
  - Fix broken ssg

## [0.11.0] - 2026-08-22 (retracted)

* crates/typedown-lang
  - Support existential type
  - Support default and computed in schema definition
  - Support ? operator for optional, remove optional property in schema definition

## [0.10.2] - 2026-08-14 (retracted)

* crates/typedown-lang
  - Container block incorrectly consuming ::: when parsing

## [0.10.1] - 2026-08-14 (retracted)

* crates/typedown-lang
  - Allow tables in markdown to indent

* packages/tree-sitter
  - Add syntax highlighting for container shorthand

* editors/nvim
  - Fix local plugin loader to prioritize our dev version for easy dev testing

## [0.10.0] - 2026-08-14 (retracted)

* crates/typedown-lang
  - Allow blank lines in lists before indented blocks
  - No longer require trailing space between blockquote and content

## [0.9.0] - 2026-08-13 (retracted)

* crates/typedown-lang
  - Add `public_dir` to vault config under `site`, defaults to `public`

* packages/typerighter
  - Add SEO meta tags: OpenGraph, Twitter Card, canonical URL, JSON-LD structured data
  - Add sitemap.xml generation during build
  - Add robots.txt scaffolding in init
  - Add favicon.svg scaffolding from brand icon in init
  - Add public directory support via Vite `publicDir`
  - Add client-side KaTeX rendering for page titles and sidebar tree labels
  - Add per-page document title and meta description updates
  - Fix syntax highlighting: always use dark Shiki theme for code blocks
  - Fix prev/next title overflow with 2-line clamp
  - Fix breadcrumb Home never truncated
  - Fix breadcrumb ellipsis button vertical alignment
  - Fix folder icon color to sienna for visual distinction from file icons
  - Fix scroll-to-top on page navigation without hash
  - Default dev server port to 8686
  - Increase sidebar tree MAX_VISIBLE from 4 to 20
  - Use `_label` as canonical display name, remove `title` from example schemas

## [0.8.0] - 2026-08-13 (retracted)

* packages/typerighter
  - Collapse too long breadcrumbs
  - Add previous/next page navigation
  - Add reusable TdDropdown component with click-outside handling
  - Add `typerighter/shared` package export for generated templates
  - Add centralized index URL helpers and `stripTrailingSlash`
  - Hide empty and builtin-prefixed frontmatter fields
  - Include virtual index pages in prev/next navigation

## [0.7.0] - 2026-08-13 (retracted)

* crates/typedown-lang
  - Rewrite markdown exporter to strip source indentation from nested blocks
  - Report unresolved identifiers in interpolations during vault check
  - Add optional `repo` field to `typedown.yaml`
  - Use `_label` as the canonical display name, fall back to parent directory for index files

* packages/typerighter
  - Add previous/next page navigation
  - Add `basePath` and `repo` to site config
  - Render relation lists as bullet lists instead of inline
  - Fix directory and index page routing to use `/index` suffix
  - Fix folder label overflow in sidebar tree
  - Fix frontmatter row alignment for multiline values

## [0.6.0] - 2026-08-12 (retracted)

* crates/typedown-lang
  - Add container shorthand syntax `[[identifier {props}]]`
  - Support kebab-case identifiers in container blocks and shorthands
  - Allow empty container blocks (`::: note` followed by `:::`)
  - Treat unclosed `[` and `![` before newline as plain text instead of errors

* packages/typerighter
  - Add tooltip component with floating-vue-style dark theme
  - Add TOC active heading highlight via IntersectionObserver
  - Add search keyboard navigation (arrow keys + enter) and loading spinner
  - Add search result grouping by page
  - Add resizable sidebar and table columns
  - Add `[[directory-index]]` custom component for inline directory listings
  - Add deterministic pill colors for select/multiselect frontmatter fields
  - Improve code block styling: full-bleed on mobile, border-radius, full-width highlights
  - Improve inline code styling: border-radius, link color, heading size
  - Fix breadcrumb overflow with ellipsis and `aria-hidden` on separators
  - Fix code blocks inside containers and blockquotes breaking layout
  - Fix timestamp alignment in sidebar tree and content nav
  - Fix search input overflow when sidebar is narrow
  - Replace hardcoded font sizes with design tokens across all components
  - Replace unicode checkbox characters with lucide icons
  - Extract TOC into standalone `TdToc` component
  - Move `TdDirectoryIndex` to custom components directory

## [0.5.1] - 2026-08-12 (retracted)

* packages/typerighter
  - Improve sidebar nested item stylings
  - Improve index file styling
  - No longer strip index from path

## [0.5.0] - 2026-08-11 (retracted)

* crates/typedown-lang
  - Fix infinite loop when a container block is nested inside a list item
  - Fix nested list multi-indentation
  - Fix bullet/ordered/toggle list markers not followed by spaces being treated as lists
  - Fix empty list item diagnostics and list space diagnostics
  - Fix HIR lowering for inline math in strings
  - Fix `[...]` now parsed as text instead of a link attempt
  - Support horizontal rules and backslash escape
  - Drop toggle list syntax
  - Require Debug on incremental ingredient trait and all implementors
  - Add readable query names in debug builds
* crates/typedown-server
  - Fix ref-cell panic in WASM RPC client
  - Improve check command with vault error reporting
  - Exclude non-relevant files from directory scan
  - Offload RPC work off the main thread
  - Load cache on RPC startup for faster responses
  - Improve name resolver performance with a fast path
* packages/typerighter
  - Fix CLI error reporting and improve check command output
* editors/nvim
  - Remove conflicting C-v keymap

## [0.4.4] - 2026-08-09 (retracted)

* crates/typedown-types
  - Wrong exhaustion check of filestream

## [0.4.3] - 2026-08-09 (retracted)

* packages/rpc-server
  - Make install.js more robust on nixos

## [0.4.2] - 2026-08-09 (retracted)

* packages/rpc-server
  - Detect NixOS and install properly for rpc-server

## [0.4.1] - 2026-08-09 (retracted)

* packages/typerighter
  - Fix the index listing to correctly link to children dir

## [0.4.0] - 2026-08-09 (retracted)

* crates/typedown-lang
  - Support custom components `::: name {prop="value" flag}`
  - Support code ranges in code block (` ```js{1,3,5-8} `) with `language()` and `line_ranges()`
  - Rename callout to container across the AST, formatter, and exporter
  - Treat `{` and `}` as lexer tokens
  - Add container title support
  - Support typeless `.td` files
  - Support `.md` files alongside `.td`
  - Remove non-standard CommonMark syntax extensions
* packages/tree-sitter/typedown-md
  - Grammar and external scanner for container props and slot separators
  - Corpus coverage for containers, nested containers, and code block ranges
  - Fix container title parsing
* packages/typerighter
  - Add templating and snippet support
  - Render frontmatter in the default theme
  - Implement document search with MiniSearch
  - Show file modification time and improve theming
  - Improve sidebar directory tree navigation
  - Add file icons to directory listings
* editors
  - Update Neovim highlight queries and the VS Code TextMate grammar for container syntax

## [0.3.1] - 2026-08-04 (retracted)

* packages/typerighter
  - Use Vite manifest to resolve client entry (fixes broken hydration)
  - Pre-render virtual index page in SSG build
  - Clear output directory before building to prevent stale assets

## [0.3.0] - 2026-08-04 (retracted)

[0.2.3] - 2026-08-04 (retracted)

* crates/typedown-server
  - Add close() to WASM RPC client for safe cleanup
* packages/typerighter
  - Migrate CLI to cac framework with --help, --version, and options
  - Clean build output with phase summaries, timing, and progress percentage
  - Add file logging to .typedown/.local/logs/
  - Detect existing project in init and generate .gitignore
  - Introduce AppContext for resource lifecycle management
  - Drop consola, use picocolors directly

## [0.2.2] - 2026-08-04 (retracted)

* packages/typerighter
  - Avoid the server hanging after build
  - Improve the server logging for phases

## [0.2.1] - 2026-08-04 (retracted)

* packages/typerighter
  - Bundle typerighter into ssr build to avoid dual vue instances

## [0.2.0] - 2026-08-03 (retracted)

* packages/typerighter
  - Fix build and dev command failure for cli

## [0.1.6] - 2026-08-02 (retracted)

* packages/typerighter
  - No longer inject html

## [0.1.5] - 2026-08-02 (retracted)

* packages/typerighter
  - Split cli to a vite endtrypoint and properly import it

## [0.1.4] - 2026-08-02 (retracted)

* packages/rpc-server
  - Support unref() to avoid keeping the event loop alive

* packages/typerighter
  - Support CLI
  - Prevent building from keeping the event loop alive by unref() the server
  - Use random port for RPC server

* crates/typedown-lang
  - Support exporting assets to markdown

## [0.1.3] - 2026-08-02 (retracted)

* packages/rpc-server
  - Prioritize binary on PATH

## [0.1.2] - 2026-08-02 (retracted)

* packages/rpc-server
  - Fall back to system PATH when typedown-rpc binary is not in node_modules

* editors/nvim
  - Add list[T] and dict[K,V] syntax highlighting for index expressions
  - Fix devicons icon key (use file extension 'td' instead of filetype 'typedown')

* editors/zed
  - Add list[T] and dict[K,V] syntax highlighting for index expressions

* editors/vscode
  - Add list[T] and dict[K,V] syntax highlighting via tmLanguage pattern

## [0.1.1] - 2026-08-01 (retracted)

* crates/\*, packages/\*, editors/\*
  - Report unresolved identifiers as errors when used as field values
  - Skip diagnostics for non-td files (fixes false errors on typedown.yaml)
  - Add Nix flake build for typedown-lsp and typedown-rpc
  - Fix repo URLs in npm packages

## [0.1.0] - 2026-08-01 (retracted)

First major version with core compiler + language services and static site generator
