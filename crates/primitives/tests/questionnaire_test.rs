#![cfg(all(not(target_arch = "wasm32"), feature = "native"))]
#![allow(non_snake_case)]

use blitz_dom::Document;
use blitz_test_harness::Harness;
use blitz_traits::SmolStr;
use blitz_traits::events::{BlitzKeyEvent, KeyState, UiEvent, UiEventData};
use dioxus::prelude::keyboard_types::{Code, Key, Location, Modifiers, NamedKey};
use dioxus::prelude::*;
use dioxus_native_dom::DioxusDocument;
use shadcn_dioxus_primitives::questionnaire::{
    QuestionnaireChoice, QuestionnaireChoiceInput, QuestionnaireChoiceLabel,
    QuestionnaireChoiceShortcut, QuestionnaireChoices, QuestionnaireDescription,
    QuestionnaireError, QuestionnaireInput, QuestionnaireItem, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireProgress, QuestionnaireRoot, QuestionnaireShortcutMode,
    QuestionnaireSubmit, QuestionnaireSubmitData, QuestionnaireTitle, use_questionnaire,
};

const TEST_CSS: &str = r#"
button { min-width: 40px; min-height: 32px; padding: 4px 12px; }
fieldset { border: 0; padding: 8px; }
label { display: flex; min-height: 36px; padding: 4px 8px; }
input { min-width: 16px; min-height: 16px; }
"#;

fn mount_native(app: fn() -> Element) -> Harness<DioxusDocument> {
    let mut opts = blitz_test_harness::HarnessOptions::default();
    opts.width = 1024;
    opts.height = 768;
    let mut doc = DioxusDocument::new(
        VirtualDom::new(app),
        blitz_dom::DocumentConfig {
            viewport: Some(blitz_traits::shell::Viewport::new(
                opts.width,
                opts.height,
                opts.scale,
                opts.color_scheme,
            )),
            base_url: opts.base_url,
            net_provider: opts.net_provider,
            ..Default::default()
        },
    );
    let native_doc = oxidase::dom::Document::from_base(doc.inner.clone());
    native_doc.attach_engine_bridges();
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let doc_for_vdom = native_doc;
    doc.vdom.in_scope(dioxus::core::ScopeId::ROOT, move || {
        provide_context(doc_for_vdom);
    });
    doc.initial_build();
    let mut harness = Harness::wrap(doc);
    drain_polls(&mut harness);
    harness
}

fn drain_polls(harness: &mut Harness<DioxusDocument>) {
    for _ in 0..4 {
        if !harness.doc.poll(None) {
            break;
        }
    }
    let time = harness.time();
    let mut doc = harness.doc.inner_mut();
    let ts = (doc.time_origin() + std::time::Duration::from_secs_f64(time.max(0.0)))
        .max(doc.frame_time());
    doc.resolve_frame(ts);
}

fn advance_frame(harness: &mut Harness<DioxusDocument>, dt_seconds: f64) {
    let native_doc = oxidase::dom::Document::from_base(harness.doc.inner.clone());
    oxidase::dom::Document::set_current(Some(native_doc.clone()));
    let next_time = harness.time() + dt_seconds;
    native_doc.resolve(next_time);
    harness.tick(dt_seconds);
    harness.doc.flush_animation_events();
    oxidase::frame::tick(std::time::Duration::from_secs_f64(dt_seconds));
    harness.pump();
    drain_polls(harness);
}

