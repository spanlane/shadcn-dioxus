use ui_sdk::foundation::shared::ScopeHandle;

use super::{
    collection::QuestionnaireCollection,
    relationships::QuestionnaireRelationships,
    state::QuestionnaireState,
    types::{
        DEFAULT_INPUT_ID, QuestionnaireAnswerTarget, QuestionnaireChoiceDefinition,
        QuestionnaireFocusOrigin, QuestionnaireFocusTarget, QuestionnaireInputType,
        QuestionnaireItemDefinition, QuestionnaireItemStatus, QuestionnaireKeyIntent,
        QuestionnaireKeyOutcome, QuestionnaireShortcutMode, QuestionnaireSubmitOutcome,
    },
};

fn two_step_defs() -> Vec<QuestionnaireItemDefinition> {
    vec![
        QuestionnaireItemDefinition::new("step1")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("a"),
                QuestionnaireChoiceDefinition::new("b"),
            ]),
        QuestionnaireItemDefinition::new("step2")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("x"),
                QuestionnaireChoiceDefinition::new("y"),
            ]),
    ]
}

#[test]
fn validate_all_and_submit_short_circuits_at_first_invalid_item() {
    let mut state = QuestionnaireState::new(two_step_defs());
    let rels = QuestionnaireRelationships::new(ScopeHandle::root("q"));

    let outcome = state.validate_all_and_submit();
    assert_eq!(
        outcome,
        QuestionnaireSubmitOutcome::Invalid {
            first_invalid_item: "step1".into(),
        }
    );

    let step1 = state.item_attrs(&rels, "step1").unwrap();
    let step2 = state.item_attrs(&rels, "step2").unwrap();
    assert_eq!(step1.aria_invalid(), Some("true"));
    assert_eq!(step2.aria_invalid(), None);
    assert!(!state.item_state("step2").unwrap().invalid);
}

#[test]
fn skip_navigation_and_active_status_gate_on_enabled_items() {
    let defs = vec![
        QuestionnaireItemDefinition::new("disabled_opt").with_disabled(true),
        QuestionnaireItemDefinition::new("enabled_req").with_required(true),
    ];
    let state = QuestionnaireState::new(defs)
        .with_controlled_item(Some("disabled_opt".into()));

    let skip = state.skip_navigation_state(false);
    assert!(!skip.visible);
    assert_eq!(skip.status, None);

    let next = state.next_navigation_state(false);
    assert_eq!(next.status, None);
}

#[test]
fn attrs_emit_complete_data_attributes() {
    let state = QuestionnaireState::new(two_step_defs())
        .with_shortcuts(Some(QuestionnaireShortcutMode::Letters));
    let rels = QuestionnaireRelationships::new(ScopeHandle::root("q"));

    let root = state.root_attrs(&rels);
    assert_eq!(root.data_current(), "1");
    assert_eq!(root.data_total(), "2");
    assert_eq!(root.data_first(), Some(""));
    assert_eq!(root.data_last(), None);

    let progress = state.progress_attrs(&rels);
    assert_eq!(progress.data_current, "1");
    assert_eq!(progress.data_total, "2");
    assert_eq!(progress.data_first, Some(""));
    assert_eq!(progress.data_last, None);

    let choice_input = state.choice_input_attrs(&rels, "step1", "a").unwrap();
    assert_eq!(choice_input.data_shortcut.as_deref(), Some("A"));
    assert_eq!(choice_input.data_type, "radio");

    let shortcut = state.choice_shortcut_attrs("step1", "a").unwrap();
    assert_eq!(shortcut.data_shortcut(), Some("A"));
}

