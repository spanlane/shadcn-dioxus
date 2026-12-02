use std::collections::BTreeMap;

use super::{
    attrs::{
        QuestionnaireChoiceAttrs, QuestionnaireChoiceInputAttrs, QuestionnaireChoiceLabelAttrs,
        QuestionnaireChoiceShortcutAttrs, QuestionnaireChoicesAttrs, QuestionnaireDescriptionAttrs,
        QuestionnaireErrorAttrs, QuestionnaireInputAttrs, QuestionnaireItemAttrs,
        QuestionnaireNextAttrs, QuestionnairePreviousAttrs, QuestionnaireProgressAttrs,
        QuestionnaireRootAttrs, QuestionnaireSkipAttrs, QuestionnaireSubmitAttrs,
        QuestionnaireTitleAttrs,
    },
    collection::{
        QuestionnaireCollection, answer_key_shortcuts, initial_item_name, shortcut_by_choice_value,
        shortcut_from_char,
    },
    relationships::QuestionnaireRelationships,
    types::{
        ChoiceControlType, DEFAULT_INPUT_ID, QuestionnaireAnswerTarget, QuestionnaireChoiceState,
        QuestionnaireFocusOrigin, QuestionnaireFocusTarget, QuestionnaireInputEntry,
        QuestionnaireInputState, QuestionnaireInputType, QuestionnaireItemDefinition,
        QuestionnaireItemState, QuestionnaireItemStatus, QuestionnaireKeyIntent,
        QuestionnaireKeyOutcome, QuestionnaireNavigationState, QuestionnaireRootState,
        QuestionnaireShortcutMode, QuestionnaireSubmitOutcome,
    },
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ItemRuntimeState {
    selected_choices: Vec<String>,
    default_choices: Vec<String>,
    inputs: Vec<QuestionnaireInputEntry>,
    default_input_value: String,
    skipped: bool,
    validation_attempted: bool,
    externally_invalid: bool,
    has_description: bool,
    has_error: bool,
}

impl ItemRuntimeState {
    fn ensure_default_input(&mut self, def: &QuestionnaireItemDefinition) {
        if def.has_input && self.inputs.is_empty() {
            let mut entry = QuestionnaireInputEntry::new(DEFAULT_INPUT_ID);
            entry.default_value = self.default_input_value.clone();
            entry.value = self.default_input_value.clone();
            entry.selected =
                entry.filled() && (def.multiple || self.selected_choices.is_empty());
            self.inputs.push(entry);
        }
    }

    fn input_entry(&self, input_id: &str) -> Option<&QuestionnaireInputEntry> {
        self.inputs.iter().find(|e| e.id == input_id)
    }

    fn input_entry_mut(&mut self, input_id: &str) -> Option<&mut QuestionnaireInputEntry> {
        self.inputs.iter_mut().find(|e| e.id == input_id)
    }

    fn has_enabled_input(&self, def: &QuestionnaireItemDefinition) -> bool {
        if def.disabled {
            return false;
        }
        if !self.inputs.is_empty() {
            self.inputs.iter().any(|e| !e.disabled)
        } else {
            def.has_input
        }
    }

    fn has_enabled_filled_selected_input(&self, def: &QuestionnaireItemDefinition) -> bool {
        if def.disabled {
            return false;
        }
        self.inputs
            .iter()
            .any(|e| !e.disabled && e.selected && e.filled())
    }

    fn input_filled_by_id(&self, input_id: &str) -> bool {
        self.input_entry(input_id).is_some_and(QuestionnaireInputEntry::filled)
    }

    fn is_input_selected_and_filled(&self, input_id: &str) -> bool {
        self.input_entry(input_id)
            .is_some_and(|e| !e.disabled && e.selected && e.filled())
    }

    fn is_answered(&self, def: &QuestionnaireItemDefinition) -> bool {
        let has_enabled_choice = self.selected_choices.iter().any(|selected| {
            def.choices
                .iter()
                .any(|c| !c.disabled && c.value == *selected)
        });
        let has_filled_input = self.has_enabled_filled_selected_input(def);
        has_enabled_choice || has_filled_input
    }

    fn status(&self, def: &QuestionnaireItemDefinition) -> QuestionnaireItemStatus {
        if self.skipped {
            QuestionnaireItemStatus::Skipped
        } else if self.is_answered(def) {
            QuestionnaireItemStatus::Answered
        } else {
            QuestionnaireItemStatus::Unanswered
        }
    }

    fn is_valid(&self, def: &QuestionnaireItemDefinition) -> bool {
        let status = self.status(def);
        let intentionally_skipped = status == QuestionnaireItemStatus::Skipped && !def.required;
        def.disabled
            || intentionally_skipped
            || (!self.externally_invalid && status == QuestionnaireItemStatus::Answered)
    }

    fn is_invalid(&self, def: &QuestionnaireItemDefinition) -> bool {
        let status = self.status(def);
        let intentionally_skipped = status == QuestionnaireItemStatus::Skipped && !def.required;
        !def.disabled
            && !intentionally_skipped
            && (self.externally_invalid || (self.validation_attempted && !self.is_valid(def)))
    }

    fn clamp_single_selection(&mut self) {
        if self.selected_choices.len() > 1 {
            self.selected_choices.truncate(1);
        }
        if !self.selected_choices.is_empty() {
            for entry in &mut self.inputs {
                entry.selected = false;
            }
            return;
        }
        let first_selected_idx = self
            .inputs
            .iter()
            .position(|e| !e.disabled && e.selected && e.filled())
            .or_else(|| self.inputs.iter().position(|e| e.selected));
        for (idx, entry) in self.inputs.iter_mut().enumerate() {
            entry.selected = Some(idx) == first_selected_idx;
        }
    }
}

/// Pure headless state machine for a multi-step questionnaire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireState {
    collection: QuestionnaireCollection,
    shortcuts: Option<QuestionnaireShortcutMode>,
    default_item: Option<String>,
    controlled_item: Option<String>,
    uncontrolled_item: Option<String>,
    no_validate: bool,
    item_states: BTreeMap<String, ItemRuntimeState>,
    pending_focus: Option<QuestionnaireFocusTarget>,
}

