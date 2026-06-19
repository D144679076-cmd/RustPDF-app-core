# PDF Editor — Design System

**"Acrobat-familiar layout, Claude-warm aesthetic, beginner-simple."**

This is the canonical UI/UX specification for `pdf-desktop` and `pdf-mobile`.
Both apps consume the same tokens (`src/theme.rs` ↔ `assets/theme.css`) and the
same RSX components (`src/components/`), so the look is identical across
platforms — only the *placement* of panels changes (side rails on desktop,
bottom sheets on mobile).

---

## 1. Design principles

1. **Familiar spatial model.** Anyone who has used Adobe Acrobat should know
   where everything is on first launch: a left navigation rail (thumbnails /
   search / bookmarks), the page floating on a calm canvas in the center, and a
   right-hand **Tools** panel. We borrow Acrobat's *layout*, not its clutter.
2. **Progressive disclosure.** The top bar shows ~5 actions. Every other tool
   lives one click deep in the right Tools panel, and a tool's options appear
   **only when that tool is active**. No 40-icon ribbon.
3. **Calm, warm, human.** Claude's paper aesthetic — ivory surfaces, a single
   clay/coral accent, soft corners, generous spacing. The UI recedes; the
   document is the hero.
4. **One restrained accent.** Coral (`#CC785C`) marks *the* primary action and
   the active tool — nothing else competes for attention.
5. **Touch-first, pointer-friendly.** Hit targets ≥ 40px; the same components
   reflow from desktop rails to mobile sheets without a redesign.

---

## 2. Color

### Light — "Warm Paper" (default)

| Token | Hex | Use |
|-------|-----|-----|
| `--paper` | `#FAF9F5` | App background |
| `--surface` | `#FFFFFF` | Panels, toolbars, cards |
| `--canvas` | `#ECEAE2` | Document canvas behind the page |
| `--ink` | `#1F1E1C` | Primary text |
| `--ink-muted` | `#6B6862` | Secondary text, labels |
| `--ink-faint` | `#97938B` | Hints, disabled |
| `--line` | `#E5E2D9` | Hairline dividers |
| `--line-strong` | `#D6D2C7` | Input borders, separators |
| `--accent` | `#CC785C` | Active tool, primary button, focus |
| `--accent-hover` | `#B5654A` | Hover/pressed accent |
| `--accent-soft` | `#F5E4DC` | Active tab bg, selection wash |
| `--success` | `#5B8C5A` | Saved, valid signature |
| `--warning` | `#C9942A` | Unsaved, caution |
| `--danger` | `#BF4D43` | Destructive, invalid |
| `--info` | `#4A7BA6` | Informational |

### Dark — "Warm Charcoal"

| Token | Hex |
|-------|-----|
| `--paper` | `#262521` |
| `--surface` | `#302E29` |
| `--canvas` | `#1B1A17` (near-black, focuses the page) |
| `--ink` | `#F0EEE6` |
| `--ink-muted` | `#B0ABA0` |
| `--line` | `#3A3833` |
| `--accent` | `#E08769` (brighter coral for contrast) |
| `--accent-soft` | `#3D2E27` |

Switch via `data-theme="dark"` on the shell root.

### Annotation swatches (user-facing)

Coral `#CC785C` · Yellow `#FFD54A` · Green `#7BC86C` · Blue `#6BA4E0` ·
Pink `#F38BB0` · Purple `#A98BD9`. Coral is the default.

---

## 3. Typography

| Role | Stack | Notes |
|------|-------|-------|
| UI sans | `Inter, "SF Pro Text", "Segoe UI", system-ui, sans-serif` | All chrome. Approximates Claude's Styrene. |
| Display serif | `"Tiempos Text", "Iowan Old Style", Georgia, serif` | Welcome screen title only. |
| Mono | `"JetBrains Mono", ui-monospace, monospace` | Object inspector, page-number field. |

**Scale (px):** 10 (tool labels) · 12 (meta) · 13 (panel headers) · 14 (base) ·
16 (emphasis) · 22 / 28 / 36 (welcome). Base line-height 1.5. Weight: 400 body,
540–600 emphasis (never heavier — keeps the paper feel).

