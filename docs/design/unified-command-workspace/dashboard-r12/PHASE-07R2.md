# Phase 07R2 · Targeted review

[Draft PR #69](https://github.com/Shadowgar/Praetorium/pull/69) · Starting head `6cb7f4682511d317f9a9d72f4a2414842b67f760` · Implementation `8ce89c5d97c07ad8401b659330e3e664b1e8df81`

Independent review passed. The owner explicitly approved Phase 07R2 visually at `9ddac3df323a198c970601b2141acf30d2d81edd`. This closes the Phase 07 visual gate only. The [07R inventory](PHASE-07R.md) still applies outside these corrections. [R1–R9](RECOVERY.md) remain open.

## Isolated Windows checks

The comparisons pair the approved HTML on the left with native egui on the right, first the card and then Full view. Reused the same 07R reference captures and dark 1440 × 760 logical viewport at 125%. The primary captures use the three interactive launchers. Expanded captures use the isolated preview driver. The two supplemental crops use taller native windows to expose content below the fold.

- [04 Biological collection](phase-07r2/sample.jpg) · First collected Tussock Capillum on 3 B. On 2 A the replay then completed Stratum Tectonicas and recorded two Bacterium samples. The card shows one local completion and two records held overall. The Tussock detection on 2 A remains unknown. [All unsold holdings](phase-07r2/sample-evidence.png) retain both records with their system address and distinct body IDs. Local completions count matching unsold records only. The view cannot establish a historical total after sales.
- [05 Cargo and market decision](phase-07r2/trade.jpg) · 9 t total. Gold has 6 t carried and 8 t demand. Silver has 3 t carried and 2 t demand. Each marker uses the row quantity on the shared 0–8 t scale. The same local buyer covers gold fully and silver partially. R9 still limits remote comparisons.
- [09 Research coverage](phase-07r2/degraded.jpg) · Exobiology, Exploration, Trading and Mining follow the reference order. A matching system can supply bodies with biological signals, scanned bodies and bodies with mining locations. A matched station can supply a local market snapshot. These are recorded observations only. All four remain unknown in the degraded replay. No evidence supports asserting a blocked discovery request, suspended ranking or live readiness. [Source diagnostics](phase-07r2/degraded-evidence.png) retain journal, cockpit, route, Frontier and feed details.

## Scope and verification

Locked development build passed. All three tests in `records::instruments::targeted_review` passed. They also cover matching body IDs across systems, an unknown address, an absent chain and a recorded local market. Only 04, 05 and 09 were recaptured. Six unchanged comparisons in the local index are from 07R. Live gameplay and provider responses were outside this check.

Only the Sampling evidence labels in `facts::intelligence` and the three presentations, expanded evidence and tests in `records/instruments.rs` changed. No change to sampling, journal processing, valuation, market logic, providers, objectives or persistence.

Windows development executable SHA-256 `C64E3957B69564821212C1F62BFCAC58AF13021E312C39EA2C02DEAFE7566C0D`