impl QuestionnaireState {
    pub fn new(items: Vec<QuestionnaireItemDefinition>) -> Self {
        let collection = QuestionnaireCollection::new(items);
        let initial = initial_item_name(&collection, None);
        let mut item_states = BTreeMap::new();
        for item in collection.items() {
            let mut runtime = ItemRuntimeState::default();
            runtime.ensure_default_input(item);
            item_states.insert(item.name.clone(), runtime);
        }

        Self {
            collection,
            shortcuts: None,
            default_item: None,
            controlled_item: None,
            uncontrolled_item: initial,
            no_validate: true,
            item_states,
            pending_focus: None,
        }
    }

    pub const fn with_shortcuts(mut self, shortcuts: Option<QuestionnaireShortcutMode>) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    pub fn with_default_item(mut self, default_item: Option<String>) -> Self {
        self.uncontrolled_item = initial_item_name(&self.collection, default_item.as_deref());
        self.default_item = default_item;
        self
    }

    pub fn with_controlled_item(mut self, controlled_item: Option<String>) -> Self {
        self.controlled_item = controlled_item;
        self
    }

    pub const fn with_no_validate(mut self, no_validate: bool) -> Self {
        self.no_validate = no_validate;
        self
    }

    /// Updates item definitions in place without destroying per-item runtime
    /// state (`has_description`, `has_error`, `default_choices`,
    /// `default_input_value`, `skipped`, `validation_attempted`,
    /// `externally_invalid`, or exact choice/input selection ownership).
    pub fn sync_definitions(&mut self, defs: Vec<QuestionnaireItemDefinition>) {
        let next_collection = QuestionnaireCollection::new(defs);
        let mut next_states = BTreeMap::new();

        for def in next_collection.items() {
            let mut runtime = self
                .item_states
                .remove(&def.name)
                .unwrap_or_default();
            runtime.ensure_default_input(def);
            if !def.multiple {
                runtime.clamp_single_selection();
            }
            next_states.insert(def.name.clone(), runtime);
        }

        self.collection = next_collection;
        self.item_states = next_states;

        let active_still_enabled = self
            .uncontrolled_item
            .as_deref()
            .and_then(|name| self.collection.enabled_index_of(name))
            .is_some();
        if !active_still_enabled {
            self.uncontrolled_item =
                initial_item_name(&self.collection, self.default_item.as_deref());
        }
    }

    /// Updates root configuration fields in place without resetting item state.
    pub fn sync_config(
        &mut self,
        shortcuts: Option<QuestionnaireShortcutMode>,
        default_item: Option<String>,
        controlled_item: Option<String>,
        no_validate: bool,
    ) {
        self.shortcuts = shortcuts;
        self.default_item = default_item;
        self.controlled_item = controlled_item;
        self.no_validate = no_validate;

        let active_still_enabled = self
            .uncontrolled_item
            .as_deref()
            .and_then(|name| self.collection.enabled_index_of(name))
            .is_some();
        if !active_still_enabled {
            self.uncontrolled_item =
                initial_item_name(&self.collection, self.default_item.as_deref());
        }
    }

    pub fn collection(&self) -> &QuestionnaireCollection {
        &self.collection
    }

    pub const fn shortcuts(&self) -> Option<QuestionnaireShortcutMode> {
        self.shortcuts
    }

    pub const fn no_validate(&self) -> bool {
        self.no_validate
    }

    pub fn pending_focus(&self) -> Option<&QuestionnaireFocusTarget> {
        self.pending_focus.as_ref()
    }

    pub fn take_pending_focus(&mut self) -> Option<QuestionnaireFocusTarget> {
        self.pending_focus.take()
    }

    pub fn active_item_name(&self) -> Option<&str> {
        self.controlled_item
            .as_deref()
            .or(self.uncontrolled_item.as_deref())
    }

    fn active_enabled_item_name(&self) -> Option<&str> {
        let active = self.active_item_name()?;
        self.collection.enabled_index_of(active).map(|_| active)
    }

    pub fn set_controlled_item(&mut self, item: Option<String>) {
        self.controlled_item = item;
    }

    pub fn root_state(&self) -> QuestionnaireRootState {
        let total = self.collection.enabled_len();
        let current_index = self
            .active_item_name()
            .and_then(|name| self.collection.enabled_index_of(name));

        let current = current_index.map_or(0, |idx| idx + 1);
        let first = total > 0 && current_index == Some(0);
        let last = total > 0 && current_index == Some(total - 1);

        QuestionnaireRootState {
            current,
            first,
            last,
            total,
        }
    }

    pub fn item_state(&self, item_name: &str) -> Option<QuestionnaireItemState> {
        let def = self.collection.item_by_name(item_name)?;
        let runtime = self.item_states.get(item_name)?;
        let active = !def.disabled && self.active_item_name() == Some(item_name);

        Some(QuestionnaireItemState {
            active,
            disabled: def.disabled,
            invalid: runtime.is_invalid(def),
            multiple: def.multiple,
            required: def.required,
            status: runtime.status(def),
        })
    }