---

## 4. Spacing, radius, elevation, motion

- **Spacing** (4px base): 4 · 8 · 12 · 16 · 24 · 32.
- **Radius:** 6 (controls) · 10 (buttons, panels) · 14 (cards, sheets) ·
  999 (pills, swatches). The **page itself** keeps a near-square 2px radius —
  paper, not a card.
- **Elevation:** subtle and warm.
  - `--shadow-sm` controls/hover.
  - `--shadow-md` popovers, mobile sheets.
  - `--shadow-page` the floating page: `0 2px 8px rgba(0,0,0,.12)` + 1px ring.
- **Motion:** 120ms hover, 200ms panel reveal, 240ms sheet slide
  (`cubic-bezier(.22,.61,.36,1)`). Respect `prefers-reduced-motion`.

---

## 5. Layout anatomy (desktop)

```
┌──────────────────────────────────────────────────────────────────────┐ 52px
│ ☰   invoice-2026.pdf                  📂 Open   💾 Save    ⤴  ☀/🌙      │ TopBar
├────┬──────────────────────────────────────────────────────┬───────────┤
│ ▤  │  ◀  3 / 12  ▶        🔍 ───●──── 125%   ⤢ Fit Width    │   ◐ props │ 40px SubBar
│ ⌕  ├──────────────────────────────────────────────────────┤  ┌──────┐ │
│ ≡  │                  ░░░░ canvas (warm grey) ░░░░          │  │swatch│ │
│    │             ┌────────────────────────────┐            │  │ row  │ │
│ L  │             │                            │             │  └──────┘ │  T
│ e  │             │        PDF  PAGE           │             │  opacity  │  o
│ f  │             │      (floating, shadow)    │             │  ──●───   │  o
│ t  │             │                            │             │           │  l
│ R  │             └────────────────────────────┘            │  [↶][↷]   │  s
│ ai │                                                        │           │
│ l  │                                                        │ ⊙ Select  │
│    │                                                        │ T  Edit   │
│56px│                                                        │ ▤ Annot ● │
└────┴────────────────────────────────────────────────────── ┴───────────┘
       │←── left panel 280px (when a tab is open) ──→│        props 320  rail 56
```

- **TopBar (52px):** menu · title · `Open` (ghost) · `Save` (primary coral) ·
  Share · theme toggle. File-level only.
- **SubBar (40px):** page prev/next + `n / total` field, zoom slider + %,
  fit-mode menu. Sits above the canvas, scrolls with nothing.
- **Left rail (56px):** icon tabs — Thumbnails, Search, Bookmarks. Clicking one
  slides out the **Left panel (280px)**; clicking the active tab collapses it.
- **Canvas:** `--canvas` background, vertical scroll, pages centered with 24px
  gaps and `--shadow-page`.
- **Tools panel (right):** a 56px **rail** of tool categories on the far right;
  selecting one opens the **320px property panel** to its left with *that
  tool's* controls. Undo/redo live at the top of the property panel.

---

## 6. Component specs

### TopBar
- Height 52, `--surface`, bottom `--line`.
- Title: 14px/560, ellipsis. A `•` dot prefix in `--warning` when unsaved.
- `Save` is the only `--accent` (primary) button in the bar.

### Left rail + panel
- Rail buttons 40×40, radius 10. Active = `--accent-soft` bg + `--accent` icon.
- **Thumbnails:** vertical list of page PNGs (rendered at low scale via the same
  `pdfpage://` protocol), 1-based number caption, current page ringed in accent.
- **Search:** input + result count; hits as rows `Page n · …snippet…`, the match
  bolded; clicking scrolls + flashes a coral highlight on the page.
- **Bookmarks:** indented outline tree; chevrons to collapse; current
  destination ringed.

### Page canvas
- Each page = `<img src="pdfpage://render/{i}?scale=&dpr=">` + an absolutely
  positioned `.page-overlay` for selection/annotation/forms.
- Lazy-load offscreen pages; show a `--line` skeleton block until the PNG
  arrives.
- Text selection draws translucent `--accent` rects; copy via overlay.

