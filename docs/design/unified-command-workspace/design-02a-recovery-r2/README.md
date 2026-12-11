# DESIGN-02A-R2 Dashboard visual review

The isolated Windows captures use a 1920 × 1080 viewport at one pixel per egui logical point. The working fixture adds an engineer unlock, squadron, and Powerplay affiliation to the existing synthetic Colonia journal. Alpha.14 was rerendered with the same journal, dimensions and scale using the preserved executable.

| Evidence | Native capture |
| --- | --- |
| Dark Dashboard | [First viewport](dark.png) · [Same-page continuation](full-dark.png) |
| Light Dashboard | [First viewport](light.png) · [Same-page continuation](full-light.png) |
| Alpha.14 visibility | [Side-by-side first viewports](visibility-alpha14.jpg) |
| Ship identity | [Krait Phantom](dark.png) · [Caspian Explorer](caspian.png) · [Adder without a matching asset](fallback.png) |

## Visibility and parity

The four primary cards keep the approved asymmetric composition. Their lower edges now align closely at desktop width. The full-width Ask composer remains immediately below them. At the tested viewport, all seven ranks, engineers, squadron, Powerplay values and core holdings are visible on the same first screen as those cards. Alpha.14 gives the commander block a higher position and more vertical space. The new commander block is just below the composer near the bottom edge, where the trailing Powerplay unit can wrap, while the three most recent activity rows are visible. Longer conditional fields, populated carriers or construction depots, and shorter viewports can extend below the fold. This vertical placement is the remaining visibility trade-off for owner disposition.

| Baseline area | Current location and evidence |
| --- | --- |
| Commander | Full identity, credits, game mode and legal state when present, all seven rank values and original progress tooltips. The same strip renders engineers, squadron or applications, and Powerplay. The fixture shows an engineer unlock, squadron and Powerplay affiliation. |
| Ship | Current identity, model and statistics, max jump range, rebuy, value and engineered count. Readiness retains fuel, hull and cargo evidence, precision and freshness text. A missing image leaves the ship facts visible. |
| Location, services and survey | Population, allegiance, government, both economies, security, faction, distance from Sol, station type and services, and scanned/current/potential values are visible in Current location. Body, pads, controlling power, plotted route, current target, biological signals and notable-body data retain their journal-dependent branches. |
| Finance and session | Exact balance, original session formatting, counters, balance change, income and spent values and tooltips. Held cartographics and exobiology estimates are visible in Finance. Chart hover and the same-page observation list retain exact recorded balances. |
| Holdings and activity | Fleet count and value, raw/manufactured/encoded totals, locker and missions are visible. Conditional personal and squadron carrier details, timers and visible depots remain in Holdings. Expanded activity continues on the same Dashboard up to its original 40 rows. |
| Shell | All 22 destinations retain direct shortcuts. Secondary labels are larger and wrap within their existing slots. The P2 fix captures the search navigation keys ahead of the text edit and reveals the highlighted response in both the grouped and Settings/Accounts result rows. |

The [prior reconciliation](../DESIGN-02A_PARITY.md) and source inventories still cover unexercised conditional states.

## Imagery and verification

The [media catalogue](../../../../assets/game-media/README.md) records the official Frontier sources, journal identities, separate noncommercial reuse terms, adaptation and checksums. The Krait Phantom and Caspian Explorer resolve to their own stock-model screenshots. The Adder and the recorded rocky body and station retain text when no verified image is available. Loading is local and each approved raster is decoded once. The permanent imagery directive applies to future surfaces.

The locked Windows Debug build passed. A second incremental build verified the spacing correction identified in the first native pass. The focused egui interaction harness exercised the current sidebar code with a short viewport. Up wrapped from the first result to Accounts, Down wrapped back to Dashboard, a second Up reached Settings, and Enter activated the highlighted Accounts result. Both checks passed and asserted that the highlighted row was within the scroll clip. Full hosted, conditional runtime, and accessibility acceptance remain open.