    pub fn choice_state(
        &self,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceState> {
        let def = self.collection.item_by_name(item_name)?;
        let choice = def.choices.iter().find(|c| c.value == choice_value)?;
        let runtime = self.item_states.get(item_name)?;
        let status = runtime.status(def);
        let shortcuts = shortcut_by_choice_value(def, self.shortcuts);
        let checked = status != QuestionnaireItemStatus::Skipped
            && runtime
                .selected_choices
                .iter()
                .any(|v| v == choice_value);

        Some(QuestionnaireChoiceState {
            checked,
            disabled: def.disabled || choice.disabled,
            invalid: runtime.is_invalid(def),
            shortcut: shortcuts.get(choice_value).cloned(),
            control_type: if def.multiple {
                ChoiceControlType::Checkbox
            } else {
                ChoiceControlType::Radio
            },
        })
    }

    /// Registers or updates an explicit input entry on `item_name`.
    pub fn register_input_entry(
        &mut self,
        item_name: &str,
        input_id: &str,
        input_type: QuestionnaireInputType,
        disabled: bool,
        default_value: Option<&str>,
    ) {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return;
        };
        let multiple = def.multiple;
        let Some(runtime) = self.item_states.get_mut(item_name) else {
            return;
        };

        if let Some(existing) = runtime.input_entry_mut(input_id) {
            existing.input_type = input_type;
            existing.disabled = disabled;
            return;
        }

        let initial_val = default_value
            .map(String::from)
            .unwrap_or_else(|| {
                if input_id == DEFAULT_INPUT_ID {
                    runtime.default_input_value.clone()
                } else {
                    String::new()
                }
            });
        let filled = !initial_val.trim().is_empty();
        let has_existing_selection =
            !runtime.selected_choices.is_empty() || runtime.inputs.iter().any(|e| e.selected);
        let selected = !disabled && filled && (multiple || !has_existing_selection);

        runtime.inputs.push(QuestionnaireInputEntry {
            id: String::from(input_id),
            disabled,
            input_type,
            value: initial_val.clone(),
            default_value: initial_val,
            selected,
        });
    }

    /// Updates mutable metadata (`input_type`, `disabled`) for a registered input entry.
    pub fn update_input_entry(
        &mut self,
        item_name: &str,
        input_id: &str,
        input_type: QuestionnaireInputType,
        disabled: bool,
    ) {
        if let Some(runtime) = self.item_states.get_mut(item_name)
            && let Some(entry) = runtime.input_entry_mut(input_id)
        {
            entry.input_type = input_type;
            entry.disabled = disabled;
        }
    }