fn click_selector(harness: &mut Harness<DioxusDocument>, selector: &str) {
    let node_id = harness
        .doc
        .inner()
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    let (cx, cy) = {
        let doc = harness.doc.inner();
        let node = doc.get_node(node_id).expect("node exists");
        let rect = node.final_layout();
        let abs = node.absolute_position(0.0, 0.0);
        (abs.x + rect.size.width * 0.5, abs.y + rect.size.height * 0.5)
    };
    harness.dispatch(UiEvent::untimed(UiEventData::PointerDown(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    harness.dispatch(UiEvent::untimed(UiEventData::PointerUp(
        blitz_test_harness::mouse_pointer_event(cx, cy),
    )));
    drain_polls(harness);
    advance_frame(harness, 0.016);
}

fn focus_selector(harness: &mut Harness<DioxusDocument>, selector: &str) {
    let node_id = harness
        .doc
        .inner()
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    harness.doc.inner_mut().set_focus_to(node_id);
    advance_frame(harness, 0.016);
}

fn send_key_with_modifiers(
    harness: &mut Harness<DioxusDocument>,
    key: Key,
    code: Code,
    modifiers: Modifiers,
) {
    let text = match &key {
        Key::Character(t) => Some(SmolStr::new(t)),
        _ => None,
    };
    let down_event = BlitzKeyEvent {
        key: key.clone(),
        code,
        modifiers,
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state: KeyState::Pressed,
        text,
    };
    let up_event = BlitzKeyEvent {
        key,
        code,
        modifiers,
        location: Location::Standard,
        is_auto_repeating: false,
        is_composing: false,
        state: KeyState::Released,
        text: None,
    };
    harness.dispatch(UiEvent::untimed(UiEventData::KeyDown(down_event)));
    harness.dispatch(UiEvent::untimed(UiEventData::KeyUp(up_event)));
    drain_polls(harness);
    advance_frame(harness, 0.016);
}

fn attr_of(harness: &Harness<DioxusDocument>, selector: &str, attr: &str) -> Option<String> {
    let node_id = harness
        .doc
        .inner()
        .query_selector(selector)
        .expect("valid selector")
        .unwrap_or_else(|| panic!("expected node matching `{selector}`"));
    let doc = harness.doc.inner();
    doc.get_node(node_id)
        .expect("node exists")
        .element_data()
        .expect("element data")
        .attr(blitz_dom::LocalName::from(attr))
        .map(str::to_string)
}

// ---------------------------------------------------------------------------
// 1. Dynamic registration, aria-describedby, default_choices, reset, and attrs
// ---------------------------------------------------------------------------

#[component]
fn ResetTrigger() -> Element {
    let rt = use_questionnaire();
    rsx! {
        button {
            id: "q-reset-btn",
            r#type: "button",
            onclick: move |_| rt.reset(),
            "Reset"
        }
    }
}

#[component]
fn DynamicQuestionnaireApp() -> Element {
    let mut submitted = use_signal(|| Option::<String>::None);

    rsx! {
        style { {TEST_CSS} }
        QuestionnaireRoot {
            id: "q-root",
            shortcuts: Some(QuestionnaireShortcutMode::Letters),
            on_submit: move |data: QuestionnaireSubmitData| {
                let s1 = data
                    .values
                    .get("step1")
                    .and_then(|v| v.choices.first().cloned())
                    .unwrap_or_default();
                let s2 = data
                    .values
                    .get("step2")
                    .and_then(|v| v.choices.first().cloned())
                    .unwrap_or_default();
                submitted.set(Some(format!("{s1}|{s2}")));
            },
            QuestionnaireProgress { id: "q-progress" }
            QuestionnaireItem {
                id: "q-item-1",
                name: "step1",
                required: true,
                default_choices: Some(vec!["alpha".to_string()]),
                QuestionnaireTitle { "Step 1" }
                QuestionnaireDescription { id: "q-desc-1", "Pick one." }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        id: "q-choice-1a",
                        value: "alpha",
                        QuestionnaireChoiceInput { id: "q-input-1a" }
                        QuestionnaireChoiceLabel { "Alpha" }
                        QuestionnaireChoiceShortcut { id: "q-shortcut-1a" }
                    }
                    QuestionnaireChoice {
                        id: "q-choice-1b",
                        value: "beta",
                        QuestionnaireChoiceInput { id: "q-input-1b" }
                        QuestionnaireChoiceLabel { "Beta" }
                        QuestionnaireChoiceShortcut { id: "q-shortcut-1b" }
                    }
                }
                QuestionnaireError { id: "q-err-1" }
            }
            QuestionnaireItem {
                id: "q-item-2",
                name: "step2",
                required: true,
                QuestionnaireTitle { "Step 2" }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        id: "q-choice-2a",
                        value: "gamma",
                        QuestionnaireChoiceInput { id: "q-input-2a" }
                        QuestionnaireChoiceLabel { "Gamma" }
                        QuestionnaireChoiceShortcut { id: "q-shortcut-2a" }
                    }
                }
                QuestionnaireError { id: "q-err-2" }
            }
            div {
                QuestionnairePrevious { id: "q-prev" }
                QuestionnaireNext { id: "q-next" }
                QuestionnaireSubmit { id: "q-submit" }
                ResetTrigger {}
            }
        }
        div {
            id: "q-submitted",
            "data-value": submitted().unwrap_or_default(),
        }
    }
}

