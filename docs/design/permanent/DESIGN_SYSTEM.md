# Praetorium permanent design system

**DESIGN-01 owner review candidate** · Applies after approval through DESIGN-02. Baseline is 0.1.0-alpha.14 at `fe76f6efac9a2bb06d1cc9a853518498a0929fdc`.

Praetorium is a calm flight desk for making decisions under uncertainty. Its original mark is a two-stroke open compass with a displaced heading point. Deep blue-green surfaces, instrument-green controls, warm paper in light mode and measured numeric typography tie together flight, research and conversation. Reserve star fields and orbital graphics for maps and flight-context illustrations. Use the same visual language across professions.

## Color and surfaces

| Token | Dark | Light | Use |
| --- | --- | --- | --- |
| canvas | #111C22 | #F5F4EE | Main background |
| rail | #0C171C | #EAEDE5 | Navigation and shell |
| surface | #182830 | #FFFFFF | Cards, rows and input surfaces |
| raised | #21343B | #EAF0E9 | Hover and surfaced context |
| hairline | #344951 | #CAD4CC | Decorative separators |
| control border | #70888D | #677B72 | Essential input boundaries |
| text | #EEF4EA | #142923 | Primary copy |
| muted | #A7BDBA | #465E55 | Supporting and numeric labels |
| accent | #A9E7BD | #195A42 | Selected items, links, primary fill and focus |
| on accent | #10251A | #FFFFFF | Primary button label |
| selected | #233F37 | #DCEBE0 | Selection background |
| success | #A9E7BD | #196048 | Verified or connected |
| warning | #F2CC87 | #79500C | Stale, conditional or caution |
| danger | #FFABA2 | #943C32 | Error or destructive action |
| info | #A5D8F6 | #235C7D | Observed informational status |

System, Dark and Light are theme choices. The green accent is the reference default. Offer accent alternatives only from contrast-checked theme pairs, for example dark blue #A5D8F6 on #10251A and light blue #235C7D on #FFFFFF. Recheck selected surfaces, hover, pressed and focus for each pair. Accent changes must leave semantic and chart roles fixed. Compare series with deterministic hue, markers and line styles. Reference series are mint, sky, amber and lilac (#D4B9EF dark, #62468C light). Label risk or uncertainty directly and combine color with words or shape. Draw band bounds for ranges and break lines at missing values.

## Type, spacing and icons

Use the existing bundled Inter family under the SIL Open Font License, with the shipped license and notice intact. Prefer its proportional face for reading and the existing monospace family or verified tabular figures for comparable data. SVG previews use locally available Segoe UI and Consolas for reproducible visual review. Use sentence case. Line lengths target 55–76 characters in responses. Wrap system names at word boundaries, allow selection and copying, and expose the full value when a dense table truncates it.

| Role | Logical size / line height | Weight |
| --- | --- | --- |
| Page title | 36 / 44 | 650–700 |
| Section heading | 21 / 28 | 600–650 |
| Body and chat | 15 / 23 | 400 |
| Dense data | 13 / 19 | 400–600 |
| Metadata | 12 / 17 | 400–600 |
| KPI | 28 / 34 | 650–700 |

Use a 4-point grid with 4, 8, 12, 16, 24, 32 and 48 px steps. Align header, main grid and actions on the same axis. Standard padding is 24 within surfaces and 32 around desktop content. Use 8 px corners on controls, 12 px on panels, 16 px on dialogs and a pill for brief states only. One-pixel hairlines define groups. Raise transient menus and dialogs by one tone with a bounded shadow or outline where egui supports it. Keep page-level cards flat. Avoid stacked shadows, persistent motion and per-frame effects.

Use the existing Phosphor outline family where the icon licenses and glyphs permit. Draw status symbols with consistent 16 or 20 px boxes. Pair unfamiliar icons and every critical state with words. The compass mark is original vector artwork in the mockups. Follow [Accessibility and responsive layout](ACCESSIBILITY_AND_RESPONSIVE.md) and [the component contract](COMPONENT_SPECIFICATION.md).
