# Acrylic (Fluent Material)

Visual system for rt-translate. Source: [Acrylic (Fluent Material)](https://designmd.app/library/acrylic-fluent), from the Microsoft Fluent Design System (2017–present). Reference surfaces are Windows 11 flyouts, command bars, and context menus.

The material is a translucent tint plus a faint noise texture. It sits under the interactive controls. Buttons, fields, and badges stay more opaque so they remain readable. The app does not become a marketing page. The same window, languages, shortcut, and history stay as they are.

Defining traits:

- Translucency, blur, and a subtle noise texture.
- The command bar and cards use that material. Controls sit on top of it.
- Mode-aware. The published tokens are light. When the system asks for dark, the same material uses a dark tint.
- Radius scale: 4px, 8px, 12px.

## Colors

- Background `#f3f3f3`
- Surface `rgba(255, 255, 255, 0.65)`
- Surface, strong `rgba(255, 255, 255, 0.85)`
- Border `rgba(0, 0, 0, 0.08)`
- Text `#1b1b1b`
- Muted text `#5c5c5c`
- Primary `#0067c0`, white label
- Accent `#744da9`

Two status colors are not in the catalog. They exist so a failed translation and a quiet live dot stay distinct: danger `#a4262c`, and a ready dot in primary blue.

## Typography

- Display and title: Segoe UI Variable Display, Segoe UI, sans-serif
- Body and controls: Segoe UI Variable, Segoe UI, system-ui, sans-serif
- Labels in caps: 0.75rem, weight 600, letter-spacing 0.06em

## Layout

- The command bar stays at the top. Its menu is a light-dismiss acrylic flyout. The menu switches the window between Working and Config.
- The window fills the viewport. Working and Config scroll inside that frame. Nothing scrolls sideways.
- Working is the desk. On a wide window the copied text and the reply sit side by side and fill the reading area. The compose box stays at the bottom. History scrolls in its own rail.
- Below 1080px the copied text and the reply stack. Below 768px history moves under the conversation and keeps its own scroll.
- Config uses two columns on a wide window and one column below 768px. Languages, direction, tone, the clipboard watch, and API keys stay on that page.
- Page padding is 16px. Cards use 24px on a wide window, and 16px below 768px.
- Source and reply render as paragraphs. A blank line starts a new paragraph. A single line break stays inside the paragraph. The reply uses display type at a reading size.
- Motion is a short entrance: the view, the menu, the reply, and a history reorder. `prefers-reduced-motion` removes those, along with the live-dot pulse and button press.

## Do

- Keep visible focus, hover, and pressed states.
- Honor `prefers-reduced-motion` and `prefers-reduced-transparency`.
- Keep WCAG AA contrast for text and controls.

## Do not

- Do not restyle this app with a second visual system.
- Do not add a landing page, pricing, or a footer. This is one desk window.
- Do not use Tailwind. The styles live in `src/app.css`.

# Technical specs

Implementation file: `src/app.css`. The window follows the system light or dark setting.

### CSS

```css
:root {
  --color-bg: #f3f3f3;
  --color-surface: rgba(255, 255, 255, 0.65);
  --color-surface-strong: rgba(255, 255, 255, 0.85);
  --color-border: rgba(0, 0, 0, 0.08);
  --color-text: #1b1b1b;
  --color-text-muted: #5c5c5c;
  --color-primary: #0067c0;
  --color-primary-hover: #005aa8;
  --color-accent: #744da9;
  --color-danger: #a4262c;
  --radius-sm: 4px;
  --radius-md: 8px;
  --radius-lg: 12px;
  --radius-pill: 999px;
  --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.08);
  --shadow-md: 0 4px 16px rgba(0, 0, 0, 0.10), 0 0 0 1px rgba(0, 0, 0, 0.04);
  --blur-backdrop: 30px;
  --font-sans: "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
  --font-display: "Segoe UI Variable Display", "Segoe UI", sans-serif;
  --acrylic-tint: linear-gradient(180deg, rgba(255, 255, 255, 0.75), rgba(255, 255, 255, 0.45));
  --acrylic-noise: repeating-conic-gradient(rgba(0, 0, 0, 0.015) 0% 0.5%, transparent 0% 1%);
  --acrylic-border: 1px solid rgba(255, 255, 255, 0.5);
  --ease-standard: cubic-bezier(0.8, 0, 0.2, 1);
}
```

Dark mode keeps the same radius, type, blur, primary, and accent. It replaces the light tint:

```css
--color-bg: #1c1c1c;
--color-surface: rgba(32, 32, 32, 0.72);
--color-surface-strong: rgba(44, 44, 44, 0.9);
--color-border: rgba(255, 255, 255, 0.08);
--color-text: #ffffff;
--color-text-muted: #c4c4c4;
--acrylic-tint: linear-gradient(180deg, rgba(255, 255, 255, 0.14), rgba(255, 255, 255, 0.05));
--acrylic-border: 1px solid rgba(255, 255, 255, 0.18);
```

Component rules:

- The header is the command bar: acrylic tint, noise, 30px blur, 12px radius, medium shadow.
- The menu flyout uses that same material, the larger shadow, and dismisses on an outside click or Escape.
- The noise layer tiles at 3px so the conic grain stays fine instead of turning into rays.
- Settings and conversation cards use that same material.
- Primary actions use `#0067c0` with a white label. Hover is `#005aa8`. Pressed scale is 0.98.
- Other buttons use the strong surface, a 1px border, and a small shadow.
- Fields are nearly opaque, 4px radius. Focus is a 3px ring at 25% primary.
- Every control shows a 2px primary outline on `:focus-visible`.
- Pills are 999px badges on the strong surface.
- If backdrop blur is unavailable, or `prefers-reduced-transparency: reduce` is set, the command bar and cards become solid.
- `prefers-reduced-motion: reduce` removes the live-dot pulse, button motion, the view and menu entrance, the reply entrance, and the history reorder.

### Variables

`--bg: #f3f3f3`, `--fg: #1b1b1b`, `--accent: #0067c0`, `--surface: #f3f3f3`, `--radius: 8px`, `--spacing: 16px`, `--font-display: 'Segoe UI Variable Display', 'Segoe UI', sans-serif`, `--font-body: 'Segoe UI Variable', 'Segoe UI', system-ui, sans-serif`

### Checklist

- Text and controls meet WCAG AA on both the light and dark materials.
- Focus is visible. The window is usable from the keyboard.
- Hover and pressed states are predictable.
- The layout stacks below 768px.
- `prefers-reduced-motion` and `prefers-reduced-transparency` are honored.
- Styles are plain CSS in `src/app.css`. Tailwind is not used.
