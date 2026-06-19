# pdf-app-core

Shared, platform-agnostic **application core** for the Rust-native PDF editors
([`pdf-desktop`](../pdf-desktop) and [`pdf-mobile`](../pdf-mobile)). It sits
between the [`pdf-core`](../pdf-editor-rust-core) engine and the per-platform
Dioxus shells, and owns everything that is *not* OS-specific.

```
pdf-core (engine)  ──>  pdf-app-core (this crate)  ──>  pdf-desktop / pdf-mobile
   native Rust            session · viewport ·              Dioxus shells
   render · writer        render protocol · tools ·         (windowing, OS I/O)
   forms · crypto         undo/redo · components · theme
```

## Why this exists

Both apps are built **in Rust with Dioxus** and link the engine **natively** —
no WASM, no hand-written FFI. To avoid duplicating app logic across the two
repos while keeping them independently buildable, the common pieces live here.

## Modules

| Module | Responsibility |
|--------|----------------|
| `session` | Open/close a document, dirty tracking, incremental save. Wraps `pdf_core::PdfDocument` + `PdfEditor`. |
| `viewport` | Zoom, fit modes, DPR-aware scaling, PDF↔CSS coordinate transforms. Rust port of the old `pdf-ui-core` TS math. |
| `render_service` | The `pdfpage://render/{page}?scale=&dpr=` protocol: render → RGBA → PNG. Engine-facing, framework-agnostic. |
| `tools` | Editor tool state machine (`Select`, `Pan`, `TextEdit`, `Annotate`, `Form`, `Sign`, `Pages`) + per-tool settings. |
| `commands` | `Command` enum + bounded undo/redo `History`. |
| `theme` | The **Claude-inspired design tokens** (light + dark), mirrored in `assets/theme.css`. |
| `components` | Shared Dioxus RSX: `EditorShell`, `TopBar`, `LeftRail`/`LeftPanel`, `PageView`, `ToolsPanel`. |

## Design system

The visual language is documented in [`DESIGN.md`](./DESIGN.md): an
**Acrobat-familiar layout** (left rail, floating page, right Tools panel)
rendered in **Claude's warm-paper aesthetic** (ivory surfaces, clay/coral
accent, soft radii). Tokens live in:

- `src/theme.rs` — Rust constants (used for default annotation colours, etc.)
- `assets/theme.css` — CSS custom properties (consumed by the RSX components)
- `assets/components.css` — component styles implementing the layout

Keep `theme.rs` and `theme.css` in sync — they are a 1:1 mirror.

## The render bridge

Dioxus chrome is native RSX; only the rendered **page** crosses into the
webview, as a PNG served by a custom protocol. Each app registers the handler
and forwards to `render_service::render_png`:

```rust
// in the app's renderer setup
let req = pdf_app_core::render_service::parse_request(uri)?;
let png = pdf_app_core::render_service::render_png(session.document(), req)?;
// return `png` with content-type image/png
```

## Build & test

```bash
cargo test            # unit tests for viewport, render_service, tools, commands
cargo clippy -- -D warnings
cargo fmt --check
```

This crate depends on `pdf-core` by relative path (`../pdf-editor-rust-core`),
which holds when all repos are checked out as submodules under `pdfEditor/`.
