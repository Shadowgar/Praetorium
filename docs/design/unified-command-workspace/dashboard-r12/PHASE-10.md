# Phase 10 · Ask Praetorium

[Draft PR #69](https://github.com/Shadowgar/Praetorium/pull/69) · Owner approved Phase 10R. [09R approval and confirmed R4 investigation](PHASE-09.md) retained. The combined presentation checkpoint does not grant Phase 10 acceptance.

## Phase 10R · Independent review corrections

The owner explicitly approved Phase 10R at `851d80885f7f33229b7a0c2f8f3c64e9406b2fb2`. [Phase 11](PHASE-11.md) follows for composition only. Baseline cc5b4337c992fc9d8337f68c78cc134dc501f149. The earlier Phase 10 evidence below is preserved.

- **Full Ask** — [Comparison 10](phase-10r/10.jpg). Removed the oversized 40-point title on Ask only. The R12 panel combines a 17-point title, shared conversation and provider status, existing controls and right-aligned Dashboard return. The independent transcript retains the 804-point centered text column with the common bottom composer. The previous heading and separate control rows displaced the transcript.
- **Draft protection** — [Stopped turn with a different unsent draft](phase-10r/15.jpg). Edit last question and retry offers Keep draft and Replace draft when the text differs, including whitespace. Empty or identical input needs no confirmation. Replacement only loads text. Dashboard starters require an empty draft. Suggestions and follow-ups dispatch their own questions without assigning to the shared input. Existing submit and scope reset semantics remain unchanged.
- **Context** — [Dashboard 04](phase-10r/04.jpg) and [Full Ask 14](phase-10r/14.jpg). Both plus controls open Inspect context with a common heading, record values and attachment limitation. General Ask shows system, objective, route and ship for inspection only. It offers capabilities separately and discloses text-only restrictions when applicable. Dashboard retains its existing scope choices, Activity and Watch inspection. No per-message record attachment or new objective target.

**Remaining visual differences** — Full Ask keeps the shared workspace toolbar, which owns service, usage, appearance and overlay actions. The HTML Dashboard layout and Watch strip are not available from that toolbar. Native model controls, copy and usage disclosure, text metrics and read-only record cards differ from the prototype. The native retry fixture has no HTML counterpart.

**Evidence** — Reused the approved 04 and 10 reference captures, rendered 14 from the same HTML, and inspected the affected Windows captures at 1440 × 760 logical, dark, 125%. Two focused egui tests passed with 656 filtered out. ask10_shared_interactions checks a pasted Dashboard draft, context dismissal, pending navigation, Stop, retry cancellation and return. ask10r_retry_and_general_scope checks capability access, a read-only objective, empty, nonempty and whitespace drafts, explicit replacement and no submission. The final Ask breadcrumb spacing and isolated sample initialization were checked in the incremental Windows build. Dashboard 04 was captured before the Ask-only toolbar adjustment. The prior Dashboard context rendering was unaffected. No live AI requests, new dependencies, routing or provider changes. Phase 06 gameplay and R1–R9 including R4 remain open. That review checkpoint is superseded by the approval above.

~~~
Implementation 5bbf27b2e84b3c487ae7820cbb13a4872fcb51ef
Praetorium.exe SHA-256 0542D7B898FBAE0FA5CC1637A54965F2A3FD4D6BEE195740EB33EEC25603DC73
~~~

## Prior Phase 10 checkpoint

Implementation 427fedf723e7472d7f072828842f2907ac2e1b58
Windows executable SHA-256 4A96417011D5C0ECF0EBB2C0034895C7FE85EC0165A0D4CBCA46B6F7BF38BD09

## Comparison

The [approved R12 HTML](praetorium_dashboard_review12.html) and [DASH-10 requirements](README.md) govern. Each pair shows Chrome left and native Windows egui right in dark theme at 1440 × 760 logical, 125% (1800 × 950 per client). The HTML capture excludes its 40 px review strip. Native data is isolated journal replay. Scripted examples describe fixtures only. Artwork, instruments and data outside Ask are not new acceptance claims.

- [01 Empty composer](phase-10/01.jpg)
- [02 Single line](phase-10/02.jpg)
- [03 Multiline scroll](phase-10/03.jpg)
- [04 Context records](phase-10/04.jpg)
- [05 Current scope - no attachments](phase-10/05.jpg)
- [06 Voice options](phase-10/06.jpg)
- [07 Empty conversation](phase-10/07.jpg)
- [08 Conversation](phase-10/08.jpg)
- [09 Evidence and links](phase-10/09.jpg)
- [10 Full Ask](phase-10/10.jpg)
- [11 Pending and Stop](phase-10/11.jpg)
- [12 Unavailable model](phase-10/12.jpg)
- [13 Immediate Watch](phase-10/13.jpg)

- **Matched** — 01–03 bottom placement, 62 px resting height and 117 px maximum, 29 px controls, input order, disabled and enabled send. 07–09 and 13 center column, visible Watch, separate transcript scrolling, right-aligned question, left response, evidence and workspace access. 10 shares draft, exchange list, composer and Stop. 11–12 exercise native pending and failure handling. The HTML has no equivalent states, so those left images show the empty column for placement only.
- **Remaining visual deviation** — Font metrics, native scrolling, hover and focus strokes, disclosure, copy and usage controls differ. The native context and voice dialogs keep Watch, window controls and settings access. Full Ask retains its application shell, provider toolbar, capabilities and explicit expanded-budget action. The replay lacks an active objective. Response text, historical evidence and links depend on available records.
- **Blocked by unavailable structured data** — Existing exchanges expose mission text, native evidence, tool names, usage and response blocks when available. There is no universal historical system, ship, planet and objective snapshot. The thread reads stored turn fields only. Current records appear in the composer and inspection panel, never as evidence for a prior answer.
- **Deferred functional dependency** — In 05 HTML selects a record. Native shows the available live scope only. Dashboard Ask carries a question string. The app resolves General or active objective at send time. Full Ask submits to General. Neither carries selected record IDs or immutable per-message snapshots. No attachment chips or success claims. Dictation is unavailable. Speech output and VoiceAttack remain separate. PocketTTS direction unchanged.
- **Unverified** — Live model behavior, real IME hardware, audio playback, production gameplay, all scale factors and long-running scroll retention across changing telemetry. No paid or external model calls.

## Verification and boundaries

All 10 focused native tests passed (647 unrelated tests filtered out). The suite covers keyboard traversal, clicking, text entry and paste, Shift+Enter, whitespace rejection, IME preedit and commit, duplicate Enter events, busy state, expansion, disclosure, context opening and Escape, thread visibility, shared draft and pending exchange navigation, Stop dispatch, Watch interactions, and isolated provider rejection. The input harness dispatches rendered egui events and observes actions without calling a provider. Review launchers are separate from those tests.

The executable and approved HTML matched the build and repository copies. All 13 launcher configurations and image pairs were checked. Both unconfigured startup checks exited. The review build uses Rust 1.100.0, locked nexus-app development profile, with PRAETORIUM_REVIEW_ONLY=1 at compile time. It exits without --isolated and a supplied profile. Numbered launchers set dedicated homes, muted replay and synthetic examples. The existing isolated model gate blocks provider connections. Fixture creation requires a debug isolated run and the designated synthetic commander. The shared draft follows the existing Ask UI and its scope resets. The Dashboard and Full Ask still dispatch through their original targets. No changes to request generation, provider configuration, credentials, authorization, budget, conversation storage, gameplay, instrumentation, audio or alert logic.

[Recovery holds](RECOVERY.md) remain open, including R4 destination alert admission and Phase 06 gameplay. No stabilization, Phase 11 work, merge, release or production replacement.