#[test]
fn native_dynamic_mount_preserves_describedby_defaults_attrs_and_reset() {
    let mut harness = mount_native(DynamicQuestionnaireApp);
    advance_frame(&mut harness, 0.016);

    // Root and Progress emit data-current / data-total / data-first / data-last.
    assert_eq!(attr_of(&harness, "#q-root", "data-current").as_deref(), Some("1"));
    assert_eq!(attr_of(&harness, "#q-root", "data-total").as_deref(), Some("2"));
    assert_eq!(attr_of(&harness, "#q-progress", "data-current").as_deref(), Some("1"));
    assert_eq!(attr_of(&harness, "#q-progress", "data-total").as_deref(), Some("2"));
    assert_eq!(attr_of(&harness, "#q-progress", "data-first").as_deref(), Some(""));
    assert_eq!(attr_of(&harness, "#q-progress", "data-last"), None);

    // Description aria-describedby survived dynamic Choice/Item registration.
    assert!(
        attr_of(&harness, "#q-item-1", "aria-describedby").is_some(),
        "expected dynamic mount to preserve aria-describedby on #q-item-1"
    );

    // ChoiceInput emits data-shortcut, data-type, and default_choices ("alpha") is checked.
    assert_eq!(attr_of(&harness, "#q-input-1a", "data-shortcut").as_deref(), Some("A"));
    assert_eq!(attr_of(&harness, "#q-input-1a", "data-type").as_deref(), Some("radio"));
    assert_eq!(attr_of(&harness, "#q-shortcut-1a", "data-shortcut").as_deref(), Some("A"));
    assert_eq!(attr_of(&harness, "#q-choice-1a", "data-checked").as_deref(), Some(""));
    assert_eq!(attr_of(&harness, "#q-choice-1b", "data-unchecked").as_deref(), Some(""));

    // Focus nav button (#q-next) and press shortcut 'b' -> form-level onkeydown activates Beta.
    focus_selector(&mut harness, "#q-next");
    send_key_with_modifiers(
        &mut harness,
        Key::Character("b".into()),
        Code::KeyB,
        Modifiers::empty(),
    );
    assert_eq!(attr_of(&harness, "#q-choice-1b", "data-checked").as_deref(), Some(""));
    assert_eq!(attr_of(&harness, "#q-choice-1a", "data-unchecked").as_deref(), Some(""));

    // Reset restores default_choices ("alpha").
    click_selector(&mut harness, "#q-reset-btn");
    assert_eq!(attr_of(&harness, "#q-choice-1a", "data-checked").as_deref(), Some(""));
    assert_eq!(attr_of(&harness, "#q-choice-1b", "data-unchecked").as_deref(), Some(""));

    // ConfirmShortcut (Meta+Enter) from nav button advances to Step 2.
    focus_selector(&mut harness, "#q-next");
    send_key_with_modifiers(
        &mut harness,
        Key::Named(NamedKey::Enter),
        Code::Enter,
        Modifiers::META,
    );
    assert_eq!(attr_of(&harness, "#q-item-2", "data-active").as_deref(), Some(""));

    // Alt+ArrowLeft and Meta+ArrowLeft are ignored (stay on Step 2).
    send_key_with_modifiers(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
        Modifiers::ALT,
    );
    assert_eq!(attr_of(&harness, "#q-item-2", "data-active").as_deref(), Some(""));
    send_key_with_modifiers(
        &mut harness,
        Key::Named(NamedKey::ArrowLeft),
        Code::ArrowLeft,
        Modifiers::META,
    );
    assert_eq!(attr_of(&harness, "#q-item-2", "data-active").as_deref(), Some(""));
}

