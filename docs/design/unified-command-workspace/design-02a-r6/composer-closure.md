# Shared composer · isolated P2 regression

For [independent thread resolution](https://github.com/Shadowgar/Praetorium/pull/60#discussion_r4899174031) on 52201a4dc0a87335db7d160c43204fb742616cea. Append the test below to `crates/nexus-app/src/pages/ask.rs` in a disposable checkout. Run `tools/dev/Dev.ps1 Test -Filter closure_expanded_multiline_actions`. Only the temporary test was added. The Release used the clean commit.

One test passed, 24 cases, 0.54 s. Both shared conversation modes at 300 × 260, 360 × 280, 420 × 320 and 600 × 350 logical points with a five-line planning draft. All three labels fit the viewport and active clip. Pointer clicks returned the unchanged draft with the expected standard or expanded flag, or stopped the synthetic pending exchange. No dispatch, credentials, paid requests or tool calls. This exercises egui content panes, not native display transitions.

```rust

#[test]
fn closure_expanded_multiline_actions() {
    use egui::{Event, Modifiers, Rect, pos2, vec2};
    let draft = "Compare mining and exobiology near Colonia\nInclude travel time\nUse my current ship\nBudget one hour\nCompare expected income";
    assert!(TaskClass::classify(draft) == TaskClass::Planning);
    for (width, height) in [(300., 260.), (360., 280.), (420., 320.), (600., 350.)] {
        for embedded in [false, true] {
            for target in ["Send", "Send with expanded budget (may cost more)", "Stop"] {
                let ctx = egui::Context::default();
                crate::theme::install(&ctx);
                let media = crate::game_media::Catalogue::load(&ctx);
                let mut svc = if target == "Stop" { AssistantService::demo() } else { AssistantService::default() };
                let mut st = AskUi::default();
                st.input = draft.into();
                let bounds = Rect::from_min_size(pos2(0., 0.), vec2(width, height));
                let mut pos = bounds.center();
                let mut sent = None;
                for step in 0..5 {
                    let mut events = vec![];
                    if step >= 2 { events.push(Event::PointerMoved(pos)); }
                    if step >= 3 {
                        events.push(Event::PointerButton { pos, button: egui::PointerButton::Primary,
                            pressed: step == 3, modifiers: Modifiers::NONE });
                    }
                    let mut out = ctx.run_ui(egui::RawInput { events, screen_rect: Some(bounds), ..Default::default() }, |ui| {
                        if let AskAction::Ask { question, allow_expanded } = conversation(
                            ui, &mut svc, &mut st, true, false, embedded.then_some("Survey"), &media,
                        ) {
                            assert_eq!(question, draft);
                            sent = Some(allow_expanded);
                        }
                    });
                    out.textures_delta.clear();
                    if step == 1 {
                        let label = out.shapes.iter().find_map(|shape| {
                            if let egui::Shape::Text(t) = &shape.shape && t.galley.text() == target {
                                let rect = Rect::from_min_size(t.pos, t.galley.size());
                                assert!(bounds.contains_rect(rect) && shape.clip_rect.contains_rect(rect),
                                    "{width} {target} {rect:?} clip {:?}", shape.clip_rect);
                                Some(rect)
                            } else { None }
                        }).unwrap_or_else(|| panic!("{width} missing {target}"));
                        pos = label.center();
                    }
                }
                if target == "Stop" {
                    assert!(!svc.busy() && svc.exchanges.last().unwrap().stopped && sent.is_none());
                } else {
                    assert_eq!(sent, Some(target != "Send"));
                }
                assert_eq!(svc.session_usage(), (0, 0));
            }
        }
    }
}

```
