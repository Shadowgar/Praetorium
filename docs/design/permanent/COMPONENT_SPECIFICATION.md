# Component specification

Components use stable semantic IDs, shared tokens, width-aware layout and an explicit focus order. Views supply formatted values and actions from existing state. A display component never decides provider permission, gameplay progress or feasibility.

| Component | Contract |
| --- | --- |
| Button and icon button | Primary for one principal action, secondary for alternatives, quiet for contextual actions, danger for destructive confirmation. Use 36–40 logical px controls, 44 where space permits, labeled icon actions and shortcuts in help. Hover raises the surface, press uses inset fill, keyboard focus uses a distinct 2 px ring, disabled shows reason when actionable, pending pairs text with progress and guards repeat submission. |
| Text input, toggle and selector | Persistent label, optional description, example only in placeholder, inline error tied to field, label/status retained after edit. Define explicit Save for secrets, permissions or consequential settings. Preserve existing auto-apply settings where harmless. Focus and validation may coexist. |
| Cards and panels | Title, primary result, units and one next action. Optional source and details below. Only use actionable card affordance when the whole surface opens a destination. Order open/selected/hover/focus separately. Collapse empty supporting areas. |
| Tables and data grids | Stable domain-key rows. Keep identity first, align numbers right, state units in heading, expose sort direction and secondary sort, and preserve selection/filters after refresh. Use a sticky header where viable, virtualized visible rows and a selected-row inspector for wide data. Distinguish unknown, zero and negative. Striping is optional. Use visible focus and alternate detail view when horizontal overflow remains. |
| Charts and comparisons | Title, scope/window, axis units, readable selected value, line/marker differentiation and equivalent table. Fair comparisons share basis and mark ranges. Provide a source disclosure. Record time-zone choice and avoid false precision or implied interpolation. |
| Tabs and segmented controls | Tabs switch durable subviews with stable independent scroll. Segments switch one local mode. Use label plus selected indicator and keyboard arrows on a focused group. Narrow widths use overflow or a labeled selector without resetting tab state. |
| Menus and dropdowns | Anchor to trigger, flip or constrain inside viewport, highlight focused row, cancel with Escape and return focus. Group destructive commands away from common actions. Label checked and disabled items. |
| Dialogs | Action verb in heading, affected entity/Commander, evidence/permission implications and a verb-specific commit button. Focus safe action for consequential changes. Escape dismisses only while safe. Restore trigger focus. Close/retry handling must match existing service guarantees. |
| Search and filters | Labeled editable query, scoped filters, active filter removal, clear all, result count and cancellation where supported. Preserve last usable result with its old scope or invalidate it visibly. Debounce only when connected to an existing worker and keep edits from creating repeated requests. |
| Notifications and alerts | Brief headline, explicit effect and one action. Use inline status for lasting conditions and existing alerts/history for review. Coalesce repeated events, pause dismissal while actionable and give urgent issues an accessible persistent path. |
| Mission steps and progress | Stable ordered steps with Current, Observed complete, Manual confirmation, Blocked or Upcoming. Show observation criteria, timestamps and discrepancies. Numeric progress requires a known denominator. Preserve estimated, aboard and recorded rewards distinctly. |
| Evidence and help | Summary next to the claim, then expand source, observation time, scope, verification, missing inputs and uncertainty. Only show sanitized payload details. Tooltip supplements labels and is reachable by focus. Contextual help uses player language and opens without clearing state. |
| Rich assistant block | Structured paragraphs, lists, links, comparison grid, candidate card, route summary and typed proposed action. Reuse these contracts inside chat. Render unknown or failed blocks as a short readable fallback and preserve copyable text. |

| Result state | Presentation and recovery |
| --- | --- |
| Loading | Keep header and filter state. Reserve stable size for first load. Use quiet inline progress and Stop where supported, with an accessible textual label. |
| Empty | State which scope was searched and offer the relevant next action or reset. A confirmed zero stays a number. |
| Unavailable | Name missing prerequisite or connection and give the viable local path. Avoid silent retries. |
| Stale | Show last-known time beside the affected data, retain readable results, expose Refresh where available and keep stale values out of current feasibility. |
| Error | Keep draft and valid prior data. Show effect, recovery or retry, and details on request. Avoid credentials or raw provider responses. |
| Partial / cancelled | Keep already valid information and mark it partial. Distinguish a user stop from failure and preserve the request for an explicit retry where supported. |