#[test]
fn per_input_disabled_and_multiple_inputs_work_independently() {
    let defs = vec![
        QuestionnaireItemDefinition::new("notes")
            .with_required(true)
            .with_multiple(true)
            .with_has_input(true)
            .with_choices(vec![QuestionnaireChoiceDefinition::new("preset")]),
    ];
    let mut state = QuestionnaireState::new(defs);
    let rels = QuestionnaireRelationships::new(ScopeHandle::root("q"));

    // Register two explicit inputs: one disabled, one enabled.
    state.register_input_entry("notes", DEFAULT_INPUT_ID, QuestionnaireInputType::Text, true, None);
    state.register_input_entry("notes", "extra", QuestionnaireInputType::Email, false, None);

    // Disabled input rejects edits.
    assert!(!state.set_input_value_for("notes", DEFAULT_INPUT_ID, "blocked"));
    assert_eq!(state.selected_input_values("notes"), Vec::<String>::new());

    // Enabled input accepts edits and marks item answered.
    assert!(state.set_input_value_for("notes", "extra", "user@example.com"));
    assert_eq!(
        state.selected_input_values("notes"),
        vec!["user@example.com".to_string()]
    );
    assert_eq!(state.primary_input_value("notes"), "user@example.com");
    assert_eq!(
        state.item_state("notes").unwrap().status,
        QuestionnaireItemStatus::Answered
    );

    // Enable the first input and fill it too; both values appear in order.
    state.update_input_entry("notes", DEFAULT_INPUT_ID, QuestionnaireInputType::Text, false);
    assert!(state.set_input_value_for("notes", DEFAULT_INPUT_ID, "hello"));
    assert_eq!(
        state.selected_input_values("notes"),
        vec!["hello".to_string(), "user@example.com".to_string()]
    );
    assert_eq!(state.primary_input_value("notes"), "hello");

    // Choice input required check respects enabled inputs only.
    let mut single_defs = vec![
        QuestionnaireItemDefinition::new("hybrid")
            .with_required(true)
            .with_has_input(true)
            .with_choices(vec![QuestionnaireChoiceDefinition::new("opt1")]),
    ];
    let mut single_state = QuestionnaireState::new(std::mem::take(&mut single_defs));
    single_state.register_input_entry("hybrid", DEFAULT_INPUT_ID, QuestionnaireInputType::Text, true, None);
    let ci = single_state.choice_input_attrs(&rels, "hybrid", "opt1").unwrap();
    assert!(
        ci.required,
        "when all inputs are disabled, required single-choice radio must stay required"
    );
}

#[test]
fn arrow_right_on_last_item_is_consumed_and_other_origin_ignores_vertical_arrows() {
    let mut state = QuestionnaireState::new(vec![
        QuestionnaireItemDefinition::new("only")
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("a"),
                QuestionnaireChoiceDefinition::new("b"),
            ]),
    ])
    .with_shortcuts(Some(QuestionnaireShortcutMode::Letters));

    // From Other (e.g. nav button), ArrowDown is ignored, but shortcut A still activates choice.
    assert_eq!(
        state.resolve_key_intent(
            QuestionnaireKeyIntent::ArrowDown,
            &QuestionnaireFocusOrigin::Other,
            false,
            false,
            None,
        ),
        QuestionnaireKeyOutcome::Ignored
    );
    assert_eq!(
        state.resolve_key_intent(
            QuestionnaireKeyIntent::Shortcut('a'),
            &QuestionnaireFocusOrigin::Other,
            false,
            false,
            None,
        ),
        QuestionnaireKeyOutcome::ActivatedChoice {
            item_name: "only".into(),
            choice_value: "a".into(),
        }
    );

    // On last answered item, ArrowRight maps go_next()->Ignored to Consumed.
    assert_eq!(
        state.resolve_key_intent(
            QuestionnaireKeyIntent::ArrowRight,
            &QuestionnaireFocusOrigin::Fieldset,
            false,
            false,
            None,
        ),
        QuestionnaireKeyOutcome::Consumed
    );
}

#[test]
fn sync_definitions_preserves_item_state_and_clamps_multiple_to_single() {
    let defs = vec![
        QuestionnaireItemDefinition::new("q1")
            .with_multiple(true)
            .with_has_input(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("a"),
                QuestionnaireChoiceDefinition::new("b"),
            ]),
    ];
    let mut state = QuestionnaireState::new(defs);
    let rels = QuestionnaireRelationships::new(ScopeHandle::root("q"));

    state.set_item_has_description("q1", true);
    state.set_item_has_error("q1", true);
    state.set_item_defaults("q1", vec!["a".into()], "");
    state.set_input_value("q1", "typed");
    state.select_choice("q1", "a", true);
    state.select_choice("q1", "b", true);
    state.set_item_externally_invalid("q1", true);

    // Flip multiple true -> false via sync_definitions.
    state.sync_definitions(vec![
        QuestionnaireItemDefinition::new("q1")
            .with_multiple(false)
            .with_has_input(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("a"),
                QuestionnaireChoiceDefinition::new("b"),
                QuestionnaireChoiceDefinition::new("c"),
            ]),
    ]);

    // Metadata and defaults preserved; selection clamped to first choice ("a"), input unselected.
    let item_attrs = state.item_attrs(&rels, "q1").unwrap();
    let described_by = item_attrs.aria_describedby().unwrap();
    assert!(described_by.contains(&rels.description_id("q1")));
    assert!(described_by.contains(&rels.error_id("q1")));
    assert_eq!(state.selected_choices("q1"), Some(&["a".to_string()][..]));
    assert_eq!(state.selected_input_values("q1"), Vec::<String>::new());

    // Reset restores preserved default_choices ("a").
    state.select_choice("q1", "c", true);
    state.reset();
    assert_eq!(state.selected_choices("q1"), Some(&["a".to_string()][..]));
}

