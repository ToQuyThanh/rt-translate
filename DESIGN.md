# ABeam desk (navy and warm neutrals)

Visual system for rt-translate. It replaced Acrylic (Fluent Material) in the main-window redesign. The source is the ABeam Consulting design language: navy and warm neutrals, squared 2px corners, hairline borders, and no shadows.

One window. Everything fits without a page scroll; only the text panes and the history list scroll inside themselves. The window, languages, shortcut, tone, and history stay as they are.

Defining traits:

- Navy `#001964` for brand, primary actions, and selection. Warm cream and sand for surfaces.
- Every radius is 2px. The status dot is the only circle.
- Hairline borders do the work shadows used to do. No shadows anywhere.
- Motion is opacity only, 120ms, `cubic-bezier(0.2, 0, 0.2, 1)`. Nothing slides, nothing scales.

## Colors

- Navy `#001964`
- Navy-50 `#f2f4f9` (selected history row)
- Navy-100 `#e4e8f1` (navy badge)
- Taupe `#7d6e59` (eyebrow labels)
- Sand `#c8beaa` (skipped dot)
- Cream `#f0ebe3` (compose output)
- Warm-50 `#f8f5f0` (page and plain text boxes)
- Text `#1a1a1a`, secondary `#4d4d4d`, muted `#808080`
- Borders `#e0e0e0` (subtle), `#cccccc` (default)
- Success `#2e7d52`, warning `#c8893b` with badge `#f6ecdd` / `#8a5a1e`
- Danger `#a4262c`

## Typography

- Segoe UI, then Yu Gothic UI, then system sans.
- Sizes: 11 (eyebrow and meta), 12, 13, 14, 15 (content), 16, 18 (app name).
- Eyebrow: 11px, 600, letter-spacing 0.1em, uppercase, taupe.
- Text panes: 15px / 1.6, `white-space: pre-wrap`.
- App name: 18px / 700, navy, letter-spacing -0.01em.

## Layout

- Root: `100vh`, `overflow: hidden`, flex column. The window itself never scrolls. Minimum usable window is about 1000×640.
- Header is a 55px white bar with a 1px `#e0e0e0` bottom border, padding `10px 20px`, gap 16. Order: app name, language pair, Auto/Manual, spacer, status, history toggle.
- Body is a flex row with `min-height: 0`. Left is the desk (padding 16, gap 16), right is the 320px history rail with its own left border.
- Incoming panel: `flex: 1 1 0`, white, 1px border, grid of two equal columns. Left column has a right border. Both columns are `padding: 16px 20px`, gap 12.
- Compose panel: `flex: none`, two equal columns, each 104px tall (textarea and output).
- Every flex or grid child that holds scrolling content needs `min-height: 0`.
- Below 1000px the history rail narrows to 260px. Below 780px the incoming columns stack and the compose columns stack.

## Components

- Button: radius 2, weight 600, letter-spacing 0.01em. Small is 32px / 13px / `6px 14px`, medium is 40px / 14px / `9px 20px`. Primary is a navy fill with white text. Secondary is transparent with a 1px navy border and navy text. Quiet (history toggle) is a white fill with a `#cccccc` border and navy 13px text. Hover is `opacity: 0.82`. Disabled is `opacity: 0.45` and `not-allowed`.
- Badge: 12px / 600, `4px 10px`, radius 2, nowrap. Neutral `#eee` / `#333`, navy `#e4e8f1` / `#001964`, warning `#f6ecdd` / `#8a5a1e`.
- Language pair control: 34px, border `#cccccc`, three cells `[From] [⇄] [To]`. The swap cell is cream with hairline side borders.
- Mode control: segmented Auto | Manual, 34px. Active is a navy fill with white text.
- Badges never wrap, so the column header row wraps instead.

## Do

- Keep visible focus. `:focus-visible` is a 2px navy outline, 2px offset.
- Keep the status text short and factual; copy follows the handoff examples.
- Honor `prefers-reduced-motion` by removing the fades.

## Do not

- Do not add shadows, blur, gradients, or translucency. This replaced Acrylic.
- Do not round beyond 2px.
- Do not add a landing page, pricing, or a footer. This is one desk window.
- Do not use Tailwind. The styles live in `src/app.css`.
- Do not restyle with a second visual system.

# Technical specs

Implementation file: `src/app.css`. The window is light only. Dark mode is not part of this system until the owner asks for it.

### CSS

```css
:root {
  color-scheme: light;
  --navy: #001964;
  --navy-50: #f2f4f9;
  --navy-100: #e4e8f1;
  --taupe: #7d6e59;
  --sand: #c8beaa;
  --cream: #f0ebe3;
  --warm-50: #f8f5f0;
  --text: #1a1a1a;
  --text-secondary: #4d4d4d;
  --text-muted: #808080;
  --border: #e0e0e0;
  --border-strong: #cccccc;
  --success: #2e7d52;
  --warning: #c8893b;
  --warning-bg: #f6ecdd;
  --warning-text: #8a5a1e;
  --danger: #a4262c;
  --radius: 2px;
  --font-sans: "Segoe UI", "Segoe UI Variable Text", "Yu Gothic UI", system-ui, -apple-system,
    "Noto Sans", sans-serif;
  --ease: cubic-bezier(0.2, 0, 0.2, 1);
  --fade: 120ms;
}
```

Component rules:

- Header: white, 1px `#e0e0e0` bottom border, no radius, no shadow.
- Panels (incoming, compose): white, 1px `#e0e0e0`, radius 2.
- Text boxes: plain is cream-50 `#f8f5f0` with no border. Outlined is white with a 1px `#e0e0e0` border. Compose output is cream `#f0ebe3`.
- History rows are full-width buttons, `12px 20px`, bottom border, and a 3px left border that is transparent until selected (navy). Source text clamps to 2 lines.
- Tone, keys, and watching live in a `<dialog>` opened from the language pair. They are not a second page.
- `prefers-reduced-motion: reduce` sets all transition durations to 0.

### Checklist

- Text and controls meet WCAG AA on white and on warm-50.
- Focus is visible. The window is usable from the keyboard, including Ctrl+Enter to translate and Ctrl+B to toggle history.
- The page never scrolls. Only panes and the history list scroll.
- The layout holds at 1000×640 and stacks below 780px.
- Styles are plain CSS in `src/app.css`. Tailwind is not used.
