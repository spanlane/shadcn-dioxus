use std::borrow::Cow;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::compose::{
    collect_user_attrs, is_ime_composing_key, merge_props, push_attr_opt, push_event_handler,
    push_volatile_bool_attr, push_volatile_string_attr, use_stable_id,
};

use super::{
    attrs::QuestionnaireNavButtonAttrs,
    runtime::{
        QuestionnaireChoiceContext, QuestionnaireContext, QuestionnaireItemContext,
        QuestionnaireRuntime, QuestionnaireSubmitData, QuestionnaireValueChange,
        use_questionnaire_choice_context, use_questionnaire_context,
        use_questionnaire_item_context,
    },
    types::{
        ChoiceControlType, QuestionnaireAnswerTarget, QuestionnaireFocusOrigin,
        QuestionnaireInputType, QuestionnaireItemDefinition, QuestionnaireItemStatus,
        QuestionnaireKeyIntent, QuestionnaireKeyOutcome, QuestionnaireShortcutMode,
    },
};

fn translate_questionnaire_key(evt: &KeyboardEvent) -> Option<QuestionnaireKeyIntent> {
    if is_ime_composing_key(evt) {
        return None;
    }
    let mods = evt.modifiers();
    match evt.key() {
        Key::Named(NamedKey::Enter) => {
            if (mods.meta() || mods.ctrl()) && !mods.alt() && !mods.shift() {
                Some(QuestionnaireKeyIntent::ConfirmShortcut)
            } else if !mods.meta() && !mods.ctrl() && !mods.alt() && !mods.shift() {
                Some(QuestionnaireKeyIntent::Enter)
            } else {
                None
            }
        }
        Key::Named(NamedKey::ArrowUp) if !mods.meta() && !mods.ctrl() && !mods.alt() => {
            Some(QuestionnaireKeyIntent::ArrowUp)
        }
        Key::Named(NamedKey::ArrowDown) if !mods.meta() && !mods.ctrl() && !mods.alt() => {
            Some(QuestionnaireKeyIntent::ArrowDown)
        }
        Key::Named(NamedKey::ArrowLeft) if !mods.meta() && !mods.ctrl() && !mods.alt() => {
            Some(QuestionnaireKeyIntent::ArrowLeft)
        }
        Key::Named(NamedKey::ArrowRight) if !mods.meta() && !mods.ctrl() && !mods.alt() => {
            Some(QuestionnaireKeyIntent::ArrowRight)
        }
        Key::Character(ref s)
            if !mods.ctrl() && !mods.meta() && !mods.alt() && s.chars().count() == 1 =>
        {
            s.chars().next().map(QuestionnaireKeyIntent::Shortcut)
        }
        _ => None,
    }
}

fn push_nav_button_attrs(base: &mut Vec<Attribute>, attrs: &QuestionnaireNavButtonAttrs) {
    base.push(Attribute::new("type", attrs.button_type, None, false));
    if attrs.disabled {
        base.push(Attribute::new("disabled", true, None, false));
    }
    if attrs.hidden {
        base.push(Attribute::new("hidden", true, None, false));
    }
    if attrs.inert {
        base.push(Attribute::new("inert", true, None, false));
    }
    push_attr_opt(base, "aria-hidden", attrs.aria_hidden);
    push_attr_opt(base, "aria-keyshortcuts", attrs.aria_keyshortcuts);
    if let Some(tabindex) = attrs.tabindex {
        base.push(Attribute::new("tabindex", tabindex.to_string(), None, false));
    }
    push_attr_opt(base, "data-visible", attrs.data_visible);
    push_attr_opt(base, "data-hidden", attrs.data_hidden);
    push_attr_opt(base, "data-disabled", attrs.data_disabled);
    push_attr_opt(base, "data-status", attrs.data_status);
    push_attr_opt(base, "data-shortcut", attrs.data_shortcut);
}

fn push_nav_focus_handlers(base: &mut Vec<Attribute>, runtime: QuestionnaireRuntime, token: u64) {
    push_event_handler(
        base,
        "onfocus",
        Some(EventHandler::new(move |_evt: FocusEvent| {
            runtime.record_focus(token, QuestionnaireFocusOrigin::Other, false, false, None);
        })),
    );
    push_event_handler(
        base,
        "onblur",
        Some(EventHandler::new(move |_evt: FocusEvent| {
            runtime.clear_focus_if(token);
        })),
    );
}

