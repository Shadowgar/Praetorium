# Settings, cockpit overlays and future device profiles

## Settings and account controls

Use a section index beside the settings content. Keep labels, units, applied/saved status and help visible. At narrow widths use a section picker above content and restore the previous section on return. The dedicated Accounts & Sync route retains a direct account-menu, Settings and Journal status entry. Profile remains a commander detail view.

| Section | Controls and boundaries |
| --- | --- |
| Appearance & personalization | System/Dark/Light, Orange default plus Neutral, Violet, Blue, Green, Gold and Rose, sidebar and density where supported. Show preview before choosing. Verify persistence with existing settings contracts before enabling new preferences. |
| Accounts & Sync | Existing Frontier connect/cancel/disconnect, authorized refresh, cache age, consent and available records. Keep signed-out, stale and unavailable distinct. Shared shortcuts open the original workflow. |
| AI providers & models | Existing providers, models, key setup/removal, capability/status and budgets. Keep native readiness legible. Mask secrets and reuse credential storage and actual config validation. |
| Cognitive Core | Existing objective and context controls, permitted local memory status, usage/evidence links. Owner authorization governs any new Core control. |
| Voice & bindings | Existing voice/device and cue settings, preview, key binding conflict and recovery, accessibility keyboard alternatives. |
| HUD & overlays | Existing monitor/window positioning, opacity, click-through, Glare and applicable cockpit controls, visibility and moment preferences. |
| Privacy, permissions & usage | Explicit scoped model and sharing consent, usage and provider restrictions, authorized network or feed flows. Display effective state and explain effects at the point of change. |
| Accessibility | Text scale, visible keyboard focus and reduced motion target. Add capability only once supported by runtime. |
| About & support | Version, support reminders, credits/licenses, existing journal/game/screenshots setup links and native support actions. |

Reuse existing permission, confirmation and protected-operation entry points. Keep remote side effects, credential removal, disabling sharing, upload consent and file writes under existing semantics. Dependent settings explain when disabled. Save failures retain editable input, show effective value and permit retry. See the [light Appearance mockup](design-01s/previews/settings.png).

## Cockpit overlays

Use an opaque-enough neutral/backplate preview with 12-point radii, 14–18-point pad, maximum two lines of secondary detail, optional 6-point progress and a status icon/word. Start with a 320 × 80 logical-point moment or 360 × 104 with a necessary action. Keep one primary instruction. Put long explanations on desktop. Existing event priority, suppression, timers, user-configured opacity, viewport positioning and click-through remain the runtime contract. Apply accent to information/progress and semantic colors to warnings regardless of accent. Respect motion preference, prevent duplicate moment spam and favor critical ship alerts over supplementary cues. Do not steal game focus for passive alerts. Preserve existing click-through and opt-in controls.

The [overlay sheet](design-01s/previews/overlays.png) shows mission guidance, next jump, sampling, mining, combat, ship warning and training. All examples are synthetic. New specialist event sources and training behavior remain gated by their packages. Verify on varied cockpit backgrounds and mixed DPI with existing supported overlay paths during DESIGN-02.

## Shared presentation contract

Desktop, iPad and VR share the Cognitive Core, typed commander evidence, mission lifecycle, semantic status, privacy and explicit confirmation policies, and the reusable color/type/shape tokens. Each view presents the same source scope, freshness, progress and permission semantics. Inactive/disconnected screens distinguish cached observations from current state. Sensitive evidence remains local under the existing policies. Device pairing, revocation, reconnect, consent, transport, frameworks, SDKs and runtime architecture require separate approval and real-device verification under G2-014/G2-015.

### iPad

Minimum 44 × 44 pt controls with 8 pt separation where practical, 16–17 pt body, 12 pt minimum chart labels and one finger-friendly inspection affordance per card. Portrait uses a top bar with a sidebar drawer, a single mission-first scroll and an anchored assistant entry. Landscape can pair a compact rail and mission with a conversation pane. Use platform safe areas. Reserve visual space for the keyboard by raising the composer and preserving visible turn/scroll position, then restore once dismissed. Avoid hover-only controls. Use tap-to-inspect markers and expose numeric detail. Split View or narrow width promotes the single flow. The [concept sheet](design-01s/previews/ipad.png) shows both orientations.

### VR

Use one summonable, repositionable or dismissible information panel with one immediate action, one compact status and optional short transcript. Keep outside the primary flight sightline, allow explicit placement and opacity control, and let critical notices use the existing priority semantics. Use voice-first with an explicit push-to-talk/summon path, visible listening, short readback and confirmation for consequential actions. Provide a controller fallback and explicit dismiss. Prototype an 18° × 10° panel and minimum 0.6° text height at the chosen distance. Confirm legibility, occlusion, comfort and input with a headset before authorizing implementation. Update from events, coalesce telemetry and avoid continuous animation or competing panels. Capture frame time, refresh cost and resubmissions against a measured headset baseline before setting a runtime budget. The [concept sheet](design-01s/previews/vr.png) illustrates placement and listening.
