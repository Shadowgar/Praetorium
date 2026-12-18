# Interactive Objective review

Open a launcher in `D:\PraetoriumTest\R12-06\candidate\`. Start with **Objective-Proposed.cmd** to compare candidates. These launchers start the Windows Dashboard and stay open until you close the window. Each run creates a fresh profile in `objective-profiles`. The journal inputs live in `objective-journals` beside the executable. No live game or provider connection is required.

| Launcher | What to check |
|---|---|
| Objective-None.cmd | Wait for the empty profile to finish loading. Inspect the no-objective state. Create opens the normal editor in this disposable profile. |
| Objective-Active.cmd | Check the running goal, first unchecked task, progress and lack of an accepted mission. |
| Objective-Proposed.cmd | Choose Compare candidates. Select Colonia 2, then Colonia 1. Check the selected name, estimate, evidence and reasons. The proposal stays unaccepted. |
| Objective-Accepted.cmd | Inspect the accepted mapping mission, pending milestone and separate outcome accounting. |
| Objective-Blocked.cmd | Check retained mission evidence during lost journal coverage. Inspect Connections and return to the Dashboard. |
| Objective-Paused.cmd | Inspect the saved paused goal, frozen balance and status change in Lifecycle. Tracking stays inactive. |
| Objective-Completed.cmd | Check the completed 100,000,000 Cr balance goal, frozen observation and history. Completion does not establish a mission payout. |

Open **Objective details** on a populated card. Try the five tabs, expand and restore, Watch and Back to details, then Escape. **Review in Objectives** opens the same fixture in the native read-only Objectives view. Use **Back to Dashboard** to return. For ordinary workspace navigation, use Dashboard in the sidebar.

Populated records exist only in memory. No fixture registers a mission with the objective service, enables acceptance or requires writing to a real commander profile. The replay does not simulate live event progression, provider calls or settlement. Close the window and relaunch to start over. Each run leaves its own local test settings and logs.

The older Review.cmd, Travel.cmd and Trade.cmd launch ordinary isolated replay. Use the named Objective launchers above for conditional states. To reinstall the seven launchers into the Phase 06 test tree, run Install.ps1 from the repository's objective-review directory with the existing synthetic fixtures and development executable in place.