// ---------------------------------------------------------------------------
// 1. QuestionnaireRoot
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub items: Option<Vec<QuestionnaireItemDefinition>>,
    #[props(default, into)]
    pub item: Option<String>,
    #[props(default, into)]
    pub default_item: Option<String>,
    #[props(default)]
    pub shortcuts: Option<QuestionnaireShortcutMode>,
    #[props(default = true)]
    pub no_validate: bool,
    #[props(default)]
    pub on_item_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<QuestionnaireValueChange>>,
    #[props(default)]
    pub on_submit: Option<EventHandler<QuestionnaireSubmitData>>,
    #[props(default)]
    pub on_skip: Option<EventHandler<String>>,
    #[props(default)]
    pub on_reset: Option<EventHandler<()>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn QuestionnaireRoot(props: QuestionnaireRootProps) -> Element {
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let scope_id = stable_id.into_owned();

    let mut runtime = use_hook(|| {
        QuestionnaireRuntime::new(
            scope_id,
            props.items.clone(),
            props.shortcuts,
            props.default_item.clone(),
            props.item.clone(),
            props.no_validate,
            props.on_item_change,
            props.on_value_change,
            props.on_submit,
            props.on_skip,
            props.on_reset,
        )
    });

    runtime.sync_props(
        props.items.clone(),
        props.shortcuts,
        props.default_item.clone(),
        props.item.clone(),
        props.no_validate,
        props.on_item_change,
        props.on_value_change,
        props.on_submit,
        props.on_skip,
        props.on_reset,
    );
    runtime.register_custom_root_id(props.id.clone());

    use_context_provider(|| QuestionnaireContext { runtime });

    let rels = runtime.relationships.read();
    let attrs = runtime.state.read().root_attrs(&rels);
    let root_id = props.id.clone().unwrap_or_else(|| attrs.id().to_string());

    let mut base = Vec::with_capacity(11);
    base.push(Attribute::new("id", root_id, None, false));
    if attrs.no_validate() {
        base.push(Attribute::new("novalidate", true, None, false));
    }
    push_attr_opt(&mut base, "data-shortcuts", attrs.data_shortcuts());
    base.push(Attribute::new("data-current", attrs.data_current(), None, false));
    base.push(Attribute::new("data-total", attrs.data_total(), None, false));
    push_attr_opt(&mut base, "data-first", attrs.data_first());
    push_attr_opt(&mut base, "data-last", attrs.data_last());

    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if let Some(intent) = translate_questionnaire_key(&evt) {
                if evt.is_auto_repeating()
                    && !matches!(
                        intent,
                        QuestionnaireKeyIntent::ArrowUp | QuestionnaireKeyIntent::ArrowDown
                    )
                {
                    if runtime.would_consume_repeating_key(intent) {
                        evt.prevent_default();
                    }
                    return;
                }
                let outcome = runtime.handle_key_intent(intent);
                if !matches!(outcome, QuestionnaireKeyOutcome::Ignored) {
                    evt.prevent_default();
                }
            }
        })),
    );
    push_event_handler(
        &mut base,
        "onsubmit",
        Some(EventHandler::new(move |evt: FormEvent| {
            evt.prevent_default();
            runtime.submit();
        })),
    );
    push_event_handler(
        &mut base,
        "onreset",
        Some(EventHandler::new(move |_evt: FormEvent| {
            runtime.reset();
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onkeydown", props.on_key_down);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        form {
            ..merged,
            {props.children}
        }
    }
}

// ---------------------------------------------------------------------------
// 2. QuestionnaireProgress
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireProgressProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn QuestionnaireProgress(props: QuestionnaireProgressProps) -> Element {
    let ctx = use_questionnaire_context();
    let runtime = ctx.runtime;
    let rels = runtime.relationships.read();
    let attrs = runtime.state.read().progress_attrs(&rels);
    let progress_id = props.id.clone().unwrap_or_else(|| attrs.id().to_string());

    let mut base = Vec::with_capacity(13);
    base.push(Attribute::new("id", progress_id, None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new("aria-label", attrs.aria_label(), None, false));
    base.push(Attribute::new("aria-live", attrs.aria_live(), None, false));
    push_attr_opt(
        &mut base,
        "aria-valuemin",
        attrs.aria_valuemin.map(|v| v.to_string()),
    );
    push_attr_opt(
        &mut base,
        "aria-valuemax",
        attrs.aria_valuemax.map(|v| v.to_string()),
    );
    push_attr_opt(
        &mut base,
        "aria-valuenow",
        attrs.aria_valuenow.map(|v| v.to_string()),
    );
    push_attr_opt(&mut base, "aria-valuetext", attrs.aria_valuetext.clone());
    base.push(Attribute::new("data-current", attrs.data_current.clone(), None, false));
    base.push(Attribute::new("data-total", attrs.data_total.clone(), None, false));
    push_attr_opt(&mut base, "data-first", attrs.data_first);
    push_attr_opt(&mut base, "data-last", attrs.data_last);

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    let default_text = attrs.default_label().unwrap_or_default().to_string();
    rsx! {
        div {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "{default_text}"
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 3. QuestionnaireItem
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireItemProps {
    #[props(into)]
    pub name: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub multiple: bool,
    #[props(default = false)]
    pub invalid: bool,
    #[props(default)]
    pub default_choices: Option<Vec<String>>,
    #[props(default, into)]
    pub default_input: Option<String>,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_status_change: Option<EventHandler<QuestionnaireItemStatus>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn QuestionnaireItem(props: QuestionnaireItemProps) -> Element {
    let ctx = use_questionnaire_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());

    runtime.register_item(
        token,
        &props.name,
        props.disabled,
        props.required,
        props.multiple,
    );
    runtime.register_custom_item_id(token, &props.name, props.id.clone());

    let registered_name = use_hook(|| CopyValue::new(props.name.clone()));
    if registered_name
        .try_read()
        .is_ok_and(|prev| *prev != props.name)
    {
        let prev_name = registered_name.peek().clone();
        runtime.unregister_custom_item_id(token, &prev_name);
        let mut slot = registered_name;
        slot.set(props.name.clone());
    }
    use_drop(move || {
        if let Ok(name) = registered_name.try_read() {
            runtime.unregister_custom_item_id(token, &name);
        }
        runtime.unregister_item(token);
        runtime.clear_focus_if(token);
    });

    let defaults_applied = use_hook(|| CopyValue::new(false));
    if !defaults_applied.try_read().is_ok_and(|a| *a)
        && (props.default_choices.is_some() || props.default_input.is_some())
    {
        let mut applied = defaults_applied;
        applied.set(true);
        runtime.set_item_defaults(
            &props.name,
            props.default_choices.clone().unwrap_or_default(),
            props.default_input.clone().unwrap_or_default(),
        );
    }

    let last_invalid = use_hook(|| CopyValue::new(false));
    if last_invalid.try_read().is_ok_and(|prev| *prev != props.invalid) {
        let mut slot = last_invalid;
        slot.set(props.invalid);
        runtime.set_item_externally_invalid(&props.name, props.invalid);
    }

    let on_status_cb = use_hook(|| CopyValue::new(props.on_status_change));
    {
        let mut cb_slot = on_status_cb;
        cb_slot.set(props.on_status_change);
    }
    let last_status = use_hook(|| CopyValue::new(Option::<QuestionnaireItemStatus>::None));
    let status_item_name = props.name.clone();
    use_effect(move || {
        let current = runtime
            .state
            .read()
            .item_state(&status_item_name)
            .map(|s| s.status);
        let Some(status) = current else {
            return;
        };
        let prev = *last_status.peek();
        if prev != Some(status) {
            let mut slot = last_status;
            slot.set(Some(status));
            if prev.is_some()
                && let Ok(cb_opt) = on_status_cb.try_read()
                && let Some(cb) = *cb_opt
            {
                cb.call(status);
            }
        }
    });

    use_context_provider(|| QuestionnaireItemContext {
        name: props.name.clone(),
    });

    let rels = runtime.relationships.read();
    let attrs_opt = runtime.state.read().item_attrs(&rels, &props.name);

    let mut base = Vec::with_capacity(17);
    if let Some(attrs) = attrs_opt {
        let item_id = props.id.clone().unwrap_or_else(|| attrs.id().to_string());
        base.push(Attribute::new("id", item_id, None, false));
        push_attr_opt(
            &mut base,
            "aria-describedby",
            attrs.aria_describedby().map(str::to_string),
        );
        push_attr_opt(&mut base, "aria-invalid", attrs.aria_invalid());
        push_attr_opt(
            &mut base,
            "aria-keyshortcuts",
            attrs.aria_keyshortcuts().map(str::to_string),
        );
        if attrs.disabled {
            base.push(Attribute::new("disabled", true, None, false));
        }
        if attrs.hidden {
            base.push(Attribute::new("hidden", true, None, false));
        }
        if attrs.inert {
            base.push(Attribute::new("inert", true, None, false));
        }
        base.push(Attribute::new(
            "tabindex",
            attrs.tabindex.to_string(),
            None,
            false,
        ));
        push_attr_opt(&mut base, "data-active", attrs.data_active);
        push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
        push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
        push_attr_opt(&mut base, "data-multiple", attrs.data_multiple);
        push_attr_opt(&mut base, "data-required", attrs.data_required);
        base.push(Attribute::new("data-status", attrs.data_status, None, false));
    } else {
        let fallback_id = props
            .id
            .clone()
            .unwrap_or_else(|| rels.item_id(&props.name));
        base.push(Attribute::new("id", fallback_id, None, false));
        base.push(Attribute::new("tabindex", "-1", None, false));
    }

    push_event_handler(
        &mut base,
        "onfocus",
        Some(EventHandler::new(move |_evt: FocusEvent| {
            runtime.record_focus(
                token,
                QuestionnaireFocusOrigin::Fieldset,
                false,
                false,
                None,
            );
        })),
    );
    push_event_handler(
        &mut base,
        "onblur",
        Some(EventHandler::new(move |_evt: FocusEvent| {
            runtime.clear_focus_if(token);
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onkeydown", props.on_key_down);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        fieldset {
            ..merged,
            {props.children}
        }
    }
}

// ---------------------------------------------------------------------------
// 4. QuestionnaireTitle
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireTitleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn QuestionnaireTitle(props: QuestionnaireTitleProps) -> Element {
    let ctx = use_questionnaire_context();
    let item_ctx = use_questionnaire_item_context();
    let rels = ctx.runtime.relationships.read();
    let attrs = ctx.runtime.state.read().title_attrs(&rels, &item_ctx.name);
    let title_id = props.id.clone().unwrap_or_else(|| attrs.id().to_string());

    let base = vec![Attribute::new("id", title_id, None, false)];
    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        legend {
            ..merged,
            {props.children}
        }
    }
}

// ---------------------------------------------------------------------------
// 5. QuestionnaireDescription
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireDescriptionProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn QuestionnaireDescription(props: QuestionnaireDescriptionProps) -> Element {
    let ctx = use_questionnaire_context();
    let item_ctx = use_questionnaire_item_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());

    let registered = use_hook(|| CopyValue::new(false));
    if !registered.try_read().is_ok_and(|v| *v) {
        let mut r = registered;
        r.set(true);
        runtime.register_description(&item_ctx.name, token);
    }
    let name_for_drop = item_ctx.name.clone();
    use_drop(move || {
        runtime.unregister_description(&name_for_drop, token);
    });

    let rels = runtime.relationships.read();
    let attrs = runtime.state.read().description_attrs(&rels, &item_ctx.name);
    let desc_id = props.id.clone().unwrap_or_else(|| attrs.id().to_string());

    let base = vec![Attribute::new("id", desc_id, None, false)];
    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        p {
            ..merged,
            {props.children}
        }
    }
}

// ---------------------------------------------------------------------------
// 6. QuestionnaireChoices
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireChoicesProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn QuestionnaireChoices(props: QuestionnaireChoicesProps) -> Element {
    let ctx = use_questionnaire_context();
    let attrs = ctx.runtime.state.read().choices_attrs();

    let mut base = Vec::with_capacity(2);
    push_attr_opt(&mut base, "id", props.id.clone());
    push_attr_opt(&mut base, "data-shortcuts", attrs.data_shortcuts());

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

// ---------------------------------------------------------------------------
// 7. QuestionnaireChoice
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireChoiceProps {
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub checked: Option<bool>,
    #[props(default)]
    pub default_checked: Option<bool>,
    #[props(default)]
    pub on_change: Option<EventHandler<bool>>,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn QuestionnaireChoice(props: QuestionnaireChoiceProps) -> Element {
    let ctx = use_questionnaire_context();
    let item_ctx = use_questionnaire_item_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());

    runtime.register_choice(token, &item_ctx.name, &props.value, props.disabled);
    runtime.register_choice_on_change(token, &item_ctx.name, &props.value, props.on_change);

    use_drop(move || {
        runtime.unregister_choice_on_change(token);
        runtime.unregister_choice(token);
    });

    let default_checked_applied = use_hook(|| CopyValue::new(false));
    if props.checked.is_none()
        && !default_checked_applied.try_read().is_ok_and(|a| *a)
        && props.default_checked == Some(true)
    {
        let mut applied = default_checked_applied;
        applied.set(true);
        runtime.sync_controlled_choice(&item_ctx.name, &props.value, true);
    }

    if let Some(controlled_checked) = props.checked {
        runtime.sync_controlled_choice(&item_ctx.name, &props.value, controlled_checked);
    }

    use_context_provider(|| QuestionnaireChoiceContext {
        value: props.value.clone(),
    });

    let rels = runtime.relationships.read();
    let attrs_opt = runtime
        .state
        .read()
        .choice_attrs(&rels, &item_ctx.name, &props.value);

    let mut base = Vec::with_capacity(8);
    push_attr_opt(&mut base, "id", props.id.clone());
    if let Some(attrs) = attrs_opt {
        let html_for = runtime.resolve_choice_dom_id(&item_ctx.name, &props.value);
        base.push(Attribute::new("for", html_for, None, false));
        push_attr_opt(&mut base, "data-checked", attrs.data_checked);
        push_attr_opt(&mut base, "data-unchecked", attrs.data_unchecked);
        push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
        push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
        push_attr_opt(&mut base, "data-shortcut", attrs.data_shortcut);
        base.push(Attribute::new("data-type", attrs.data_type, None, false));
    }

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        label {
            ..merged,
            {props.children}
        }
    }
}

// ---------------------------------------------------------------------------
// 8. QuestionnaireChoiceInput
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireChoiceInputProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_change: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn QuestionnaireChoiceInput(props: QuestionnaireChoiceInputProps) -> Element {
    let ctx = use_questionnaire_context();
    let item_ctx = use_questionnaire_item_context();
    let choice_ctx = use_questionnaire_choice_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());

    runtime.register_custom_choice_id(token, &item_ctx.name, &choice_ctx.value, props.id.clone());
    let drop_item = item_ctx.name.clone();
    let drop_val = choice_ctx.value.clone();
    use_drop(move || {
        runtime.unregister_custom_choice_id(token, &drop_item, &drop_val);
        runtime.clear_focus_if(token);
    });

    let rels = runtime.relationships.read();
    let attrs_opt = runtime
        .state
        .read()
        .choice_input_attrs(&rels, &item_ctx.name, &choice_ctx.value);

    let mut base = Vec::with_capacity(18);
    let is_radio = attrs_opt
        .as_ref()
        .is_some_and(|a| a.control_type() == ChoiceControlType::Radio);

    if let Some(attrs) = attrs_opt {
        let input_id = props.id.clone().unwrap_or_else(|| attrs.id().to_string());
        base.push(Attribute::new("id", input_id, None, false));
        base.push(Attribute::new("type", attrs.input_type, None, false));
        push_attr_opt(&mut base, "name", attrs.name);
        base.push(Attribute::new("value", attrs.value, None, false));
        push_volatile_bool_attr(&mut base, "checked", attrs.checked);
        if attrs.disabled {
            base.push(Attribute::new("disabled", true, None, false));
        }
        if attrs.required {
            base.push(Attribute::new("required", true, None, false));
        }
        push_attr_opt(&mut base, "aria-invalid", attrs.aria_invalid);
        push_attr_opt(&mut base, "aria-keyshortcuts", attrs.aria_keyshortcuts);
        push_attr_opt(&mut base, "data-checked", attrs.data_checked);
        push_attr_opt(&mut base, "data-unchecked", attrs.data_unchecked);
        push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
        push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
        push_attr_opt(&mut base, "data-shortcut", attrs.data_shortcut);
        base.push(Attribute::new("data-type", attrs.data_type, None, false));
    }

    let item_name_change = item_ctx.name.clone();
    let choice_val_change = choice_ctx.value.clone();
    push_event_handler(
        &mut base,
        "onchange",
        Some(EventHandler::new(move |evt: FormEvent| {
            let next_checked = if is_radio { true } else { evt.checked() };
            runtime.select_choice(&item_name_change, &choice_val_change, next_checked);
        })),
    );

    let choice_val_focus = choice_ctx.value.clone();
    push_event_handler(
        &mut base,
        "onfocus",
        Some(EventHandler::new(move |_evt: FocusEvent| {
            runtime.record_focus(
                token,
                QuestionnaireFocusOrigin::Answer(QuestionnaireAnswerTarget::Choice(
                    choice_val_focus.clone(),
                )),
                false,
                is_radio,
                None,
            );
        })),
    );
    push_event_handler(
        &mut base,
        "onblur",
        Some(EventHandler::new(move |_evt: FocusEvent| {
            runtime.clear_focus_if(token);
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onchange", props.on_change);
    push_event_handler(&mut user, "onfocus", props.on_focus);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        input {
            ..merged,
        }
    }
}

// ---------------------------------------------------------------------------
// 9. QuestionnaireChoiceLabel
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireChoiceLabelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

#[component]
pub fn QuestionnaireChoiceLabel(props: QuestionnaireChoiceLabelProps) -> Element {
    let ctx = use_questionnaire_context();
    let item_ctx = use_questionnaire_item_context();
    let choice_ctx = use_questionnaire_choice_context();

    let attrs_opt = ctx
        .runtime
        .state
        .read()
        .choice_label_attrs(&item_ctx.name, &choice_ctx.value);

    let mut base = Vec::with_capacity(2);
    push_attr_opt(&mut base, "id", props.id.clone());
    if let Some(attrs) = attrs_opt {
        push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
    }

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}

// ---------------------------------------------------------------------------
// 10. QuestionnaireChoiceShortcut
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireChoiceShortcutProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn QuestionnaireChoiceShortcut(props: QuestionnaireChoiceShortcutProps) -> Element {
    let ctx = use_questionnaire_context();
    let item_ctx = use_questionnaire_item_context();
    let choice_ctx = use_questionnaire_choice_context();

    let attrs_opt = ctx
        .runtime
        .state
        .read()
        .choice_shortcut_attrs(&item_ctx.name, &choice_ctx.value);

    let mut base = Vec::with_capacity(4);
    push_attr_opt(&mut base, "id", props.id.clone());
    let shortcut_text = if let Some(attrs) = attrs_opt {
        if attrs.aria_hidden {
            base.push(Attribute::new("aria-hidden", "true", None, false));
        }
        if attrs.hidden {
            base.push(Attribute::new("hidden", true, None, false));
        }
        push_attr_opt(&mut base, "data-shortcut", attrs.data_shortcut.clone());
        attrs.shortcut().unwrap_or_default().to_string()
    } else {
        base.push(Attribute::new("aria-hidden", "true", None, false));
        base.push(Attribute::new("hidden", true, None, false));
        String::new()
    };

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        span {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "{shortcut_text}"
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 11. QuestionnaireInput
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireInputProps {
    #[props(default = QuestionnaireInputType::Text)]
    pub r#type: QuestionnaireInputType,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_input: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_change: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[component]
pub fn QuestionnaireInput(props: QuestionnaireInputProps) -> Element {
    let ctx = use_questionnaire_context();
    let item_ctx = use_questionnaire_item_context();
    let runtime = ctx.runtime;
    let input_type = props.r#type;
    let token = use_hook(|| runtime.allocate_token());

    let input_id = runtime.register_input(
        token,
        &item_ctx.name,
        input_type,
        props.disabled,
        props.default_value.as_deref(),
    );
    runtime.register_custom_input_id(token, &item_ctx.name, &input_id, props.id.clone());

    let drop_item = item_ctx.name.clone();
    let drop_input_id = input_id.clone();
    use_drop(move || {
        runtime.unregister_custom_input_id(token, &drop_item, &drop_input_id);
        runtime.unregister_input(token);
        runtime.clear_focus_if(token);
    });

    let default_applied = use_hook(|| CopyValue::new(false));
    if props.value.is_none()
        && !default_applied.try_read().is_ok_and(|a| *a)
        && let Some(ref dv) = props.default_value
    {
        let mut applied = default_applied;
        applied.set(true);
        runtime.set_input_default_for(&item_ctx.name, &input_id, dv.clone());
    }

    if let Some(ref controlled_value) = props.value {
        runtime.sync_controlled_input(&item_ctx.name, &input_id, controlled_value);
    }

    let rels = runtime.relationships.read();
    let attrs_opt =
        runtime
            .state
            .read()
            .input_attrs_for(&rels, &item_ctx.name, &input_id, input_type);
    let current_value = props
        .value
        .clone()
        .unwrap_or_else(|| runtime.input_value_for(&item_ctx.name, &input_id));

    let mut base = Vec::with_capacity(16);
    if let Some(attrs) = attrs_opt {
        let dom_id = props.id.clone().unwrap_or_else(|| attrs.id().to_string());
        base.push(Attribute::new("id", dom_id, None, false));
        base.push(Attribute::new("type", attrs.input_type, None, false));
        push_attr_opt(&mut base, "name", attrs.name);
        push_attr_opt(&mut base, "form", attrs.form);
        push_volatile_string_attr(&mut base, "value", current_value);
        push_attr_opt(&mut base, "placeholder", props.placeholder.clone());
        if attrs.disabled {
            base.push(Attribute::new("disabled", true, None, false));
        }
        push_attr_opt(&mut base, "aria-invalid", attrs.aria_invalid);
        push_attr_opt(&mut base, "aria-keyshortcuts", attrs.aria_keyshortcuts);
        push_attr_opt(&mut base, "data-filled", attrs.data_filled);
        push_attr_opt(&mut base, "data-empty", attrs.data_empty);
        push_attr_opt(&mut base, "data-disabled", attrs.data_disabled);
        push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
    }

    let item_name_input = item_ctx.name.clone();
    let input_id_for_input = input_id.clone();
    push_event_handler(
        &mut base,
        "oninput",
        Some(EventHandler::new(move |evt: FormEvent| {
            runtime.set_input_value_for(&item_name_input, &input_id_for_input, evt.value());
        })),
    );

    let input_id_for_focus = input_id;
    push_event_handler(
        &mut base,
        "onfocus",
        Some(EventHandler::new(move |_evt: FocusEvent| {
            runtime.record_focus(
                token,
                QuestionnaireFocusOrigin::Answer(QuestionnaireAnswerTarget::Input(
                    input_id_for_focus.clone(),
                )),
                true,
                false,
                Some(input_type),
            );
        })),
    );
    push_event_handler(
        &mut base,
        "onblur",
        Some(EventHandler::new(move |_evt: FocusEvent| {
            runtime.clear_focus_if(token);
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "oninput", props.on_input);
    push_event_handler(&mut user, "onchange", props.on_change);
    push_event_handler(&mut user, "onfocus", props.on_focus);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        input {
            ..merged,
        }
    }
}

// ---------------------------------------------------------------------------
// 12. QuestionnaireError
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireErrorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn QuestionnaireError(props: QuestionnaireErrorProps) -> Element {
    let ctx = use_questionnaire_context();
    let item_ctx = use_questionnaire_item_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());

    let registered = use_hook(|| CopyValue::new(false));
    if !registered.try_read().is_ok_and(|v| *v) {
        let mut r = registered;
        r.set(true);
        runtime.register_error(&item_ctx.name, token);
    }
    let name_for_drop = item_ctx.name.clone();
    use_drop(move || {
        runtime.unregister_error(&name_for_drop, token);
    });

    let rels = runtime.relationships.read();
    let attrs_opt = runtime.state.read().error_attrs(&rels, &item_ctx.name);

    let mut base = Vec::with_capacity(5);
    let default_message = if let Some(attrs) = attrs_opt {
        let err_id = props.id.clone().unwrap_or_else(|| attrs.id().to_string());
        base.push(Attribute::new("id", err_id, None, false));
        push_attr_opt(&mut base, "role", attrs.role);
        if attrs.hidden {
            base.push(Attribute::new("hidden", true, None, false));
        }
        push_attr_opt(&mut base, "data-invalid", attrs.data_invalid);
        attrs.default_message
    } else {
        let fallback_id = props
            .id
            .clone()
            .unwrap_or_else(|| rels.error_id(&item_ctx.name));
        base.push(Attribute::new("id", fallback_id, None, false));
        base.push(Attribute::new("hidden", true, None, false));
        ""
    };

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        p {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "{default_message}"
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 13. QuestionnairePrevious
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnairePreviousProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn QuestionnairePrevious(props: QuestionnairePreviousProps) -> Element {
    let ctx = use_questionnaire_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());
    use_drop(move || runtime.clear_focus_if(token));

    let attrs = runtime.state.read().previous_attrs(props.disabled);

    let mut base = Vec::with_capacity(16);
    push_attr_opt(&mut base, "id", props.id.clone());
    push_nav_button_attrs(&mut base, &attrs.0);
    push_nav_focus_handlers(&mut base, runtime, token);

    let is_disabled = props.disabled;
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |_evt: MouseEvent| {
            if !is_disabled {
                runtime.go_previous();
            }
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onclick", props.on_click);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "Previous"
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 14. QuestionnaireSkip
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireSkipProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn QuestionnaireSkip(props: QuestionnaireSkipProps) -> Element {
    let ctx = use_questionnaire_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());
    use_drop(move || runtime.clear_focus_if(token));

    let attrs = runtime.state.read().skip_attrs(props.disabled);

    let mut base = Vec::with_capacity(16);
    push_attr_opt(&mut base, "id", props.id.clone());
    push_nav_button_attrs(&mut base, &attrs.0);
    push_nav_focus_handlers(&mut base, runtime, token);

    let is_disabled = props.disabled;
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |_evt: MouseEvent| {
            if !is_disabled {
                runtime.skip_current();
            }
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onclick", props.on_click);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "Skip"
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 15. QuestionnaireNext
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireNextProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn QuestionnaireNext(props: QuestionnaireNextProps) -> Element {
    let ctx = use_questionnaire_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());
    use_drop(move || runtime.clear_focus_if(token));

    let attrs = runtime.state.read().next_attrs(props.disabled);

    let mut base = Vec::with_capacity(16);
    push_attr_opt(&mut base, "id", props.id.clone());
    push_nav_button_attrs(&mut base, &attrs.0);
    push_nav_focus_handlers(&mut base, runtime, token);

    let is_disabled = props.disabled;
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |_evt: MouseEvent| {
            if !is_disabled {
                runtime.go_next();
            }
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onclick", props.on_click);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "Next"
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 16. QuestionnaireSubmit
// ---------------------------------------------------------------------------

#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireSubmitProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

#[component]
pub fn QuestionnaireSubmit(props: QuestionnaireSubmitProps) -> Element {
    let ctx = use_questionnaire_context();
    let runtime = ctx.runtime;
    let token = use_hook(|| runtime.allocate_token());
    use_drop(move || runtime.clear_focus_if(token));

    let attrs = runtime.state.read().submit_attrs(props.disabled);

    let mut base = Vec::with_capacity(16);
    push_attr_opt(&mut base, "id", props.id.clone());
    push_nav_button_attrs(&mut base, &attrs.0);
    push_nav_focus_handlers(&mut base, runtime, token);

    let is_disabled = props.disabled;
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |evt: MouseEvent| {
            if !is_disabled {
                evt.prevent_default();
                runtime.submit();
            }
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onclick", props.on_click);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            if let Some(children) = props.children {
                {children}
            } else {
                "Submit"
            }
        }
    }
}