// ---------------------------------------------------------------------------
// 2. Focus lifecycle: Input -> step transition clears focused_is_text_entry
// ---------------------------------------------------------------------------

#[component]
fn InputToChoiceApp() -> Element {
    rsx! {
        style { {TEST_CSS} }
        QuestionnaireRoot {
            id: "in-root",
            shortcuts: Some(QuestionnaireShortcutMode::Letters),
            QuestionnaireItem {
                id: "in-step-1",
                name: "notes",
                required: true,
                QuestionnaireTitle { "Step 1: Notes" }
                QuestionnaireInput {
                    id: "in-text-1",
                    default_value: "prefilled",
                }
            }
            QuestionnaireItem {
                id: "in-step-2",
                name: "choice_step",
                required: true,
                QuestionnaireTitle { "Step 2: Pick" }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        id: "in-choice-2a",
                        value: "yes",
                        QuestionnaireChoiceInput { id: "in-choice-input-2a" }
                        QuestionnaireChoiceLabel { "Yes" }
                    }
                }
            }
            div {
                QuestionnaireNext { id: "in-next" }
                QuestionnaireSubmit { id: "in-submit" }
            }
        }
    }
}

#[test]
fn native_focusing_input_then_advancing_step_clears_text_entry_for_shortcuts() {
    let mut harness = mount_native(InputToChoiceApp);
    advance_frame(&mut harness, 0.016);

    // Focus the text input on Step 1.
    focus_selector(&mut harness, "#in-text-1");

    // Advance to Step 2 via Ctrl+Enter (ConfirmShortcut).
    send_key_with_modifiers(
        &mut harness,
        Key::Named(NamedKey::Enter),
        Code::Enter,
        Modifiers::CONTROL,
    );
    assert_eq!(attr_of(&harness, "#in-step-2", "data-active").as_deref(), Some(""));

    // Pressing 'a' on Step 2 must activate Choice A (not be blocked by stale focused_is_text_entry).
    send_key_with_modifiers(
        &mut harness,
        Key::Character("a".into()),
        Code::KeyA,
        Modifiers::empty(),
    );
    assert_eq!(
        attr_of(&harness, "#in-choice-2a", "data-checked").as_deref(),
        Some("")
    );
}

// ---------------------------------------------------------------------------
// 3. Submit short-circuit: Step 1 invalid leaves Step 2 aria-invalid unset
// ---------------------------------------------------------------------------

#[component]
fn ForceSubmitButton() -> Element {
    let rt = use_questionnaire();
    rsx! {
        button {
            id: "sc-force-submit",
            r#type: "button",
            onclick: move |_| {
                rt.submit();
            },
            "Force Submit"
        }
    }
}

#[component]
fn ShortCircuitApp() -> Element {
    rsx! {
        style { {TEST_CSS} }
        QuestionnaireRoot {
            id: "sc-root",
            QuestionnaireItem {
                id: "sc-step-1",
                name: "first",
                required: true,
                QuestionnaireTitle { "First" }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        value: "a",
                        QuestionnaireChoiceInput {}
                        QuestionnaireChoiceLabel { "A" }
                    }
                }
                QuestionnaireError {}
            }
            QuestionnaireItem {
                id: "sc-step-2",
                name: "second",
                required: true,
                QuestionnaireTitle { "Second" }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        value: "b",
                        QuestionnaireChoiceInput {}
                        QuestionnaireChoiceLabel { "B" }
                    }
                }
                QuestionnaireError {}
            }
            QuestionnaireSubmit { id: "sc-submit" }
            ForceSubmitButton {}
        }
    }
}

#[test]
fn native_submit_short_circuits_leaving_step2_aria_invalid_unset() {
    let mut harness = mount_native(ShortCircuitApp);
    advance_frame(&mut harness, 0.016);

    // Invoke validate_all_and_submit() directly via submit().
    click_selector(&mut harness, "#sc-force-submit");
    assert_eq!(attr_of(&harness, "#sc-step-1", "aria-invalid").as_deref(), Some("true"));
    assert_eq!(attr_of(&harness, "#sc-step-2", "aria-invalid"), None);
}
