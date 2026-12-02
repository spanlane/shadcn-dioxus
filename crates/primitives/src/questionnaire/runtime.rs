use std::collections::BTreeMap;

use dioxus::prelude::*;
use ui_sdk::foundation::shared::ScopeHandle;

use crate::dom::{focus_element_by_id, report_element_validity};

use super::{
    relationships::QuestionnaireRelationships,
    state::QuestionnaireState,
    types::{
        DEFAULT_INPUT_ID, QuestionnaireAnswerTarget, QuestionnaireChoiceDefinition,
        QuestionnaireFocusOrigin, QuestionnaireFocusTarget, QuestionnaireInputType,
        QuestionnaireItemDefinition, QuestionnaireItemStatus, QuestionnaireKeyIntent,
        QuestionnaireKeyOutcome, QuestionnaireRootState, QuestionnaireShortcutMode,
        QuestionnaireSubmitOutcome,
    },
};

fn sync_signal<T: PartialEq + 'static>(sig: &mut Signal<T>, value: T) {
    if *sig.peek() != value {
        sig.set(value);
    }
}

/// Payload emitted by [`super::QuestionnaireRootProps::on_value_change`] whenever
/// an item's selected choices or free-text inputs change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireValueChange {
    pub item: String,
    pub choices: Vec<String>,
    pub input: String,
    pub inputs: Vec<String>,
}

/// Snapshot of a single item's answer included in [`QuestionnaireSubmitData`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireItemValue {
    pub choices: Vec<String>,
    pub input: String,
    pub inputs: Vec<String>,
    pub status: QuestionnaireItemStatus,
}

