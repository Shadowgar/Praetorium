# Accessibility and responsive layout

Use available logical egui points after reserved insets. Widths are design thresholds to validate against font scaling and real content, rather than physical screen pixels.

| Mode | Width | Layout |
| --- | --- | --- |
| Wide | 1280+ | Expanded 224 rail, flexible main, optional 352–400 inspector when main retains 640 points. Clamp inspector while resizing. |
| Standard | 960–1279 | Expanded or collapsed rail by preference, two summary columns when each fits, secondary inspector drawers or switchable views. |
| Compact | 720–959 | 64 px rail with accessible names, single-column reading, optional two compact summary cards if their minimums fit. |
| Narrow | Under 720 | 56 px top context bar and keyboard-reachable destination drawer. One content column, view switcher for split screens. Keep essential actions visible at 480 and inspect behavior below that width. Dense table can use a scoped horizontal scroll or row details. |

Reevaluate fit when font scaling changes. Map controls wrap to a compact toolbar, chart legends wrap below plots, and supporting inspectors become drawers or top-level alternate views. Composer long drafts can scroll internally, leaving history reachable even at low window height. Focus order follows shell → header actions → tabs/filters → content → inspector or composer, with a shortcut to main content. Store focus when opening dialogs/drawers, restore it on close, and ensure any currently focused control scrolls into view. Use a visible 2 point focus ring with an offset when surfaces are similar. Every icon-only control has an accessible name. Test keyboard access through custom-painted navigation, table row actions, overlay settings, map alternative controls, composer, menus and dialogs.

Target WCAG AA where applicable. Use 4.5:1 for normal text and 3:1 for large text and meaningful visual boundaries, focus or selected indicators. Include explicit labels and non-color status distinctions. Measure final foreground/background pairs in every state, including disabled-legibility targets, and composited overlays over dark and bright gameplay. Use app zoom, OS DPI and monitor change events through existing egui paths; avoid mixing physical and logical coordinates. Inspect 100%, 125%, 150% and 200% Windows scaling and representative mixed-DPI monitor moves. At higher scales inspect dense row labels, sortable headers and large values before hiding any data. Supply chart data and route descriptions in text. Use reduced motion when available and preserve equivalent feedback via words.

Verify screen-reader names and announcement behavior on a supported Windows setup. Custom paint, canvases and virtualized rows need explicit accessibility work and an equivalent textual path. Record gaps and owner disposition. SVG previews demonstrate layout and contrast choices only.