#[test]
fn invalid_focus_priority_prefers_filled_selected_input_then_first_answer_then_fieldset() {
    // 1. Filled & selected input preferred over choice when externally invalid.
    let mut state = QuestionnaireState::new(vec![
        QuestionnaireItemDefinition::new("q1")
            .with_has_input(true)
            .with_choices(vec![QuestionnaireChoiceDefinition::new("a")]),
    ]);
    state.set_input_value("q1", "bad-email");
    state.set_item_externally_invalid("q1", true);
    assert_eq!(
        state.first_invalid_focus_target("q1"),
        QuestionnaireFocusTarget::Input {
            item_name: "q1".into(),
            input_id: DEFAULT_INPUT_ID.into(),
        }
    );

    // 2. Otherwise first enabled answer control (skipping disabled choice).
    let state2 = QuestionnaireState::new(vec![
        QuestionnaireItemDefinition::new("q2").with_choices(vec![
            QuestionnaireChoiceDefinition::new("off").with_disabled(true),
            QuestionnaireChoiceDefinition::new("on"),
        ]),
    ]);
    assert_eq!(
        state2.first_invalid_focus_target("q2"),
        QuestionnaireFocusTarget::Choice {
            item_name: "q2".into(),
            choice_value: "on".into(),
        }
    );

    // 3. Fallback to fieldset when no enabled answers exist.
    let state3 = QuestionnaireState::new(vec![QuestionnaireItemDefinition::new("empty")]);
    assert_eq!(
        state3.first_invalid_focus_target("empty"),
        QuestionnaireFocusTarget::Item("empty".into())
    );
}

#[test]
fn collection_enabled_indexing_skips_disabled_items() {
    let col = QuestionnaireCollection::new(vec![
        QuestionnaireItemDefinition::new("d1").with_disabled(true),
        QuestionnaireItemDefinition::new("e1"),
        QuestionnaireItemDefinition::new("e2"),
    ]);
    assert_eq!(col.enabled_len(), 2);
    assert_eq!(col.enabled_index_of("d1"), None);
    assert_eq!(col.enabled_index_of("e1"), Some(0));
    assert_eq!(col.enabled_index_of("e2"), Some(1));
}

#[test]
fn arrow_navigation_moves_between_choices_and_named_inputs() {
    let mut state = QuestionnaireState::new(vec![
        QuestionnaireItemDefinition::new("hybrid")
            .with_multiple(true)
            .with_has_input(true)
            .with_choices(vec![QuestionnaireChoiceDefinition::new("opt1")]),
    ]);

    let first = state.resolve_key_intent(
        QuestionnaireKeyIntent::ArrowDown,
        &QuestionnaireFocusOrigin::Fieldset,
        false,
        false,
        None,
    );
    assert_eq!(
        first,
        QuestionnaireKeyOutcome::MoveAnswerFocus {
            item_name: "hybrid".into(),
            target: QuestionnaireAnswerTarget::Choice("opt1".into()),
            select_radio: false,
        }
    );

    let second = state.resolve_key_intent(
        QuestionnaireKeyIntent::ArrowDown,
        &QuestionnaireFocusOrigin::Answer(QuestionnaireAnswerTarget::Choice("opt1".into())),
        false,
        false,
        None,
    );
    assert_eq!(
        second,
        QuestionnaireKeyOutcome::MoveAnswerFocus {
            item_name: "hybrid".into(),
            target: QuestionnaireAnswerTarget::Input(DEFAULT_INPUT_ID.into()),
            select_radio: false,
        }
    );
}