/// Payload emitted by [`super::QuestionnaireRootProps::on_submit`] when all
/// enabled items pass validation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionnaireSubmitData {
    pub values: BTreeMap<String, QuestionnaireItemValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DynamicItemRecord {
    token: u64,
    name: String,
    disabled: bool,
    required: bool,
    multiple: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DynamicChoiceRecord {
    token: u64,
    item_name: String,
    value: String,
    disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DynamicInputRecord {
    token: u64,
    item_name: String,
    input_id: String,
    input_type: QuestionnaireInputType,
    disabled: bool,
}

#[derive(Clone, Debug, Default)]
struct DynamicRegistry {
    items: Vec<DynamicItemRecord>,
    choices: Vec<DynamicChoiceRecord>,
    inputs: Vec<DynamicInputRecord>,
    descriptions: BTreeMap<String, Vec<u64>>,
    errors: BTreeMap<String, Vec<u64>>,
}

impl DynamicRegistry {
    fn synthesize_definitions(&self) -> Vec<QuestionnaireItemDefinition> {
        let mut defs: Vec<QuestionnaireItemDefinition> = Vec::with_capacity(self.items.len());
        for item in &self.items {
            if let Some(existing) = defs.iter_mut().find(|d| d.name == item.name) {
                existing.disabled = item.disabled;
                existing.required = item.required;
                existing.multiple = item.multiple;
            } else {
                defs.push(
                    QuestionnaireItemDefinition::new(&item.name)
                        .with_disabled(item.disabled)
                        .with_required(item.required)
                        .with_multiple(item.multiple),
                );
            }
        }

        for choice in &self.choices {
            let item = if let Some(existing) = defs.iter_mut().find(|d| d.name == choice.item_name)
            {
                existing
            } else {
                defs.push(QuestionnaireItemDefinition::new(&choice.item_name));
                defs.last_mut().expect("just pushed item")
            };
            if let Some(existing_choice) = item.choices.iter_mut().find(|c| c.value == choice.value)
            {
                existing_choice.disabled = choice.disabled;
            } else {
                item.choices.push(
                    QuestionnaireChoiceDefinition::new(&choice.value)
                        .with_disabled(choice.disabled),
                );
            }
        }

        for input in &self.inputs {
            if let Some(existing) = defs.iter_mut().find(|d| d.name == input.item_name) {
                existing.has_input = true;
            } else {
                defs.push(
                    QuestionnaireItemDefinition::new(&input.item_name).with_has_input(true),
                );
            }
        }

        defs
    }

    fn allocate_input_id(&self, item_name: &str, token: u64) -> String {
        let default_taken = self
            .inputs
            .iter()
            .any(|r| r.item_name == item_name && r.input_id == DEFAULT_INPUT_ID);
        if !default_taken {
            String::from(DEFAULT_INPUT_ID)
        } else {
            format!("input-{token}")
        }
    }
}

#[derive(Clone, Debug, Default)]
struct CustomIdRegistry {
    root_id: Option<String>,
    items: BTreeMap<String, (u64, String)>,
    choices: BTreeMap<(String, String), (u64, String)>,
    inputs: BTreeMap<(String, String), (u64, String)>,
}

#[derive(Clone)]
struct ChoiceChangeListener {
    token: u64,
    item_name: String,
    choice_value: String,
    handler: EventHandler<bool>,
}

/// Shared Dioxus runtime owning [`QuestionnaireState`] and deterministic
/// [`QuestionnaireRelationships`].
#[derive(Clone, Copy, PartialEq)]
pub struct QuestionnaireRuntime {
    pub state: Signal<QuestionnaireState>,
    pub relationships: Signal<QuestionnaireRelationships>,
    explicit_items: Signal<Option<Vec<QuestionnaireItemDefinition>>>,
    shortcuts: Signal<Option<QuestionnaireShortcutMode>>,
    default_item: Signal<Option<String>>,
    controlled_item: Signal<Option<String>>,
    no_validate: Signal<bool>,
    focus_origin: Signal<QuestionnaireFocusOrigin>,
    focused_is_text_entry: Signal<bool>,
    focused_is_radio: Signal<bool>,
    focused_input_type: Signal<Option<QuestionnaireInputType>>,
    focused_token: CopyValue<Option<u64>>,
    next_token: CopyValue<u64>,
    registry: CopyValue<DynamicRegistry>,
    custom_ids: CopyValue<CustomIdRegistry>,
    choice_listeners: CopyValue<Vec<ChoiceChangeListener>>,
    pub(crate) on_item_change: CopyValue<Option<EventHandler<String>>>,
    pub(crate) on_value_change: CopyValue<Option<EventHandler<QuestionnaireValueChange>>>,
    pub(crate) on_submit: CopyValue<Option<EventHandler<QuestionnaireSubmitData>>>,
    pub(crate) on_skip: CopyValue<Option<EventHandler<String>>>,
    pub(crate) on_reset: CopyValue<Option<EventHandler<()>>>,
}

impl QuestionnaireRuntime {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        root_scope_id: String,
        items: Option<Vec<QuestionnaireItemDefinition>>,
        shortcuts: Option<QuestionnaireShortcutMode>,
        default_item: Option<String>,
        controlled_item: Option<String>,
        no_validate: bool,
        on_item_change: Option<EventHandler<String>>,
        on_value_change: Option<EventHandler<QuestionnaireValueChange>>,
        on_submit: Option<EventHandler<QuestionnaireSubmitData>>,
        on_skip: Option<EventHandler<String>>,
        on_reset: Option<EventHandler<()>>,
    ) -> Self {
        let scope = ScopeHandle::root("questionnaire").child(root_scope_id);
        let rels = QuestionnaireRelationships::new(scope);
        let initial_defs = items.clone().unwrap_or_default();
        let initial_state = QuestionnaireState::new(initial_defs)
            .with_shortcuts(shortcuts)
            .with_default_item(default_item.clone())
            .with_controlled_item(controlled_item.clone())
            .with_no_validate(no_validate);

        Self {
            state: Signal::new(initial_state),
            relationships: Signal::new(rels),
            explicit_items: Signal::new(items),
            shortcuts: Signal::new(shortcuts),
            default_item: Signal::new(default_item),
            controlled_item: Signal::new(controlled_item),
            no_validate: Signal::new(no_validate),
            focus_origin: Signal::new(QuestionnaireFocusOrigin::Other),
            focused_is_text_entry: Signal::new(false),
            focused_is_radio: Signal::new(false),
            focused_input_type: Signal::new(None),
            focused_token: CopyValue::new(None),
            next_token: CopyValue::new(1),
            registry: CopyValue::new(DynamicRegistry::default()),
            custom_ids: CopyValue::new(CustomIdRegistry::default()),
            choice_listeners: CopyValue::new(Vec::new()),
            on_item_change: CopyValue::new(on_item_change),
            on_value_change: CopyValue::new(on_value_change),
            on_submit: CopyValue::new(on_submit),
            on_skip: CopyValue::new(on_skip),
            on_reset: CopyValue::new(on_reset),
        }
    }

    pub(crate) fn allocate_token(&self) -> u64 {
        let mut counter = self.next_token;
        let current = *counter.peek();
        counter.set(current.saturating_add(1));
        current
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn sync_props(
        &mut self,
        items: Option<Vec<QuestionnaireItemDefinition>>,
        shortcuts: Option<QuestionnaireShortcutMode>,
        default_item: Option<String>,
        controlled_item: Option<String>,
        no_validate: bool,
        on_item_change: Option<EventHandler<String>>,
        on_value_change: Option<EventHandler<QuestionnaireValueChange>>,
        on_submit: Option<EventHandler<QuestionnaireSubmitData>>,
        on_skip: Option<EventHandler<String>>,
        on_reset: Option<EventHandler<()>>,
    ) {
        self.on_item_change.set(on_item_change);
        self.on_value_change.set(on_value_change);
        self.on_submit.set(on_submit);
        self.on_skip.set(on_skip);
        self.on_reset.set(on_reset);

        let items_changed = *self.explicit_items.peek() != items;
        let shortcuts_changed = *self.shortcuts.peek() != shortcuts;
        let default_changed = *self.default_item.peek() != default_item;
        let prev_controlled = self.controlled_item.peek().clone();
        let controlled_changed = prev_controlled != controlled_item;
        let novalidate_changed = *self.no_validate.peek() != no_validate;

        sync_signal(&mut self.explicit_items, items);
        sync_signal(&mut self.shortcuts, shortcuts);
        sync_signal(&mut self.default_item, default_item.clone());
        sync_signal(&mut self.controlled_item, controlled_item.clone());
        sync_signal(&mut self.no_validate, no_validate);

        if items_changed {
            let defs = self.current_definitions();
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.sync_definitions(defs);
            }
        }

        if shortcuts_changed || default_changed || controlled_changed || novalidate_changed {
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.sync_config(shortcuts, default_item, controlled_item.clone(), no_validate);
            }
        }

        if controlled_changed && controlled_item.is_some() {
            self.reset_focus_for_step_transition(QuestionnaireFocusOrigin::Fieldset);
        }
    }

    fn current_definitions(&self) -> Vec<QuestionnaireItemDefinition> {
        self.explicit_items
            .peek()
            .clone()
            .unwrap_or_else(|| self.registry.peek().synthesize_definitions())
    }

    fn sync_dynamic_definitions_if_needed(&self) {
        if self.explicit_items.peek().is_some() {
            return;
        }
        let defs = self.registry.peek().synthesize_definitions();
        let needs_sync = {
            let state = self.state.peek();
            state.collection().items() != defs.as_slice()
        };
        if needs_sync {
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.sync_definitions(defs);
            }
        }
    }

    /// Registers or updates a dynamically mounted [`super::QuestionnaireItem`].
    pub(crate) fn register_item(
        &self,
        token: u64,
        name: &str,
        disabled: bool,
        required: bool,
        multiple: bool,
    ) {
        let mut reg = self.registry;
        let changed = {
            let mut inner = reg.write();
            if let Some(existing) = inner.items.iter_mut().find(|r| r.token == token) {
                let diff = existing.name != name
                    || existing.disabled != disabled
                    || existing.required != required
                    || existing.multiple != multiple;
                if diff {
                    existing.name = String::from(name);
                    existing.disabled = disabled;
                    existing.required = required;
                    existing.multiple = multiple;
                }
                diff
            } else {
                inner.items.push(DynamicItemRecord {
                    token,
                    name: String::from(name),
                    disabled,
                    required,
                    multiple,
                });
                true
            }
        };
        if changed {
            self.sync_dynamic_definitions_if_needed();
        }
    }

    pub(crate) fn unregister_item(&self, token: u64) {
        let mut reg = self.registry;
        let removed = if let Ok(mut inner) = reg.try_write() {
            let before = inner.items.len();
            inner.items.retain(|r| r.token != token);
            inner.items.len() != before
        } else {
            false
        };
        if removed {
            self.sync_dynamic_definitions_if_needed();
        }
    }

    /// Registers or updates a dynamically mounted [`super::QuestionnaireChoice`].
    pub(crate) fn register_choice(
        &self,
        token: u64,
        item_name: &str,
        value: &str,
        disabled: bool,
    ) {
        let mut reg = self.registry;
        let changed = {
            let mut inner = reg.write();
            if let Some(existing) = inner.choices.iter_mut().find(|r| r.token == token) {
                let diff = existing.item_name != item_name
                    || existing.value != value
                    || existing.disabled != disabled;
                if diff {
                    existing.item_name = String::from(item_name);
                    existing.value = String::from(value);
                    existing.disabled = disabled;
                }
                diff
            } else {
                inner.choices.push(DynamicChoiceRecord {
                    token,
                    item_name: String::from(item_name),
                    value: String::from(value),
                    disabled,
                });
                true
            }
        };
        if changed {
            self.sync_dynamic_definitions_if_needed();
        }
    }

    pub(crate) fn unregister_choice(&self, token: u64) {
        let mut reg = self.registry;
        let removed = if let Ok(mut inner) = reg.try_write() {
            let before = inner.choices.len();
            inner.choices.retain(|r| r.token != token);
            inner.choices.len() != before
        } else {
            false
        };
        if removed {
            self.sync_dynamic_definitions_if_needed();
        }
    }

    /// Registers or updates a mounted [`super::QuestionnaireInput`], returning its
    /// stable per-item `input_id`.
    pub(crate) fn register_input(
        &self,
        token: u64,
        item_name: &str,
        input_type: QuestionnaireInputType,
        disabled: bool,
        default_value: Option<&str>,
    ) -> String {
        let mut reg = self.registry;
        let (input_id, reg_changed) = {
            let mut inner = reg.write();
            if let Some(existing) = inner.inputs.iter_mut().find(|r| r.token == token) {
                let diff = existing.item_name != item_name
                    || existing.input_type != input_type
                    || existing.disabled != disabled;
                if diff {
                    existing.item_name = String::from(item_name);
                    existing.input_type = input_type;
                    existing.disabled = disabled;
                }
                (existing.input_id.clone(), diff)
            } else {
                let input_id = inner.allocate_input_id(item_name, token);
                inner.inputs.push(DynamicInputRecord {
                    token,
                    item_name: String::from(item_name),
                    input_id: input_id.clone(),
                    input_type,
                    disabled,
                });
                (input_id, true)
            }
        };

        if reg_changed {
            self.sync_dynamic_definitions_if_needed();
        }

        let needs_entry_sync = {
            let state = self.state.peek();
            match state
                .input_entries(item_name)
                .and_then(|entries| entries.iter().find(|e| e.id == input_id))
            {
                Some(entry) => entry.input_type != input_type || entry.disabled != disabled,
                None => true,
            }
        };
        if needs_entry_sync {
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.register_input_entry(item_name, &input_id, input_type, disabled, default_value);
            }
        }

        input_id
    }

    pub(crate) fn unregister_input(&self, token: u64) {
        let mut reg = self.registry;
        let removed_entry = if let Ok(mut inner) = reg.try_write() {
            if let Some(pos) = inner.inputs.iter().position(|r| r.token == token) {
                let rec = inner.inputs.remove(pos);
                Some((rec.item_name, rec.input_id))
            } else {
                None
            }
        } else {
            None
        };
        if let Some((item_name, input_id)) = removed_entry {
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.unregister_input_entry(&item_name, &input_id);
            }
            self.sync_dynamic_definitions_if_needed();
        }
    }

    pub(crate) fn register_description(&self, item_name: &str, token: u64) {
        let mut reg = self.registry;
        let should_enable = {
            let mut inner = reg.write();
            let list = inner.descriptions.entry(String::from(item_name)).or_default();
            if !list.contains(&token) {
                list.push(token);
            }
            !list.is_empty()
        };
        if should_enable {
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.set_item_has_description(item_name, true);
            }
        }
    }

    pub(crate) fn unregister_description(&self, item_name: &str, token: u64) {
        let mut reg = self.registry;
        let still_has = if let Ok(mut inner) = reg.try_write() {
            if let Some(list) = inner.descriptions.get_mut(item_name) {
                list.retain(|&t| t != token);
                !list.is_empty()
            } else {
                false
            }
        } else {
            return;
        };
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_item_has_description(item_name, still_has);
        }
    }

    pub(crate) fn register_error(&self, item_name: &str, token: u64) {
        let mut reg = self.registry;
        let should_enable = {
            let mut inner = reg.write();
            let list = inner.errors.entry(String::from(item_name)).or_default();
            if !list.contains(&token) {
                list.push(token);
            }
            !list.is_empty()
        };
        if should_enable {
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.set_item_has_error(item_name, true);
            }
        }
    }

    pub(crate) fn unregister_error(&self, item_name: &str, token: u64) {
        let mut reg = self.registry;
        let still_has = if let Ok(mut inner) = reg.try_write() {
            if let Some(list) = inner.errors.get_mut(item_name) {
                list.retain(|&t| t != token);
                !list.is_empty()
            } else {
                false
            }
        } else {
            return;
        };
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_item_has_error(item_name, still_has);
        }
    }

    pub(crate) fn register_custom_root_id(&self, custom_id: Option<String>) {
        let mut ids = self.custom_ids;
        if let Ok(mut map) = ids.try_write()
            && map.root_id != custom_id
        {
            map.root_id = custom_id;
        }
    }

    pub(crate) fn register_custom_item_id(
        &self,
        token: u64,
        item_name: &str,
        custom_id: Option<String>,
    ) {
        let mut ids = self.custom_ids;
        if let Ok(mut map) = ids.try_write() {
            match custom_id {
                Some(id) => {
                    map.items.insert(String::from(item_name), (token, id));
                }
                None => {
                    if map
                        .items
                        .get(item_name)
                        .is_some_and(|(owner, _)| *owner == token)
                    {
                        map.items.remove(item_name);
                    }
                }
            }
        }
    }

    pub(crate) fn unregister_custom_item_id(&self, token: u64, item_name: &str) {
        let mut ids = self.custom_ids;
        if let Ok(mut map) = ids.try_write()
            && map
                .items
                .get(item_name)
                .is_some_and(|(owner, _)| *owner == token)
        {
            map.items.remove(item_name);
        }
    }

    pub(crate) fn register_custom_choice_id(
        &self,
        token: u64,
        item_name: &str,
        choice_value: &str,
        custom_id: Option<String>,
    ) {
        let mut ids = self.custom_ids;
        if let Ok(mut map) = ids.try_write() {
            let key = (String::from(item_name), String::from(choice_value));
            match custom_id {
                Some(id) => {
                    map.choices.insert(key, (token, id));
                }
                None => {
                    if map.choices.get(&key).is_some_and(|(owner, _)| *owner == token) {
                        map.choices.remove(&key);
                    }
                }
            }
        }
    }

    pub(crate) fn unregister_custom_choice_id(
        &self,
        token: u64,
        item_name: &str,
        choice_value: &str,
    ) {
        let mut ids = self.custom_ids;
        if let Ok(mut map) = ids.try_write() {
            let key = (String::from(item_name), String::from(choice_value));
            if map.choices.get(&key).is_some_and(|(owner, _)| *owner == token) {
                map.choices.remove(&key);
            }
        }
    }

    pub(crate) fn register_custom_input_id(
        &self,
        token: u64,
        item_name: &str,
        input_id: &str,
        custom_id: Option<String>,
    ) {
        let mut ids = self.custom_ids;
        if let Ok(mut map) = ids.try_write() {
            let key = (String::from(item_name), String::from(input_id));
            match custom_id {
                Some(id) => {
                    map.inputs.insert(key, (token, id));
                }
                None => {
                    if map.inputs.get(&key).is_some_and(|(owner, _)| *owner == token) {
                        map.inputs.remove(&key);
                    }
                }
            }
        }
    }

    pub(crate) fn unregister_custom_input_id(&self, token: u64, item_name: &str, input_id: &str) {
        let mut ids = self.custom_ids;
        if let Ok(mut map) = ids.try_write() {
            let key = (String::from(item_name), String::from(input_id));
            if map.inputs.get(&key).is_some_and(|(owner, _)| *owner == token) {
                map.inputs.remove(&key);
            }
        }
    }

    pub(crate) fn resolve_root_dom_id(&self) -> String {
        if let Some(custom) = self.custom_ids.peek().root_id.clone() {
            return custom;
        }
        self.relationships.peek().root_id().to_string()
    }

    pub(crate) fn resolve_item_dom_id(&self, item_name: &str) -> String {
        if let Some((_, custom)) = self.custom_ids.peek().items.get(item_name) {
            return custom.clone();
        }
        self.relationships.peek().item_id(item_name)
    }

    pub(crate) fn resolve_choice_dom_id(&self, item_name: &str, choice_value: &str) -> String {
        if let Some((_, custom)) = self
            .custom_ids
            .peek()
            .choices
            .get(&(String::from(item_name), String::from(choice_value)))
        {
            return custom.clone();
        }
        self.relationships
            .peek()
            .choice_input_id(item_name, choice_value)
    }

    pub(crate) fn resolve_input_dom_id(&self, item_name: &str, input_id: &str) -> String {
        if let Some((_, custom)) = self
            .custom_ids
            .peek()
            .inputs
            .get(&(String::from(item_name), String::from(input_id)))
        {
            return custom.clone();
        }
        self.relationships
            .peek()
            .text_input_id_for(item_name, input_id)
    }

    pub(crate) fn register_choice_on_change(
        &self,
        token: u64,
        item_name: &str,
        choice_value: &str,
        handler: Option<EventHandler<bool>>,
    ) {
        let mut listeners = self.choice_listeners;
        if let Ok(mut list) = listeners.try_write() {
            list.retain(|entry| entry.token != token);
            if let Some(handler) = handler {
                list.push(ChoiceChangeListener {
                    token,
                    item_name: String::from(item_name),
                    choice_value: String::from(choice_value),
                    handler,
                });
            }
        }
    }

    pub(crate) fn unregister_choice_on_change(&self, token: u64) {
        let mut listeners = self.choice_listeners;
        if let Ok(mut list) = listeners.try_write() {
            list.retain(|entry| entry.token != token);
        }
    }

    fn snapshot_choice_checked(&self, item_name: &str) -> Vec<(String, bool)> {
        let state = self.state.peek();
        let Ok(listeners) = self.choice_listeners.try_read() else {
            return Vec::new();
        };
        listeners
            .iter()
            .filter(|l| l.item_name == item_name)
            .map(|l| {
                let checked = state
                    .choice_state(item_name, &l.choice_value)
                    .is_some_and(|s| s.checked);
                (l.choice_value.clone(), checked)
            })
            .collect()
    }

    fn notify_choice_changes(&self, item_name: &str, before: &[(String, bool)]) {
        if before.is_empty() {
            return;
        }
        let callbacks: Vec<(EventHandler<bool>, bool)> = {
            let state = self.state.peek();
            let Ok(listeners) = self.choice_listeners.try_read() else {
                return;
            };
            listeners
                .iter()
                .filter(|l| l.item_name == item_name)
                .filter_map(|l| {
                    let prev = before
                        .iter()
                        .find(|(v, _)| v == &l.choice_value)
                        .map(|(_, c)| *c)?;
                    let next = state
                        .choice_state(item_name, &l.choice_value)
                        .is_some_and(|s| s.checked);
                    (prev != next).then_some((l.handler, next))
                })
                .collect()
        };
        for (handler, next_checked) in callbacks {
            handler.call(next_checked);
        }
    }

    pub(crate) fn set_item_defaults(
        &self,
        item_name: &str,
        default_choices: Vec<String>,
        default_input: String,
    ) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_item_defaults(item_name, default_choices, default_input);
        }
    }

    pub(crate) fn set_input_default_for(
        &self,
        item_name: &str,
        input_id: &str,
        default_value: String,
    ) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_input_default_for(item_name, input_id, default_value);
        }
    }

    pub(crate) fn set_item_externally_invalid(&self, item_name: &str, invalid: bool) {
        let mut state_sig = self.state;
        if let Ok(mut s) = state_sig.try_write() {
            s.set_item_externally_invalid(item_name, invalid);
        }
    }

    pub(crate) fn record_focus(
        &self,
        token: u64,
        origin: QuestionnaireFocusOrigin,
        is_text_entry: bool,
        is_radio: bool,
        input_type: Option<QuestionnaireInputType>,
    ) {
        let mut ft = self.focused_token;
        ft.set(Some(token));
        let mut fo = self.focus_origin;
        sync_signal(&mut fo, origin);
        let mut te = self.focused_is_text_entry;
        sync_signal(&mut te, is_text_entry);
        let mut rad = self.focused_is_radio;
        sync_signal(&mut rad, is_radio);
        let mut it = self.focused_input_type;
        sync_signal(&mut it, input_type);
    }

    pub(crate) fn clear_focus_if(&self, token: u64) {
        let is_owner = self
            .focused_token
            .try_read()
            .is_ok_and(|cur| *cur == Some(token));
        if !is_owner {
            return;
        }
        let mut ft = self.focused_token;
        ft.set(None);
        let mut fo = self.focus_origin;
        sync_signal(&mut fo, QuestionnaireFocusOrigin::Other);
        let mut te = self.focused_is_text_entry;
        sync_signal(&mut te, false);
        let mut rad = self.focused_is_radio;
        sync_signal(&mut rad, false);
        let mut it = self.focused_input_type;
        sync_signal(&mut it, None);
    }

    pub(crate) fn reset_focus_for_step_transition(&self, origin: QuestionnaireFocusOrigin) {
        let mut ft = self.focused_token;
        ft.set(None);
        let mut fo = self.focus_origin;
        sync_signal(&mut fo, origin);
        let mut te = self.focused_is_text_entry;
        sync_signal(&mut te, false);
        let mut rad = self.focused_is_radio;
        sync_signal(&mut rad, false);
        let mut it = self.focused_input_type;
        sync_signal(&mut it, None);
    }

    pub fn focus_origin(&self) -> QuestionnaireFocusOrigin {
        self.focus_origin.read().clone()
    }

    pub fn focused_is_text_entry(&self) -> bool {
        *self.focused_is_text_entry.read()
    }

    pub fn select_choice(&self, item_name: &str, choice_value: &str, checked: bool) -> bool {
        let before = self.snapshot_choice_checked(item_name);
        let mut state_sig = self.state;
        let accepted = state_sig
            .write()
            .select_choice(item_name, choice_value, checked);
        if accepted {
            self.notify_choice_changes(item_name, &before);
            self.emit_value_change(item_name);
        }
        accepted
    }

    pub(crate) fn sync_controlled_choice(
        &self,
        item_name: &str,
        choice_value: &str,
        checked: bool,
    ) {
        let currently_checked = self
            .state
            .peek()
            .choice_state(item_name, choice_value)
            .is_some_and(|s| s.checked);
        if currently_checked != checked {
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.select_choice(item_name, choice_value, checked);
            }
        }
    }

    pub fn toggle_choice(&self, item_name: &str, choice_value: &str) -> bool {
        let before = self.snapshot_choice_checked(item_name);
        let mut state_sig = self.state;
        let accepted = state_sig.write().toggle_choice(item_name, choice_value);
        if accepted {
            self.notify_choice_changes(item_name, &before);
            self.emit_value_change(item_name);
        }
        accepted
    }

    pub fn set_input_value(&self, item_name: &str, value: impl Into<String>) -> bool {
        let before = self.snapshot_choice_checked(item_name);
        let mut state_sig = self.state;
        let accepted = state_sig.write().set_input_value(item_name, value);
        if accepted {
            self.notify_choice_changes(item_name, &before);
            self.emit_value_change(item_name);
        }
        accepted
    }

    pub fn set_input_value_for(
        &self,
        item_name: &str,
        input_id: &str,
        value: impl Into<String>,
    ) -> bool {
        let before = self.snapshot_choice_checked(item_name);
        let mut state_sig = self.state;
        let accepted = state_sig
            .write()
            .set_input_value_for(item_name, input_id, value);
        if accepted {
            self.notify_choice_changes(item_name, &before);
            self.emit_value_change(item_name);
        }
        accepted
    }

    pub(crate) fn sync_controlled_input(&self, item_name: &str, input_id: &str, value: &str) {
        let current = self
            .state
            .peek()
            .input_value_for(item_name, input_id)
            .unwrap_or_default()
            .to_string();
        if current != value {
            let mut state_sig = self.state;
            if let Ok(mut s) = state_sig.try_write() {
                s.set_input_value_for(item_name, input_id, value);
            }
        }
    }

    pub fn go_previous(&self) -> Option<String> {
        let mut state_sig = self.state;
        let next = state_sig.write().go_previous();
        if let Some(ref item_name) = next {
            self.reset_focus_for_step_transition(QuestionnaireFocusOrigin::Fieldset);
            self.emit_item_change(item_name);
            self.flush_pending_focus();
        }
        next
    }

    pub fn go_next(&self) -> QuestionnaireKeyOutcome {
        let mut state_sig = self.state;
        let outcome = state_sig.write().go_next();
        self.apply_outcome(&outcome);
        outcome
    }

    pub fn skip_current(&self) -> QuestionnaireKeyOutcome {
        let active_before = self.state.peek().active_item_name().map(str::to_string);
        let mut state_sig = self.state;
        let outcome = state_sig.write().skip_current();
        if !matches!(outcome, QuestionnaireKeyOutcome::Ignored)
            && let Some(skipped_name) = active_before
            && let Ok(cb_opt) = self.on_skip.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(skipped_name);
        }
        self.apply_outcome(&outcome);
        outcome
    }

    pub fn confirm_current(&self) -> QuestionnaireKeyOutcome {
        let mut state_sig = self.state;
        let outcome = state_sig.write().confirm_current();
        self.apply_outcome(&outcome);
        outcome
    }

    pub fn submit(&self) -> QuestionnaireSubmitOutcome {
        let no_validate = *self.no_validate.peek();
        if !no_validate && !report_element_validity(&self.resolve_root_dom_id()) {
            let active = self
                .state
                .peek()
                .active_item_name()
                .map(str::to_string)
                .unwrap_or_default();
            return QuestionnaireSubmitOutcome::Invalid {
                first_invalid_item: active,
            };
        }

        let mut state_sig = self.state;
        let outcome = state_sig.write().validate_all_and_submit();
        match &outcome {
            QuestionnaireSubmitOutcome::Valid => {
                let data = self.collect_submit_data();
                if let Ok(cb_opt) = self.on_submit.try_read()
                    && let Some(cb) = *cb_opt
                {
                    cb.call(data);
                }
            }
            QuestionnaireSubmitOutcome::Invalid { first_invalid_item } => {
                self.reset_focus_for_step_transition(QuestionnaireFocusOrigin::Fieldset);
                self.emit_item_change(first_invalid_item);
                self.flush_pending_focus();
            }
        }
        outcome
    }

    pub fn reset(&self) {
        let mut state_sig = self.state;
        state_sig.write().reset();
        self.reset_focus_for_step_transition(QuestionnaireFocusOrigin::Fieldset);
        if let Some(active) = state_sig.peek().active_item_name().map(str::to_string) {
            self.emit_item_change(&active);
        }
        if let Ok(cb_opt) = self.on_reset.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(());
        }
        self.flush_pending_focus();
    }

    pub(crate) fn would_consume_repeating_key(&self, intent: QuestionnaireKeyIntent) -> bool {
        let focus_origin = self.focus_origin.peek().clone();
        let is_text = *self.focused_is_text_entry.peek();
        let is_radio = *self.focused_is_radio.peek();
        self.state
            .peek()
            .would_consume_key(intent, &focus_origin, is_text, is_radio)
    }

    pub fn handle_key_intent(&self, intent: QuestionnaireKeyIntent) -> QuestionnaireKeyOutcome {
        let focus_origin = self.focus_origin.peek().clone();
        let is_text = *self.focused_is_text_entry.peek();
        let is_radio = *self.focused_is_radio.peek();
        let input_type = *self.focused_input_type.peek();

        let active_before = self.state.peek().active_item_name().map(str::to_string);
        let choice_before = active_before
            .as_deref()
            .map(|name| self.snapshot_choice_checked(name))
            .unwrap_or_default();

        let mut state_sig = self.state;
        let outcome = state_sig.write().resolve_key_intent(
            intent,
            &focus_origin,
            is_text,
            is_radio,
            input_type,
        );

        if let Some(ref item_name) = active_before
            && matches!(
                outcome,
                QuestionnaireKeyOutcome::ActivatedChoice { .. }
                    | QuestionnaireKeyOutcome::MoveAnswerFocus {
                        select_radio: true,
                        ..
                    }
            )
        {
            self.notify_choice_changes(item_name, &choice_before);
        }

        self.apply_outcome(&outcome);
        outcome
    }

    pub fn active_item_name(&self) -> Option<String> {
        self.state.read().active_item_name().map(str::to_string)
    }

    pub fn root_state(&self) -> QuestionnaireRootState {
        self.state.read().root_state()
    }

    pub fn input_value(&self, item_name: &str) -> String {
        self.state
            .read()
            .input_value(item_name)
            .unwrap_or_default()
            .to_string()
    }

    pub fn input_value_for(&self, item_name: &str, input_id: &str) -> String {
        self.state
            .read()
            .input_value_for(item_name, input_id)
            .unwrap_or_default()
            .to_string()
    }

    pub fn selected_input_values(&self, item_name: &str) -> Vec<String> {
        self.state.read().selected_input_values(item_name)
    }

    pub fn selected_choices(&self, item_name: &str) -> Vec<String> {
        self.state
            .read()
            .selected_choices(item_name)
            .map(|s| s.to_vec())
            .unwrap_or_default()
    }

    pub fn collect_submit_data(&self) -> QuestionnaireSubmitData {
        let state = self.state.peek();
        let mut values = BTreeMap::new();
        for def in state.collection().items() {
            if def.disabled {
                continue;
            }
            let status = state
                .item_state(&def.name)
                .map(|s| s.status)
                .unwrap_or(QuestionnaireItemStatus::Unanswered);
            let choices = state
                .selected_choices(&def.name)
                .map(|s| s.to_vec())
                .unwrap_or_default();
            let inputs = state.selected_input_values(&def.name);
            let input = inputs.first().cloned().unwrap_or_default();
            values.insert(
                def.name.clone(),
                QuestionnaireItemValue {
                    choices,
                    input,
                    inputs,
                    status,
                },
            );
        }
        QuestionnaireSubmitData { values }
    }

    fn apply_outcome(&self, outcome: &QuestionnaireKeyOutcome) {
        match outcome {
            QuestionnaireKeyOutcome::Ignored | QuestionnaireKeyOutcome::Consumed => {}
            QuestionnaireKeyOutcome::ActivatedChoice { item_name, .. } => {
                self.emit_value_change(item_name);
                self.flush_pending_focus();
            }
            QuestionnaireKeyOutcome::MoveAnswerFocus {
                item_name,
                target,
                select_radio,
            } => {
                match target {
                    QuestionnaireAnswerTarget::Choice(val) => {
                        let id = self.resolve_choice_dom_id(item_name, val);
                        focus_element_by_id(&id);
                        self.set_programmatic_focus(
                            QuestionnaireFocusOrigin::Answer(QuestionnaireAnswerTarget::Choice(
                                val.clone(),
                            )),
                            false,
                            *select_radio,
                            None,
                        );
                    }
                    QuestionnaireAnswerTarget::Input(input_id) => {
                        let id = self.resolve_input_dom_id(item_name, input_id);
                        let input_type = self
                            .state
                            .peek()
                            .input_entries(item_name)
                            .and_then(|entries| entries.iter().find(|e| e.id == *input_id))
                            .map(|e| e.input_type);
                        focus_element_by_id(&id);
                        self.set_programmatic_focus(
                            QuestionnaireFocusOrigin::Answer(QuestionnaireAnswerTarget::Input(
                                input_id.clone(),
                            )),
                            true,
                            false,
                            input_type,
                        );
                    }
                }
                if *select_radio {
                    self.emit_value_change(item_name);
                }
            }
            QuestionnaireKeyOutcome::Navigated { item_name } => {
                self.reset_focus_for_step_transition(QuestionnaireFocusOrigin::Fieldset);
                self.emit_item_change(item_name);
                self.flush_pending_focus();
            }
            QuestionnaireKeyOutcome::SubmitRequested => {
                self.submit();
            }
            QuestionnaireKeyOutcome::FocusInvalid { .. } => {
                self.flush_pending_focus();
            }
        }
    }

    fn set_programmatic_focus(
        &self,
        origin: QuestionnaireFocusOrigin,
        is_text_entry: bool,
        is_radio: bool,
        input_type: Option<QuestionnaireInputType>,
    ) {
        let mut ft = self.focused_token;
        ft.set(None);
        let mut fo = self.focus_origin;
        sync_signal(&mut fo, origin);
        let mut te = self.focused_is_text_entry;
        sync_signal(&mut te, is_text_entry);
        let mut rad = self.focused_is_radio;
        sync_signal(&mut rad, is_radio);
        let mut it = self.focused_input_type;
        sync_signal(&mut it, input_type);
    }

    fn emit_item_change(&self, item_name: &str) {
        if let Ok(cb_opt) = self.on_item_change.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(item_name.to_string());
        }
    }

    fn emit_value_change(&self, item_name: &str) {
        let payload = {
            let state = self.state.peek();
            let inputs = state.selected_input_values(item_name);
            let input = inputs.first().cloned().unwrap_or_default();
            QuestionnaireValueChange {
                item: item_name.to_string(),
                choices: state
                    .selected_choices(item_name)
                    .map(|s| s.to_vec())
                    .unwrap_or_default(),
                input,
                inputs,
            }
        };
        if let Ok(cb_opt) = self.on_value_change.try_read()
            && let Some(cb) = *cb_opt
        {
            cb.call(payload);
        }
    }

    fn flush_pending_focus(&self) {
        let mut state_sig = self.state;
        let pending = match state_sig.try_write() {
            Ok(mut s) => s.take_pending_focus(),
            Err(_) => None,
        };
        let Some(target) = pending else {
            return;
        };
        let resolved_target = match target {
            QuestionnaireFocusTarget::Invalid(item_name) => {
                state_sig.peek().first_invalid_focus_target(&item_name)
            }
            other => other,
        };

        match resolved_target {
            QuestionnaireFocusTarget::Item(item_name)
            | QuestionnaireFocusTarget::Invalid(item_name) => {
                let id = self.resolve_item_dom_id(&item_name);
                focus_element_by_id(&id);
                self.set_programmatic_focus(QuestionnaireFocusOrigin::Fieldset, false, false, None);
            }
            QuestionnaireFocusTarget::Choice {
                item_name,
                choice_value,
            } => {
                let id = self.resolve_choice_dom_id(&item_name, &choice_value);
                let is_radio = state_sig
                    .peek()
                    .collection()
                    .item_by_name(&item_name)
                    .is_some_and(|d| !d.multiple);
                focus_element_by_id(&id);
                self.set_programmatic_focus(
                    QuestionnaireFocusOrigin::Answer(QuestionnaireAnswerTarget::Choice(
                        choice_value,
                    )),
                    false,
                    is_radio,
                    None,
                );
            }
            QuestionnaireFocusTarget::Input {
                item_name,
                input_id,
            } => {
                let id = self.resolve_input_dom_id(&item_name, &input_id);
                let input_type = state_sig
                    .peek()
                    .input_entries(&item_name)
                    .and_then(|entries| entries.iter().find(|e| e.id == input_id))
                    .map(|e| e.input_type);
                focus_element_by_id(&id);
                self.set_programmatic_focus(
                    QuestionnaireFocusOrigin::Answer(QuestionnaireAnswerTarget::Input(input_id)),
                    true,
                    false,
                    input_type,
                );
            }
        }
    }
}

/// Context provided by [`super::QuestionnaireRoot`].
#[derive(Clone, Copy, PartialEq)]
pub struct QuestionnaireContext {
    pub runtime: QuestionnaireRuntime,
}

/// Context provided by [`super::QuestionnaireItem`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireItemContext {
    pub name: String,
}

/// Context provided by [`super::QuestionnaireChoice`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionnaireChoiceContext {
    pub value: String,
}

pub fn use_questionnaire_context() -> QuestionnaireContext {
    use_context::<QuestionnaireContext>()
}

pub fn try_use_questionnaire_context() -> Option<QuestionnaireContext> {
    try_consume_context::<QuestionnaireContext>()
}

/// Returns the enclosing [`QuestionnaireRuntime`] handle for consumers.
pub fn use_questionnaire() -> QuestionnaireRuntime {
    use_questionnaire_context().runtime
}

pub fn use_questionnaire_item_context() -> QuestionnaireItemContext {
    use_context::<QuestionnaireItemContext>()
}

pub fn use_questionnaire_choice_context() -> QuestionnaireChoiceContext {
    use_context::<QuestionnaireChoiceContext>()
}
