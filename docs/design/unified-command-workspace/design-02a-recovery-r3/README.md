# Ask and Objectives native review

These isolated Windows captures use the synthetic Mara Voss Colonia journal and
objective profile from the accepted Dashboard evidence. The profile exposes one
commander-reported survey objective and an independent redirected courier
mission. The numbers on the Objectives overview derive from that fixture and
are commander reports. Ask uses real native dispatch for the credit balance,
system and mission-step questions. Pending and cancelled use an isolated
request channel and the application Stop transition.

| State | Native capture | Approved reference beside native |
| --- | --- | --- |
| Ask, empty session | [PNG](ask-empty.png) | [Ask reference](../design-01s/previews/ask.png) |
| Ask, recorded balance and native chart | [PNG](ask-rich.png) | [Comparison](compare-ask.jpg) |
| Ask, pending | [PNG](ask-pending.png) | [Comparison](compare-pending.jpg) |
| Ask, cancelled and editable retry | [PNG](ask-cancelled.png) | [Comparison](compare-cancelled.jpg) |
| Objectives, active survey and shared conversation | [PNG](objectives.png) | [Comparison](compare-objectives.jpg) |
| Objectives, reward evidence and tracked courier | [PNG](objectives-rewards.png) | [Objectives reference](../design-01s/previews/objectives.png) |
| Objectives, narrow Mission view | [PNG](narrow-objectives.png) | [Comparison](compare-narrow.jpg) |
| Objectives, light appearance | [PNG](objectives-light.png) | [Objectives reference](../design-01s/previews/objectives.png) |

The captures use the app screenshot path with the existing isolated Colonia
profile and Dark or Light appearance. R3 tabs are `r3-rich`, `r3-pending`,
`r3-cancelled`, `r3-mission` and `r3-rewards`. The comparison fixtures use
1920×1080 for the wide pages, 900×930 for narrow Objectives and 1410×770 for
the request states. The cancelled and pending comparisons show the approved
state sheet beside the relevant native screen.

## Contract and visual differences

- The Ask comparison depicts a supported journal credit response. The approved
  example combines mission guidance, candidate comparison and balance history
  in one turn. Hosted replies currently return text and tool names. The native
  typed projections are populated only where a native answer carries matching
  evidence. They cover balance samples, fleet identities, current docked
  station, a mission recommendation or reward, recorded analyses and eligible
  alternatives.
- The Objectives fixture shows the commander checklist. The journal-driven
  timeline derives from accepted mission records. Blocked and recovered
  accepted missions, and matched and ambiguous sale variants, still need
  representative visual captures. The test fixture has no matched sale and
  shows the unknown attributed payout.
- Ship imagery uses the game-media catalogue when identity matches. The station
  and analysis cards use accurate labels and journal times. Streaming awaits a
  provider event contract. Session history lives in memory.
- The accepted native shell includes more status and navigation controls than
  the approved static compositions. Objectives also displays the existing
  selector, creation and progress reporting controls.

See the [changed-item reconciliation](../DESIGN-02A_PARITY.md#design-02a-r3-changed-item-reconciliation).
Owner visual acceptance and exact-head technical and runtime gates are pending.