### Tools panel
- Tool rail (far right, 56px): **Select · Edit · Annotate · Forms · Sign ·
  Pages**, each an icon + 10px label. Active = `--accent-soft` + `--accent`.
- Property panel (320px) content is **contextual** (see §7).
- Undo/redo icon buttons pinned top-right of the property panel; disabled state
  uses `--ink-faint`.

### Welcome / empty state
- Centered on `--paper`. Serif title *"Open a PDF to get started"* (28px),
  muted subtitle, a dashed `--line-strong` drop zone, and a coral
  `Choose File` button. Recent files as cards below (desktop).

### Dialogs / toasts
- Dialogs: `--surface`, radius 14, `--shadow-md`, 480px max; primary action
  coral, secondary ghost.
- Toasts: bottom-center pill, `--surface`, left accent bar by semantic color
  (`Saved` → success, `Couldn't open file` → danger). Auto-dismiss 4s.

---

## 7. Contextual property panels (per tool)

| Tool | Property panel shows |
|------|----------------------|
| **Select** | Document info: page size, dimensions, "Copy text" hint. Nothing to configure. |
| **Edit Text** | Font family, size, B / I / U, text color (swatches), alignment. Bound to `RichFormat`. |
| **Annotate** | Sub-tool row (Highlight · Underline · Strike · Note · FreeText · Ink · Stamp), color swatches, opacity slider, stroke width (ink/shapes), font size (FreeText). |
| **Forms** | List of fields with type icons; selected field shows value editor; "Flatten form" action; FDF/XFDF import/export. |
| **Sign** | Draw / type / image signature; place on page; below: existing signatures with `✓ Valid` (success) / `✗ Invalid` (danger) / `? Unknown` badges. |
| **Pages** | Page grid (thumbnails); per-page rotate ⟲⟳, delete, drag-reorder; extract selection → new PDF; insert / merge another PDF. |

Switching tools animates the panel content with a 200ms cross-fade; the rail
selection is the single source of truth.

---

## 8. Mobile adaptation

The same components, re-parented (triggered at ≤ 760px and by the `mobile`
feature flag):

```
┌──────────────────────────────┐
│ ☰   invoice.pdf        ⤴  ⋯   │  TopBar (compact)
├──────────────────────────────┤
│                              │
│        PDF PAGE              │  full-bleed canvas,
│      (pinch / fling)         │  pinch-zoom + double-tap
│                              │
│                              │
├──────────────────────────────┤
│  ▤        ⌕        ✎     ⋯   │  bottom toolbar (4 primary)
└──────────────────────────────┘
        ↑ tapping a tool raises a bottom sheet
```

- Left rail → **bottom toolbar** (Pages, Search, Annotate, More).
- Left panel & Tools properties → **bottom sheets** (drag handle, 60vh max,
  `--shadow-md`, slide-up 240ms).
- Safe-area insets honored (`env(safe-area-inset-*)`).
- Larger hit targets (48px), thumb-reachable primary actions.

---

## 9. Iconography & accessibility

- **Icons:** [Lucide](https://lucide.dev) (clean, open-source). 18px in bars,
  20px on mobile. `name` values in components map to Lucide ids
  (`folder-open`, `save`, `highlighter`, `signature`, `layout-grid`, …).
- **Contrast:** body/`--paper` ≥ 7:1; `--accent`/white passes AA for UI text.
- **Focus:** 2px `--accent` ring with 2px offset on every interactive element;
  full keyboard navigation (Tab order follows visual order).
- **Labels:** every icon button has `title` + `aria-label`.
- **Reduced motion:** disable slide/scale animations under
  `prefers-reduced-motion: reduce`.

---

## 10. Implementation pointers

- Tokens: edit **`src/theme.rs` and `assets/theme.css` together**.
- Layout/components: `assets/components.css` + `src/components/*.rs`.
- New tool? Add a `Tool` variant (`src/tools.rs`), an icon to the rail, and a
  property-panel branch (§7). No top-bar change — that's the whole point.
- Mockups in this doc are normative for spacing and hierarchy; pixel metrics
  come from `theme::layout`.
