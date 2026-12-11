# Conversation design

Ask and Objectives use one conversation state and renderer. Ask opens a centered reading column of about 720–780 logical px, with session context in the header and an anchored composer. Objectives pairs the mission step list and reward evidence with a resizable conversation panel. Below the split threshold, Conversation becomes a switchable view with a persistent short mission summary. Switching surfaces preserves the session transcript, draft, pending response, relevant mission and scroll anchor. Existing transcript is session-scoped. Saved objectives and mission progress restore independently.

## Message and composer anatomy

Group user messages in a bounded, right-aligned tinted block with author available to assistive technology. Assistant replies sit on the reading surface with a small Praetorium mark, verb-first summary, readable paragraphs and selective headings. Use 8 px within a block, 16–20 px between blocks and 24–32 px between turns. Tables and comparison cards can fill the reading column. At narrow widths show equivalent stacked rows. Dates, estimates and context scope sit alongside the claim and expandable evidence names source, time, limits and missing coverage. Prior replies retain their original evidence scope.

Provide copy message and copy structured values, with a brief acknowledgment. Keep actions reachable by keyboard and touch even without hover. Sanitize links and rich content, confirm external navigation under the existing policy, and render unsupported Markdown as text. The composer has a persistent descriptive label, multiline draft, context badge and Send or Stop. Enter sends when the editor is ready, Shift+Enter inserts a line break, and IME composition must finish before submission. Retain input after a send error and preserve copy/selection behavior. When opening chat from the mission, keep focus on the trigger until the user chooses the editor or uses the command shortcut.

## Activity, failures and scroll

Use accurate public activity summaries such as “Checking recent market quotes,” then “3 quotes checked · 1 unavailable” where existing events support them. Avoid fabricated stage estimates or hidden reasoning. Native and hosted paths share appearance with accurate exposure of provider and usage. Streaming can render incrementally when the current service emits usable data. Otherwise show a stable pending line. Stop is always reachable during cancellable work. Preserve useful partial results and label cancelled, failed or insufficient responses. Retry explicitly, under the same consent rules.

Attach auto-follow only when the reader is near the bottom or sends a message. Store a turn ID and intra-turn offset when reading history. New content, regrouping, evidence expansion or pane resize must not steal focus. Offer a “Jump to latest” control if content arrives elsewhere. On resize preserve the nearest visible turn/offset, allowing text to wrap. Bound render work for long sessions and check text selection across wrapped blocks.

## Discussion, plans and actions

Display whether the user is discussing a live or inactive mission. An analytical question belongs in conversation with evidence and options. A new objective or material plan change uses a visually separate proposal with intent, scope, feasibility, consequences and an explicit review and approval path. Never advance a mission from a suggestion. A proposal expires on changed inputs or scope and must be reviewed again where existing logic requires it. Keep journal-confirmed progress, commander confirmation and estimates legible.

The visual examples are target presentations using illustrative content. DESIGN-02 uses current capabilities and the existing approval boundary. Classification adequacy, including the alpha.14 income-comparison issue, belongs to the later targeted Cognitive Core correction. Existing permissions, budgets, native fallback, provider restrictions and session boundaries apply throughout. See [provider status and restrictions](../../PLANNED_AI_CONVERSATION_AND_PROVIDERS.md).
