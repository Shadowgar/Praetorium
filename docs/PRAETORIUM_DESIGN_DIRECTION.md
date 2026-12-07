# Praetorium design direction — ChatGPT-inspired command environment

**General visual direction approved; design exploration paused, 2026-12-07.** No mockup, exact tokens or permanent implementation approved. Alpha.13 is accepted for current functionality only. Upstream reconciliation and the requirement audit precede permanent design work.

## The reference

Use the contemporary ChatGPT desktop/web experience as the primary visual and interaction benchmark across the whole application: typography, text hierarchy, colors, neutral surfaces, spacing, geometry, navigation, controls, icons, conversation, tables, feedback, animation and overall polish. The goal is a familiar, calm, coherent experience adapted to Elite Dangerous, not a reproduction of ChatGPT branding or a generic game-themed dashboard. Praetorium retains its own name, identity, functionality and independent status.

This target supersedes the inherited Elite Nexus styling as the future visual objective; [DESIGN.md](DESIGN.md) remains the current implementation reference until the permanent design system is approved and migrated. No piecemeal restyling of the acceptance build.

## Deferred chat-window requirement

The owner explicitly wants the chat window itself to look and behave as closely as practicable to ChatGPT, while Praetorium retains an independent overall identity. Current response formatting is not acceptable as a final design. Study readable structured Markdown, paragraphs, headings, tables, lists, conversational phrasing, streaming where supported, composer, message actions, history, keyboard and scroll behavior, and interactive gameplay results. These are design candidates, not implemented capabilities or a commitment to every ChatGPT feature. Verify rights and use original components; retain evidence, native dispatch, privacy, budgets and commander approvals. Selectable accent colors are a requested application preference, with separate semantic status colors. No permanent design work until the owner resumes it.

## System-wide visual contract

| Area | Target |
| --- | --- |
| Typography | Match the reference's readable modern sans-serif character, weights, scale, line height, paragraph rhythm and tabular numeric behavior. Verify actual desktop font usage before selection; use a licensed redistributable font with similar metrics if necessary. No guessed font identity. |
| Color | Reference-matched neutral light and dark palettes, restrained accent, clear hover/selection/focus states, high-contrast text; semantic colors reserved for meaningful gameplay statuses. Default to the user's theme preference; preserve system theme support. |
| Shell | Familiar collapsible navigation rail/sidebar, grouped destinations, quiet header and compact account/settings controls. Adapt to gameplay information architecture rather than copying ChatGPT's chat history navigation literally. |
| Content | Strong readable hierarchy, generous but efficient spacing, meaningful alignment; minimize filled boxes, decorative borders, colored headings and redundant labels. No large empty cards or walls of diagnostic text. |
| Components | Shared buttons, icon buttons, menus, tabs, fields, composer, toggles, badges, tables, progress bars, dialogs, toasts, tooltips, skeletons and empty/error states, with consistent density, corner radii and interaction states. |
| Conversation | Persistent mission-aware conversation within Objectives; resizable/collapsible pane, independently scrolling transcript and mission content, anchored composer, streaming/cancel, copy, evidence disclosure, clear provider/model state; same assistant as Ask. |
| Gameplay | Prioritize current action, mission progress, remaining species, estimated/held/redeemed credits, risk and readiness. Use compact sortable comparisons and optional evidence details. Make system/body names copyable. |
| Responsiveness | Preserve useful layout at desktop widths, high DPI, small windows and future tablet/VR surfaces; wrap labels and badges, avoid clipping, handle long names and numbers. Simplify overlay rather than reproducing full desktop UI. |
| Accessibility | Keyboard navigation, visible focus, readable scaling, contrast at least WCAG AA where applicable, labels with icons/status colors, reduced-motion support and predictable scroll. |

## Before implementation

1. Capture a dated reference set from the ordinary ChatGPT desktop/web UI in light and dark modes; use synthetic conversations and redact personal details. Inventory actual observed font family, sizes, weights, line heights, hex colors, spacing, radii, icons and state behavior. Document viewport, DPI, theme and provenance. Separate measured observations from approximations and design choices.
2. Verify font/icon/asset licenses and redistribution rights. OpenAI Sans is an OpenAI brand typeface, but that does not establish that it is the desktop UI font or that Praetorium may bundle it. Use an appropriately licensed alternative (such as the existing Inter family, if its rights and metrics are verified) when exact assets are unavailable. Do not copy proprietary CSS, code, fonts, icons, logos or other protected assets without authorization. Use original Praetorium branding and independently implemented components. Reference: [OpenAI brand guidelines](https://openai.com/brand/).
3. Deliver an owner-reviewable token sheet, app shell, component/state library, and representative mockups (Objectives with chat, Ask, Dashboard, Exobiology, Exploration, Market, Mining, Fleet, Navigation, Accounts & Sync, Settings, overlay). Include loading, offline, error, empty, collecting, redemption, completed and narrow-window states. Obtain owner approval before significant UI coding.
4. Implement one shared design system in the existing native Rust/egui architecture where practical, reusing shared theme/widgets and avoiding duplicate UI frameworks. Any framework change needs separate justification and approval. Migrate existing pages and specialist features consistently; no isolated custom page themes.
5. Validate screenshots at representative widths, light/dark, and DPI against the approved references and mockups. Check keyboard interaction, truncation, contrast, layout stability, copyable data, progress accuracy and unchanged workflows. Do not approve a feature's UI on compilation alone.

## Acceptance boundary

All existing functionality, original 181 requirements and P01–P12 ordering remain intact. The general visual direction is approved; exact tokens, assets, mockups and code are not yet approved or measured. Permanent design work follows current gameplay acceptance, integration, upstream reconciliation and requirement audit as recorded in the project roadmap. Basic embedded conversation may be scoped separately before the full visual migration. See [planned AI conversation and providers](PLANNED_AI_CONVERSATION_AND_PROVIDERS.md).

Praetorium is independent; reference to ChatGPT describes design inspiration, not a partnership, endorsement, shared branding or access to ChatGPT's private implementation.