    /// Unregisters an input entry from `item_name`.
    pub fn unregister_input_entry(&mut self, item_name: &str, input_id: &str) {
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            runtime.inputs.retain(|e| e.id != input_id);
        }
    }

    /// Applies an initial `default_value` to a registered input entry and updates
    /// its initial selection state without clobbering existing choices on single-answer items.
    pub fn set_input_default_for(
        &mut self,
        item_name: &str,
        input_id: &str,
        default_value: impl Into<String>,
    ) {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return;
        };
        let multiple = def.multiple;
        let Some(runtime) = self.item_states.get_mut(item_name) else {
            return;
        };
        let has_other_selection = !runtime.selected_choices.is_empty()
            || runtime
                .inputs
                .iter()
                .any(|e| e.id != input_id && !e.disabled && e.selected && e.filled());
        if let Some(entry) = runtime.input_entry_mut(input_id) {
            let val = default_value.into();
            entry.default_value = val.clone();
            entry.value = val;
            entry.selected = !entry.disabled
                && entry.filled()
                && (multiple || !has_other_selection);
        }
    }

    pub fn input_entries(&self, item_name: &str) -> Option<&[QuestionnaireInputEntry]> {
        self.item_states.get(item_name).map(|r| r.inputs.as_slice())
    }

    pub fn input_state(&self, item_name: &str) -> Option<QuestionnaireInputState> {
        let runtime = self.item_states.get(item_name)?;
        let input_id = runtime
            .inputs
            .first()
            .map(|e| e.id.as_str())
            .unwrap_or(DEFAULT_INPUT_ID);
        self.input_state_for(item_name, input_id)
    }

    pub fn input_state_for(
        &self,
        item_name: &str,
        input_id: &str,
    ) -> Option<QuestionnaireInputState> {
        let def = self.collection.item_by_name(item_name)?;
        let runtime = self.item_states.get(item_name)?;
        let (entry_disabled, filled) = match runtime.input_entry(input_id) {
            Some(entry) => (entry.disabled, entry.filled()),
            None if input_id == DEFAULT_INPUT_ID && def.has_input => (false, false),
            None => return None,
        };
        Some(QuestionnaireInputState {
            disabled: def.disabled || entry_disabled,
            filled,
            invalid: runtime.is_invalid(def),
        })
    }

    pub fn input_value(&self, item_name: &str) -> Option<&str> {
        let runtime = self.item_states.get(item_name)?;
        if let Some(selected) = runtime
            .inputs
            .iter()
            .find(|e| !e.disabled && e.selected && e.filled())
        {
            return Some(selected.value.as_str());
        }
        runtime
            .inputs
            .first()
            .map(|e| e.value.as_str())
            .or(Some(""))
    }

    pub fn input_value_for(&self, item_name: &str, input_id: &str) -> Option<&str> {
        let runtime = self.item_states.get(item_name)?;
        runtime.input_entry(input_id).map(|e| e.value.as_str())
    }

    /// Returns all enabled, selected, filled input values for `item_name` in registration order.
    pub fn selected_input_values(&self, item_name: &str) -> Vec<String> {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return Vec::new();
        };
        if def.disabled {
            return Vec::new();
        }
        let Some(runtime) = self.item_states.get(item_name) else {
            return Vec::new();
        };
        if runtime.skipped {
            return Vec::new();
        }
        runtime
            .inputs
            .iter()
            .filter(|e| !e.disabled && e.selected && e.filled())
            .map(|e| e.value.clone())
            .collect()
    }

    /// Returns the first enabled, selected, filled input value for `item_name` (or `""`).
    pub fn primary_input_value(&self, item_name: &str) -> String {
        self.selected_input_values(item_name)
            .into_iter()
            .next()
            .unwrap_or_default()
    }

    pub fn selected_choices(&self, item_name: &str) -> Option<&[String]> {
        self.item_states
            .get(item_name)
            .map(|r| r.selected_choices.as_slice())
    }

    /// Configures default selected choices and default free-text input for an
    /// item and applies them as the initial selection.
    pub fn set_item_defaults(
        &mut self,
        item_name: &str,
        default_choices: Vec<String>,
        default_input: impl Into<String>,
    ) {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return;
        };
        let multiple = def.multiple;
        let has_input = def.has_input;
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            let default_input = default_input.into();
            let input_filled = !default_input.trim().is_empty();
            runtime.default_choices = if multiple {
                default_choices
            } else {
                default_choices.into_iter().take(1).collect()
            };
            runtime.default_input_value = default_input.clone();
            runtime.selected_choices = runtime.default_choices.clone();

            if runtime.inputs.is_empty() && (has_input || input_filled) {
                runtime
                    .inputs
                    .push(QuestionnaireInputEntry::new(DEFAULT_INPUT_ID));
            }
            if let Some(first_input) = runtime.inputs.first_mut() {
                first_input.default_value = default_input.clone();
                first_input.value = default_input;
                first_input.selected = !first_input.disabled
                    && input_filled
                    && (multiple || runtime.selected_choices.is_empty());
            }
            let first_selected = runtime.inputs.first().is_some_and(|e| e.selected);
            let choices_empty = runtime.selected_choices.is_empty();
            for extra in runtime.inputs.iter_mut().skip(1) {
                extra.selected = !extra.disabled
                    && extra.filled()
                    && (multiple || (choices_empty && !first_selected));
            }
        }
    }

    pub fn set_item_externally_invalid(&mut self, item_name: &str, invalid: bool) {
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            runtime.externally_invalid = invalid;
        }
    }

    pub fn set_item_has_description(&mut self, item_name: &str, has_description: bool) {
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            runtime.has_description = has_description;
        }
    }

    pub fn set_item_has_error(&mut self, item_name: &str, has_error: bool) {
        if let Some(runtime) = self.item_states.get_mut(item_name) {
            runtime.has_error = has_error;
        }
    }

    /// Selects or deselects a choice on `item_name`. Returns `true` if accepted.
    pub fn select_choice(&mut self, item_name: &str, choice_value: &str, checked: bool) -> bool {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return false;
        };
        if def.disabled {
            return false;
        }
        let Some(choice) = def.choices.iter().find(|c| c.value == choice_value) else {
            return false;
        };
        if choice.disabled {
            return false;
        }
        let multiple = def.multiple;
        let Some(runtime) = self.item_states.get_mut(item_name) else {
            return false;
        };

        runtime.skipped = false;
        if !checked {
            runtime.selected_choices.retain(|v| v != choice_value);
        } else if multiple {
            if !runtime.selected_choices.iter().any(|v| v == choice_value) {
                runtime.selected_choices.push(String::from(choice_value));
            }
        } else {
            runtime.selected_choices.clear();
            runtime.selected_choices.push(String::from(choice_value));
            for entry in &mut runtime.inputs {
                entry.selected = false;
            }
        }
        true
    }

    /// Toggles a choice (for checkbox items) or selects it (for radio items).
    pub fn toggle_choice(&mut self, item_name: &str, choice_value: &str) -> bool {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return false;
        };
        let multiple = def.multiple;
        let currently_checked = self
            .choice_state(item_name, choice_value)
            .is_some_and(|s| s.checked);
        let next_checked = if multiple { !currently_checked } else { true };
        self.select_choice(item_name, choice_value, next_checked)
    }

    /// Sets the free-text input value for the default/first input of `item_name`.
    pub fn set_input_value(&mut self, item_name: &str, value: impl Into<String>) -> bool {
        let input_id = self
            .item_states
            .get(item_name)
            .and_then(|r| r.inputs.first().map(|e| e.id.clone()))
            .unwrap_or_else(|| String::from(DEFAULT_INPUT_ID));
        self.set_input_value_for(item_name, &input_id, value)
    }

    /// Sets the free-text input value for a specific `input_id` on `item_name`.
    pub fn set_input_value_for(
        &mut self,
        item_name: &str,
        input_id: &str,
        value: impl Into<String>,
    ) -> bool {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return false;
        };
        if def.disabled {
            return false;
        }
        let multiple = def.multiple;
        let has_input = def.has_input;
        let Some(runtime) = self.item_states.get_mut(item_name) else {
            return false;
        };

        if runtime.input_entry(input_id).is_none() {
            if input_id == DEFAULT_INPUT_ID && has_input {
                runtime
                    .inputs
                    .push(QuestionnaireInputEntry::new(DEFAULT_INPUT_ID));
            } else {
                return false;
            }
        }

        if runtime.input_entry(input_id).is_some_and(|e| e.disabled) {
            return false;
        }

        let next_value = value.into();
        let filled = !next_value.trim().is_empty();
        runtime.skipped = false;

        if let Some(entry) = runtime.input_entry_mut(input_id) {
            entry.value = next_value;
            entry.selected = filled;
        }

        if filled && !multiple {
            runtime.selected_choices.clear();
            for entry in &mut runtime.inputs {
                if entry.id != input_id {
                    entry.selected = false;
                }
            }
        }
        true
    }

    /// Validates a single item, marking `validation_attempted = true`.
    pub fn validate_item(&mut self, item_name: &str) -> bool {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return false;
        };
        let Some(runtime) = self.item_states.get_mut(item_name) else {
            return false;
        };
        runtime.validation_attempted = true;
        runtime.is_valid(def)
    }

    /// Resolves the preferred focus target when `item_name` fails validation:
    /// 1. First enabled filled & selected `Input`
    /// 2. First enabled answer control (choice or input)
    /// 3. Fallback `<fieldset>` (`QuestionnaireFocusTarget::Item`)
    pub fn first_invalid_focus_target(&self, item_name: &str) -> QuestionnaireFocusTarget {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return QuestionnaireFocusTarget::Item(String::from(item_name));
        };
        if def.disabled {
            return QuestionnaireFocusTarget::Item(String::from(item_name));
        }

        if let Some(runtime) = self.item_states.get(item_name)
            && let Some(filled_input) = runtime
                .inputs
                .iter()
                .find(|e| !e.disabled && e.selected && e.filled())
        {
            return QuestionnaireFocusTarget::Input {
                item_name: String::from(item_name),
                input_id: filled_input.id.clone(),
            };
        }

        if let Some(first_choice) = def.choices.iter().find(|c| !c.disabled) {
            return QuestionnaireFocusTarget::Choice {
                item_name: String::from(item_name),
                choice_value: first_choice.value.clone(),
            };
        }

        if let Some(runtime) = self.item_states.get(item_name)
            && let Some(first_input) = runtime.inputs.iter().find(|e| !e.disabled)
        {
            return QuestionnaireFocusTarget::Input {
                item_name: String::from(item_name),
                input_id: first_input.id.clone(),
            };
        }

        if def.has_input {
            return QuestionnaireFocusTarget::Input {
                item_name: String::from(item_name),
                input_id: String::from(DEFAULT_INPUT_ID),
            };
        }

        QuestionnaireFocusTarget::Item(String::from(item_name))
    }

    /// Moves to the previous enabled item if not on the first item.
    pub fn go_previous(&mut self) -> Option<String> {
        let active = self.active_item_name()?;
        let current_idx = self.collection.enabled_index_of(active)?;
        if current_idx == 0 {
            return None;
        }
        let prev_name = self.collection.enabled_item_at(current_idx - 1)?.name.clone();
        self.set_item_internal(&prev_name, QuestionnaireFocusTarget::Item(prev_name.clone()));
        Some(prev_name)
    }

    /// Validates the active item and advances to the next enabled item.
    pub fn go_next(&mut self) -> QuestionnaireKeyOutcome {
        let Some(active) = self.active_item_name().map(String::from) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        let Some(current_idx) = self.collection.enabled_index_of(&active) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        if current_idx + 1 >= self.collection.enabled_len() {
            return QuestionnaireKeyOutcome::Ignored;
        }

        if !self.validate_item(&active) {
            self.pending_focus = Some(QuestionnaireFocusTarget::Invalid(active.clone()));
            return QuestionnaireKeyOutcome::FocusInvalid { item_name: active };
        }

        let Some(next_name) = self
            .collection
            .enabled_item_at(current_idx + 1)
            .map(|item| item.name.clone())
        else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        self.set_item_internal(&next_name, QuestionnaireFocusTarget::Item(next_name.clone()));
        QuestionnaireKeyOutcome::Navigated {
            item_name: next_name,
        }
    }

    /// Validates the active item and either advances to the next step or
    /// requests form submission on the last step.
    pub fn confirm_current(&mut self) -> QuestionnaireKeyOutcome {
        let Some(active) = self.active_item_name().map(String::from) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        let Some(current_idx) = self.collection.enabled_index_of(&active) else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        if !self.validate_item(&active) {
            self.pending_focus = Some(QuestionnaireFocusTarget::Invalid(active.clone()));
            return QuestionnaireKeyOutcome::FocusInvalid { item_name: active };
        }

        if current_idx + 1 >= self.collection.enabled_len() {
            return QuestionnaireKeyOutcome::SubmitRequested;
        }

        let Some(next_name) = self
            .collection
            .enabled_item_at(current_idx + 1)
            .map(|item| item.name.clone())
        else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        self.set_item_internal(&next_name, QuestionnaireFocusTarget::Item(next_name.clone()));
        QuestionnaireKeyOutcome::Navigated {
            item_name: next_name,
        }
    }

    /// Skips the active item if it is optional, clearing its answers and
    /// advancing to the next item (or requesting submission on the last item).
    pub fn skip_current(&mut self) -> QuestionnaireKeyOutcome {
        let Some(active) = self.active_item_name().map(String::from) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        let Some(def) = self.collection.item_by_name(&active) else {
            return QuestionnaireKeyOutcome::Ignored;
        };
        if def.required || def.disabled {
            return QuestionnaireKeyOutcome::Ignored;
        }
        let Some(current_idx) = self.collection.enabled_index_of(&active) else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        if let Some(runtime) = self.item_states.get_mut(&active) {
            runtime.selected_choices.clear();
            for entry in &mut runtime.inputs {
                entry.selected = false;
            }
            runtime.skipped = true;
        }

        if current_idx + 1 >= self.collection.enabled_len() {
            return QuestionnaireKeyOutcome::SubmitRequested;
        }

        let Some(next_name) = self
            .collection
            .enabled_item_at(current_idx + 1)
            .map(|item| item.name.clone())
        else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        self.set_item_internal(&next_name, QuestionnaireFocusTarget::Item(next_name.clone()));
        QuestionnaireKeyOutcome::Navigated {
            item_name: next_name,
        }
    }

    /// Validates enabled items in collection order, short-circuiting on the
    /// first invalid item so later unanswered items keep
    /// `validation_attempted = false`.
    pub fn validate_all_and_submit(&mut self) -> QuestionnaireSubmitOutcome {
        let enabled_names: Vec<String> = self
            .collection
            .enabled_item_names()
            .into_iter()
            .map(String::from)
            .collect();

        for name in &enabled_names {
            if !self.validate_item(name) {
                self.set_item_internal(
                    name,
                    QuestionnaireFocusTarget::Invalid(name.clone()),
                );
                return QuestionnaireSubmitOutcome::Invalid {
                    first_invalid_item: name.clone(),
                };
            }
        }

        QuestionnaireSubmitOutcome::Valid
    }

    /// Resets every item's selections, skip flag, and validation state to its
    /// defaults, and returns the active item to `initial_item_name`.
    pub fn reset(&mut self) {
        for def in self.collection.items() {
            if let Some(runtime) = self.item_states.get_mut(&def.name) {
                runtime.validation_attempted = false;
                runtime.skipped = false;
                runtime.selected_choices = if def.multiple {
                    runtime.default_choices.clone()
                } else {
                    runtime.default_choices.iter().take(1).cloned().collect()
                };

                let mut single_taken = !runtime.selected_choices.is_empty();
                for entry in &mut runtime.inputs {
                    entry.value = entry.default_value.clone();
                    let filled = entry.filled();
                    if !entry.disabled && filled && (def.multiple || !single_taken) {
                        entry.selected = true;
                        single_taken = true;
                    } else {
                        entry.selected = false;
                    }
                }
            }
        }

        if let Some(reset_item) =
            initial_item_name(&self.collection, self.default_item.as_deref())
        {
            self.set_item_internal(
                &reset_item,
                QuestionnaireFocusTarget::Item(reset_item.clone()),
            );
        }
    }

    /// Read-only check used to decide whether a repeating keydown event should
    /// still call `prevent_default()` while suppressing repeated execution.
    pub fn would_consume_key(
        &self,
        intent: QuestionnaireKeyIntent,
        focus_origin: &QuestionnaireFocusOrigin,
        is_text_entry: bool,
        is_radio: bool,
    ) -> bool {
        let Some(active_name) = self.active_enabled_item_name() else {
            return false;
        };
        match intent {
            QuestionnaireKeyIntent::ConfirmShortcut => true,
            QuestionnaireKeyIntent::ArrowLeft | QuestionnaireKeyIntent::ArrowRight => {
                !is_text_entry && !is_radio
            }
            QuestionnaireKeyIntent::Enter => {
                matches!(focus_origin, QuestionnaireFocusOrigin::Answer(_))
            }
            QuestionnaireKeyIntent::Shortcut(ch) => {
                if is_text_entry {
                    return false;
                }
                let Some(mode) = self.shortcuts else {
                    return false;
                };
                let Some(key) = shortcut_from_char(ch, mode) else {
                    return false;
                };
                let Some(def) = self.collection.item_by_name(active_name) else {
                    return false;
                };
                shortcut_by_choice_value(def, Some(mode))
                    .values()
                    .any(|assigned| assigned == &key)
            }
            QuestionnaireKeyIntent::ArrowUp | QuestionnaireKeyIntent::ArrowDown => {
                !matches!(focus_origin, QuestionnaireFocusOrigin::Other)
            }
        }
    }

    /// Resolves a host-neutral keyboard intent against the currently active item.
    pub fn resolve_key_intent(
        &mut self,
        intent: QuestionnaireKeyIntent,
        focus_origin: &QuestionnaireFocusOrigin,
        is_text_entry: bool,
        is_radio: bool,
        input_type: Option<QuestionnaireInputType>,
    ) -> QuestionnaireKeyOutcome {
        let Some(active_name) = self.active_enabled_item_name().map(String::from) else {
            return QuestionnaireKeyOutcome::Ignored;
        };

        match intent {
            QuestionnaireKeyIntent::ConfirmShortcut => self.confirm_current(),
            QuestionnaireKeyIntent::ArrowUp | QuestionnaireKeyIntent::ArrowDown => {
                let direction_next = matches!(intent, QuestionnaireKeyIntent::ArrowDown);
                self.move_answer_focus(
                    &active_name,
                    focus_origin,
                    direction_next,
                    is_text_entry,
                    is_radio,
                    input_type,
                )
            }
            QuestionnaireKeyIntent::ArrowLeft => {
                if is_text_entry || is_radio {
                    return QuestionnaireKeyOutcome::Ignored;
                }
                match self.go_previous() {
                    Some(item_name) => QuestionnaireKeyOutcome::Navigated { item_name },
                    None => QuestionnaireKeyOutcome::Consumed,
                }
            }
            QuestionnaireKeyIntent::ArrowRight => {
                if is_text_entry || is_radio {
                    return QuestionnaireKeyOutcome::Ignored;
                }
                let status = self.item_state(&active_name).map(|s| s.status);
                if status == Some(QuestionnaireItemStatus::Unanswered) {
                    QuestionnaireKeyOutcome::Consumed
                } else {
                    match self.go_next() {
                        QuestionnaireKeyOutcome::Ignored => QuestionnaireKeyOutcome::Consumed,
                        other => other,
                    }
                }
            }
            QuestionnaireKeyIntent::Enter => {
                let QuestionnaireFocusOrigin::Answer(target) = focus_origin else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let is_filled = match target {
                    QuestionnaireAnswerTarget::Choice(value) => self
                        .choice_state(&active_name, value)
                        .is_some_and(|s| s.checked),
                    QuestionnaireAnswerTarget::Input(input_id) => self
                        .item_states
                        .get(&active_name)
                        .is_some_and(|r| r.is_input_selected_and_filled(input_id)),
                };
                if is_filled {
                    self.confirm_current()
                } else {
                    QuestionnaireKeyOutcome::Consumed
                }
            }
            QuestionnaireKeyIntent::Shortcut(ch) => {
                if is_text_entry {
                    return QuestionnaireKeyOutcome::Ignored;
                }
                let Some(mode) = self.shortcuts else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let Some(key) = shortcut_from_char(ch, mode) else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let Some(def) = self.collection.item_by_name(&active_name) else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let shortcuts = shortcut_by_choice_value(def, Some(mode));
                let Some((choice_value, _)) = shortcuts
                    .iter()
                    .find(|(_, assigned)| *assigned == &key)
                else {
                    return QuestionnaireKeyOutcome::Ignored;
                };
                let choice_value = choice_value.clone();
                if self.toggle_choice(&active_name, &choice_value) {
                    self.pending_focus = Some(QuestionnaireFocusTarget::Choice {
                        item_name: active_name.clone(),
                        choice_value: choice_value.clone(),
                    });
                    QuestionnaireKeyOutcome::ActivatedChoice {
                        item_name: active_name,
                        choice_value,
                    }
                } else {
                    QuestionnaireKeyOutcome::Ignored
                }
            }
        }
    }

    pub fn previous_navigation_state(&self, disabled: bool) -> QuestionnaireNavigationState {
        let root = self.root_state();
        let visible = root.total > 1 && !root.first;
        QuestionnaireNavigationState {
            disabled,
            shortcut: None,
            status: self.active_item_status(),
            visible,
        }
    }

    pub fn skip_navigation_state(&self, disabled: bool) -> QuestionnaireNavigationState {
        let active_required = self
            .active_enabled_item_name()
            .and_then(|name| self.collection.item_by_name(name))
            .map(|def| def.required);
        let visible = active_required == Some(false);
        QuestionnaireNavigationState {
            disabled,
            shortcut: None,
            status: self.active_item_status(),
            visible,
        }
    }

    pub fn next_navigation_state(&self, disabled: bool) -> QuestionnaireNavigationState {
        let root = self.root_state();
        let visible = root.total > 1 && !root.last;
        let shortcut = (visible && !disabled).then_some("Enter");
        QuestionnaireNavigationState {
            disabled,
            shortcut,
            status: self.active_item_status(),
            visible,
        }
    }

    pub fn submit_navigation_state(&self, disabled: bool) -> QuestionnaireNavigationState {
        let root = self.root_state();
        let visible = root.total > 0 && root.last;
        let shortcut = (visible && !disabled).then_some("Enter");
        QuestionnaireNavigationState {
            disabled,
            shortcut,
            status: self.active_item_status(),
            visible,
        }
    }

    pub fn root_attrs(&self, rels: &QuestionnaireRelationships) -> QuestionnaireRootAttrs {
        QuestionnaireRootAttrs::new(
            rels.root_id(),
            self.root_state(),
            self.shortcuts,
            self.no_validate,
        )
    }

    pub fn progress_attrs(&self, rels: &QuestionnaireRelationships) -> QuestionnaireProgressAttrs {
        QuestionnaireProgressAttrs::new(rels.progress_id(), self.root_state())
    }

    pub fn item_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
    ) -> Option<QuestionnaireItemAttrs> {
        let state = self.item_state(item_name)?;
        let def = self.collection.item_by_name(item_name)?;
        let runtime = self.item_states.get(item_name)?;
        let root = self.root_state();

        let mut described_by = Vec::new();
        if runtime.has_description {
            described_by.push(rels.description_id(item_name));
        }
        if state.invalid && runtime.has_error {
            described_by.push(rels.error_id(item_name));
        }
        let aria_describedby = if described_by.is_empty() {
            None
        } else {
            Some(described_by.join(" "))
        };

        let has_answers =
            def.choices.iter().any(|c| !c.disabled) || runtime.has_enabled_input(def);
        let mut key_shortcuts = Vec::new();
        if state.active {
            key_shortcuts.push("Meta+Enter Control+Enter");
            if has_answers {
                key_shortcuts.push("ArrowUp ArrowDown");
            }
            if !root.first {
                key_shortcuts.push("ArrowLeft");
            }
            if !root.last && state.status != QuestionnaireItemStatus::Unanswered {
                key_shortcuts.push("ArrowRight");
            }
        }
        let aria_keyshortcuts = if key_shortcuts.is_empty() {
            None
        } else {
            Some(key_shortcuts.join(" "))
        };

        Some(QuestionnaireItemAttrs::new(
            rels.item_id(item_name),
            state,
            aria_describedby,
            aria_keyshortcuts,
        ))
    }

    pub fn title_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
    ) -> QuestionnaireTitleAttrs {
        QuestionnaireTitleAttrs::new(rels.title_id(item_name))
    }

    pub fn description_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
    ) -> QuestionnaireDescriptionAttrs {
        QuestionnaireDescriptionAttrs::new(rels.description_id(item_name))
    }

    pub fn choices_attrs(&self) -> QuestionnaireChoicesAttrs {
        QuestionnaireChoicesAttrs::new(self.shortcuts)
    }

    pub fn choice_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceAttrs> {
        let state = self.choice_state(item_name, choice_value)?;
        Some(QuestionnaireChoiceAttrs::new(
            rels.choice_input_id(item_name, choice_value),
            &state,
        ))
    }

    pub fn choice_input_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceInputAttrs> {
        let def = self.collection.item_by_name(item_name)?;
        let runtime = self.item_states.get(item_name)?;
        let item_state = self.item_state(item_name)?;
        let choice_state = self.choice_state(item_name, choice_value)?;
        let has_input_answer = runtime.has_enabled_input(def);
        let key_shortcuts = answer_key_shortcuts(
            choice_state.shortcut.as_deref(),
            !choice_state.disabled && choice_state.checked,
        );

        Some(QuestionnaireChoiceInputAttrs::new(
            rels.choice_input_id(item_name, choice_value),
            item_name,
            choice_value,
            &choice_state,
            item_state.status,
            def.required,
            def.multiple,
            has_input_answer,
            key_shortcuts,
        ))
    }

    pub fn choice_label_attrs(
        &self,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceLabelAttrs> {
        let state = self.choice_state(item_name, choice_value)?;
        Some(QuestionnaireChoiceLabelAttrs::new(state.disabled))
    }

    pub fn choice_shortcut_attrs(
        &self,
        item_name: &str,
        choice_value: &str,
    ) -> Option<QuestionnaireChoiceShortcutAttrs> {
        let state = self.choice_state(item_name, choice_value)?;
        Some(QuestionnaireChoiceShortcutAttrs::new(state.shortcut))
    }

    pub fn input_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
        input_type: QuestionnaireInputType,
    ) -> Option<QuestionnaireInputAttrs> {
        let runtime = self.item_states.get(item_name)?;
        let input_id = runtime
            .inputs
            .first()
            .map(|e| e.id.as_str())
            .unwrap_or(DEFAULT_INPUT_ID);
        self.input_attrs_for(rels, item_name, input_id, input_type)
    }

    pub fn input_attrs_for(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
        input_id: &str,
        input_type: QuestionnaireInputType,
    ) -> Option<QuestionnaireInputAttrs> {
        let state = self.input_state_for(item_name, input_id)?;
        let runtime = self.item_states.get(item_name)?;
        let selected = !runtime.skipped
            && runtime
                .input_entry(input_id)
                .is_some_and(|e| !e.disabled && e.selected);
        let key_shortcuts =
            answer_key_shortcuts(None, !state.disabled && state.filled && selected);

        Some(QuestionnaireInputAttrs::new(
            rels.text_input_id_for(item_name, input_id),
            item_name,
            input_type,
            state,
            selected,
            key_shortcuts,
        ))
    }

    pub fn error_attrs(
        &self,
        rels: &QuestionnaireRelationships,
        item_name: &str,
    ) -> Option<QuestionnaireErrorAttrs> {
        let state = self.item_state(item_name)?;
        Some(QuestionnaireErrorAttrs::new(
            rels.error_id(item_name),
            state.invalid,
            state.required,
        ))
    }

    pub fn previous_attrs(&self, disabled: bool) -> QuestionnairePreviousAttrs {
        QuestionnairePreviousAttrs::new(self.previous_navigation_state(disabled))
    }

    pub fn skip_attrs(&self, disabled: bool) -> QuestionnaireSkipAttrs {
        QuestionnaireSkipAttrs::new(self.skip_navigation_state(disabled))
    }

    pub fn next_attrs(&self, disabled: bool) -> QuestionnaireNextAttrs {
        QuestionnaireNextAttrs::new(self.next_navigation_state(disabled))
    }

    pub fn submit_attrs(&self, disabled: bool) -> QuestionnaireSubmitAttrs {
        QuestionnaireSubmitAttrs::new(self.submit_navigation_state(disabled))
    }

    fn active_item_status(&self) -> Option<QuestionnaireItemStatus> {
        let active = self.active_enabled_item_name()?;
        self.item_state(active).map(|s| s.status)
    }

    fn set_item_internal(&mut self, next_item: &str, focus_target: QuestionnaireFocusTarget) {
        self.pending_focus = Some(focus_target);
        if self.controlled_item.is_none() {
            self.uncontrolled_item = Some(String::from(next_item));
        }
    }

    fn enabled_answers(&self, item_name: &str) -> Vec<QuestionnaireAnswerTarget> {
        let Some(def) = self.collection.item_by_name(item_name) else {
            return Vec::new();
        };
        if def.disabled {
            return Vec::new();
        }
        let mut answers: Vec<QuestionnaireAnswerTarget> = def
            .choices
            .iter()
            .filter(|c| !c.disabled)
            .map(|c| QuestionnaireAnswerTarget::Choice(c.value.clone()))
            .collect();
        if let Some(runtime) = self.item_states.get(item_name) {
            if !runtime.inputs.is_empty() {
                for entry in &runtime.inputs {
                    if !entry.disabled {
                        answers.push(QuestionnaireAnswerTarget::Input(entry.id.clone()));
                    }
                }
            } else if def.has_input {
                answers.push(QuestionnaireAnswerTarget::Input(String::from(
                    DEFAULT_INPUT_ID,
                )));
            }
        }
        answers
    }

    fn move_answer_focus(
        &mut self,
        item_name: &str,
        focus_origin: &QuestionnaireFocusOrigin,
        direction_next: bool,
        is_text_entry: bool,
        is_radio: bool,
        input_type: Option<QuestionnaireInputType>,
    ) -> QuestionnaireKeyOutcome {
        if matches!(focus_origin, QuestionnaireFocusOrigin::Other) {
            return QuestionnaireKeyOutcome::Ignored;
        }

        let answers = self.enabled_answers(item_name);
        if answers.is_empty() {
            return QuestionnaireKeyOutcome::Ignored;
        }

        let focused_target = match focus_origin {
            QuestionnaireFocusOrigin::Answer(target) => Some(target),
            QuestionnaireFocusOrigin::Fieldset | QuestionnaireFocusOrigin::Other => None,
        };

        let current_index =
            focused_target.and_then(|target| answers.iter().position(|a| a == target));

        if is_text_entry {
            let empty_navigable = matches!(
                focused_target,
                Some(QuestionnaireAnswerTarget::Input(id))
                    if input_type.unwrap_or_default().is_empty_navigable()
                        && self
                            .item_states
                            .get(item_name)
                            .is_some_and(|r| !r.input_filled_by_id(id))
            );
            if !empty_navigable {
                return QuestionnaireKeyOutcome::Ignored;
            }
        }

        let next_target = match current_index {
            None => {
                // Focus first filled answer, or first/last answer depending on direction.
                let first_filled = answers.iter().find(|target| match target {
                    QuestionnaireAnswerTarget::Choice(v) => self
                        .choice_state(item_name, v)
                        .is_some_and(|s| s.checked),
                    QuestionnaireAnswerTarget::Input(id) => self
                        .item_states
                        .get(item_name)
                        .is_some_and(|r| r.is_input_selected_and_filled(id)),
                });
                match first_filled {
                    Some(target) => target.clone(),
                    None if direction_next => answers[0].clone(),
                    None => answers[answers.len() - 1].clone(),
                }
            }
            Some(idx) => {
                let len = answers.len();
                let next_idx = if direction_next {
                    (idx + 1) % len
                } else {
                    (idx + len - 1) % len
                };
                if next_idx == idx {
                    return QuestionnaireKeyOutcome::Ignored;
                }
                answers[next_idx].clone()
            }
        };

        let def_multiple = self
            .collection
            .item_by_name(item_name)
            .is_some_and(|d| d.multiple);
        let next_is_radio =
            !def_multiple && matches!(next_target, QuestionnaireAnswerTarget::Choice(_));

        if current_index.is_some() && is_radio && next_is_radio {
            return QuestionnaireKeyOutcome::Ignored;
        }

        if next_is_radio
            && let QuestionnaireAnswerTarget::Choice(ref choice_value) = next_target
        {
            self.select_choice(item_name, choice_value, true);
        }

        QuestionnaireKeyOutcome::MoveAnswerFocus {
            item_name: String::from(item_name),
            target: next_target,
            select_radio: next_is_radio,
        }
    }
}
