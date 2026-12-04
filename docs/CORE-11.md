# CORE-11 implementation checkpoint

Base `bac0ea1f2ab64b46da88b833e6c12c4115f0e41c`. The overlay builds its arrival summary from every recorded body and its station estimate from service flags and the commander's held data. The objective mission adapter separately caps body IDs, rejects mapping under a biological preference, and checks docking and session age before considering held samples.

Work proceeds through local opportunity selection, scoped provider proposals, event dispatch, shared presentation and fixture verification. Gameplay and Cognitive Core acceptance remain pending. Use the existing Rust 1.100.0 target for focused debug tests. C: had 30.9 GB free before development.
