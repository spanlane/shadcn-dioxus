use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{AttributeValue, Event, IntoAttributeValue, ListenerCallback};
use dioxus::html::PlatformEventData;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::{Attribute, EventHandler, KeyboardEvent, use_hook, use_root_context};

pub use ui_sdk::foundation::compose::{join_classes, join_styles};

/// Lifecycle events whose chained listeners always execute unconditionally,
/// regardless of `prevent_default()`.
const LIFECYCLE_EVENTS: &[&str] = &["onmounted", "onresize", "onvisible"];

/// Configuration controlling invariant attributes and non-cancelable bookkeeping
/// events in [`merge_props_with_config`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MergeConfig<'a> {
    /// Un-namespaced attribute names where `base` wins over `user`
    /// (e.g., `["aria-expanded", "aria-controls", "data-state"]`).
    pub invariant_attrs: &'a [&'a str],
    /// Event attribute names (e.g., `"onpointermove"`) where `base` listeners
    /// still execute even if `user` called `evt.prevent_default()`.
    ///
    /// Lifecycle events (`"onmounted"`, `"onresize"`, `"onvisible"`) always run
    /// all listeners unconditionally without needing to be listed here.
    pub bookkeeping_events: &'a [&'a str],
}

/// Alias matching `monoxus::foundation::compose::MergePropsConfig`.
pub type MergePropsConfig<'a> = MergeConfig<'a>;

fn should_check_default_prevented(name: &str, config: &MergeConfig<'_>) -> bool {
    !LIFECYCLE_EVENTS.contains(&name) && !config.bookkeeping_events.contains(&name)
}

/// Chains two erased Dioxus event listeners so `first` executes before `second`.
///
/// When `check_default_prevented` is `true`, `second` is skipped if `first` called
/// `evt.prevent_default()`. When `false`, `second` runs unconditionally.
pub fn chain_event_listeners(
    first: ListenerCallback,
    second: ListenerCallback,
    check_default_prevented: bool,
) -> ListenerCallback {
    ListenerCallback::<PlatformEventData>::new(move |evt: Event<PlatformEventData>| {
        first.call(evt.clone().into_any());
        if !check_default_prevented || evt.default_action_enabled() {
            second.call(evt.into_any());
        }
    })
    .erase()
}

fn fold_listeners(
    listeners: Vec<ListenerCallback>,
    check_default_prevented: bool,
) -> Option<ListenerCallback> {
    listeners
        .into_iter()
        .reduce(|acc, next| chain_event_listeners(acc, next, check_default_prevented))
}

/// Merges multiple optional whitespace-separated `aria-describedby` strings into a single
/// space-separated deduplicated token string preserving first-seen order.
/// Returns `None` when no non-empty tokens are present.
pub fn merge_aria_describedby<'a>(
    parts: impl IntoIterator<Item = Option<&'a str>>,
) -> Option<String> {
    let mut tokens: Vec<&'a str> = Vec::new();
    for part in parts.into_iter().flatten() {
        for token in part.split_ascii_whitespace() {
            if !token.is_empty() && !tokens.contains(&token) {
                tokens.push(token);
            }
        }
    }
    (!tokens.is_empty()).then(|| tokens.join(" "))
}

enum MergedSlot {
    Class,
    Style,
    AriaDescribedBy,
    Listener {
        name: &'static str,
        namespace: Option<&'static str>,
        volatile: bool,
        base: Vec<ListenerCallback>,
        user: Vec<ListenerCallback>,
    },
    Scalar {
        attr: Attribute,
        from_base: bool,
    },
}

/// Merges primitive-owned `base` attributes with consumer `user` attributes using
/// default [`MergeConfig`].
pub fn merge_props(base: Vec<Attribute>, user: Vec<Attribute>) -> Vec<Attribute> {
    merge_props_with_config(base, user, MergeConfig::default())
}

/// Dioxus 0.8 `Vec<Attribute>` composition layer merging primitive-owned `base`
/// attributes with consumer `user` attributes:
///
/// - Un-namespaced `"class"`: space-joined via [`join_classes`] (`base` first, then `user`).
/// - Un-namespaced `"style"`: semicolon-joined via [`join_styles`] (`base` first, then `user`);
///   preserves `namespace == Some("style")` CSS shorthands.
/// - Un-namespaced `"aria-describedby"`: deduplicated token union via [`merge_aria_describedby`].
/// - `AttributeValue::Listener`: duplicate `(name, namespace)` listeners are chained with
///   `user` running first and `base` running second.
/// - Scalar attributes: `user` overrides `base` unless the un-namespaced name is listed in
///   `config.invariant_attrs` (in which case `base` wins).
/// - `AttributeValue::None` entries are dropped so `user` never strips `base` attributes.
pub fn merge_props_with_config(
    base: Vec<Attribute>,
    user: Vec<Attribute>,
    config: MergeConfig<'_>,
) -> Vec<Attribute> {
    if base.is_empty() && user.is_empty() {
        return Vec::new();
    }

    let mut slots: Vec<MergedSlot> = Vec::with_capacity(base.len() + user.len());
    let mut class_parts: Vec<String> = Vec::new();
    let mut style_parts: Vec<String> = Vec::new();
    let mut describedby_parts: Vec<String> = Vec::new();
    let mut has_class_slot = false;
    let mut has_style_slot = false;
    let mut has_describedby_slot = false;

    for attr in base {
        if matches!(attr.value, AttributeValue::None) {
            continue;
        }

        if attr.namespace.is_none() {
            match (attr.name, attr.value) {
                ("class", AttributeValue::Text(text)) => {
                    class_parts.push(text);
                    if !has_class_slot {
                        slots.push(MergedSlot::Class);
                        has_class_slot = true;
                    }
                    continue;
                }
                ("style", AttributeValue::Text(text)) => {
                    style_parts.push(text);
                    if !has_style_slot {
                        slots.push(MergedSlot::Style);
                        has_style_slot = true;
                    }
                    continue;
                }
                ("aria-describedby", AttributeValue::Text(text)) => {
                    describedby_parts.push(text);
                    if !has_describedby_slot {
                        slots.push(MergedSlot::AriaDescribedBy);
                        has_describedby_slot = true;
                    }
                    continue;
                }
                (name, value) => {
                    push_base_slot(
                        &mut slots,
                        Attribute {
                            name,
                            value,
                            namespace: None,
                            volatile: attr.volatile,
                        },
                    );
                    continue;
                }
            }
        }

        push_base_slot(&mut slots, attr);
    }

    for attr in user {
        if matches!(attr.value, AttributeValue::None) {
            continue;
        }

        if attr.namespace.is_none() {
            match (attr.name, attr.value) {
                ("class", AttributeValue::Text(text)) => {
                    class_parts.push(text);
                    if !has_class_slot {
                        slots.push(MergedSlot::Class);
                        has_class_slot = true;
                    }
                    continue;
                }
                ("style", AttributeValue::Text(text)) => {
                    style_parts.push(text);
                    if !has_style_slot {
                        slots.push(MergedSlot::Style);
                        has_style_slot = true;
                    }
                    continue;
                }
                ("aria-describedby", AttributeValue::Text(text)) => {
                    describedby_parts.push(text);
                    if !has_describedby_slot {
                        slots.push(MergedSlot::AriaDescribedBy);
                        has_describedby_slot = true;
                    }
                    continue;
                }
                (name, value) => {
                    push_user_slot(
                        &mut slots,
                        Attribute {
                            name,
                            value,
                            namespace: None,
                            volatile: attr.volatile,
                        },
                        &config,
                    );
                    continue;
                }
            }
        }

        push_user_slot(&mut slots, attr, &config);
    }

    let mut out = Vec::with_capacity(slots.len());
    for slot in slots {
        match slot {
            MergedSlot::Class => {
                if let Some(merged) = join_classes(class_parts.iter().map(String::as_str)) {
                    out.push(Attribute::new("class", merged, None, false));
                }
            }
            MergedSlot::Style => {
                if let Some(merged) = join_styles(style_parts.iter().map(String::as_str)) {
                    out.push(Attribute::new("style", merged, None, false));
                }
            }
            MergedSlot::AriaDescribedBy => {
                if let Some(merged) =
                    merge_aria_describedby(describedby_parts.iter().map(|s| Some(s.as_str())))
                {
                    out.push(Attribute::new("aria-describedby", merged, None, false));
                }
            }
            MergedSlot::Listener {
                name,
                namespace,
                volatile,
                base,
                user,
            } => {
                let check_dp = should_check_default_prevented(name, &config);
                let user_cb = fold_listeners(user, check_dp);
                let base_cb = fold_listeners(base, check_dp);
                let combined = match (user_cb, base_cb) {
                    (Some(u), Some(b)) => Some(chain_event_listeners(u, b, check_dp)),
                    (Some(u), None) => Some(u),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                };
                if let Some(listener) = combined {
                    out.push(Attribute {
                        name,
                        value: AttributeValue::Listener(listener),
                        namespace,
                        volatile,
                    });
                }
            }
            MergedSlot::Scalar { attr, .. } => {
                out.push(attr);
            }
        }
    }

    out
}

fn push_base_slot(slots: &mut Vec<MergedSlot>, attr: Attribute) {
    match attr.value {
        AttributeValue::Listener(listener) => {
            if let Some(MergedSlot::Listener { base, volatile, .. }) = slots.iter_mut().find(|s| {
                matches!(
                    s,
                    MergedSlot::Listener {
                        name,
                        namespace,
                        ..
                    } if *name == attr.name && *namespace == attr.namespace
                )
            }) {
                base.push(listener);
                *volatile |= attr.volatile;
            } else {
                slots.push(MergedSlot::Listener {
                    name: attr.name,
                    namespace: attr.namespace,
                    volatile: attr.volatile,
                    base: vec![listener],
                    user: Vec::new(),
                });
            }
        }
        _ => {
            if let Some(MergedSlot::Scalar {
                attr: existing,
                from_base,
            }) = slots.iter_mut().find(|s| {
                matches!(
                    s,
                    MergedSlot::Scalar { attr: existing, .. }
                        if existing.name == attr.name && existing.namespace == attr.namespace
                )
            }) {
                *existing = attr;
                *from_base = true;
            } else {
                slots.push(MergedSlot::Scalar {
                    attr,
                    from_base: true,
                });
            }
        }
    }
}

fn push_user_slot(slots: &mut Vec<MergedSlot>, attr: Attribute, config: &MergeConfig<'_>) {
    match attr.value {
        AttributeValue::Listener(listener) => {
            if let Some(MergedSlot::Listener { user, volatile, .. }) = slots.iter_mut().find(|s| {
                matches!(
                    s,
                    MergedSlot::Listener {
                        name,
                        namespace,
                        ..
                    } if *name == attr.name && *namespace == attr.namespace
                )
            }) {
                user.push(listener);
                *volatile |= attr.volatile;
            } else {
                slots.push(MergedSlot::Listener {
                    name: attr.name,
                    namespace: attr.namespace,
                    volatile: attr.volatile,
                    base: Vec::new(),
                    user: vec![listener],
                });
            }
        }
        _ => {
            let is_invariant =
                attr.namespace.is_none() && config.invariant_attrs.contains(&attr.name);
            if let Some(MergedSlot::Scalar {
                attr: existing,
                from_base,
            }) = slots.iter_mut().find(|s| {
                matches!(
                    s,
                    MergedSlot::Scalar { attr: existing, .. }
                        if existing.name == attr.name && existing.namespace == attr.namespace
                )
            }) {
                if is_invariant && *from_base {
                    return;
                }
                *existing = attr;
                *from_base = false;
            } else {
                slots.push(MergedSlot::Scalar {
                    attr,
                    from_base: false,
                });
            }
        }
    }
}

/// Combines optional explicit `class`/`style` props with `#[props(extends = GlobalAttributes)]`
/// into a single consumer attribute list ready for [`merge_props`].
pub fn collect_user_attrs(
    class: Option<String>,
    style: Option<String>,
    mut attributes: Vec<Attribute>,
) -> Vec<Attribute> {
    if class.is_none() && style.is_none() {
        return attributes;
    }
    let mut user = Vec::with_capacity(attributes.len() + 2);
    push_attr_opt(&mut user, "class", class);
    push_attr_opt(&mut user, "style", style);
    user.append(&mut attributes);
    user
}

/// Pushes an optional un-namespaced attribute when `Some` and non-`AttributeValue::None`.
pub fn push_attr_opt<V: IntoAttributeValue<M>, M>(
    attrs: &mut Vec<Attribute>,
    name: &'static str,
    value: Option<V>,
) {
    if let Some(value) = value {
        let attr_value = value.into_value();
        if !matches!(attr_value, AttributeValue::None) {
            attrs.push(Attribute {
                name,
                value: attr_value,
                namespace: None,
                volatile: false,
            });
        }
    }
}

/// Attaches an optional typed `EventHandler<Event<Data>>` to an attribute list as an
/// erased `ListenerCallback<PlatformEventData>`, composing cleanly through [`merge_props`].
pub fn push_event_handler<Data>(
    attrs: &mut Vec<Attribute>,
    name: &'static str,
    handler: Option<EventHandler<Event<Data>>>,
) where
    Data: for<'a> From<&'a PlatformEventData> + 'static,
{
    if let Some(handler) = handler {
        attrs.push(Attribute::new(
            name,
            AttributeValue::Listener(
                ListenerCallback::<PlatformEventData>::new(move |evt| {
                    handler.call(evt.map(|d| Data::from(d)));
                })
                .erase(),
            ),
            None,
            false,
        ));
    }
}

/// Pushes a boolean `data-*` attribute (`""`) when `present` is `true`, omitting it otherwise.
pub fn push_bool_data_attr(attrs: &mut Vec<Attribute>, name: &'static str, present: bool) {
    if present {
        attrs.push(Attribute::new(name, "", None, false));
    }
}

/// Pushes a volatile boolean attribute (e.g. `<input checked>`), ensuring DOM property sync.
pub fn push_volatile_bool_attr(attrs: &mut Vec<Attribute>, name: &'static str, value: bool) {
    attrs.push(Attribute::new(name, value, None, true));
}

/// Pushes a volatile string attribute (e.g. `<input value>`), ensuring DOM property sync.
pub fn push_volatile_string_attr(
    attrs: &mut Vec<Attribute>,
    name: &'static str,
    value: impl Into<String>,
) {
    attrs.push(Attribute::new(name, value.into(), None, true));
}

#[derive(Clone)]
struct StableIdCounter(Rc<Cell<u64>>);

impl StableIdCounter {
    fn next_id(&self) -> String {
        let next = self.0.get();
        self.0.set(next + 1);
        format!("shadcn-prim-{next}")
    }
}

/// Generates a deterministic per-tree stable DOM ID unless `custom_id` is supplied.
pub fn use_stable_id(custom_id: Option<Cow<'static, str>>) -> Cow<'static, str> {
    let counter = use_root_context(|| StableIdCounter(Rc::new(Cell::new(0))));
    let generated = use_hook(|| counter.next_id());

    custom_id.unwrap_or_else(|| Cow::Owned(generated.clone()))
}

/// Returns `true` when `evt` is part of an active IME composition (`is_composing` or `Process` key).
#[inline]
pub fn is_ime_composing_key(evt: &KeyboardEvent) -> bool {
    evt.data().is_composing()
        || matches!(evt.key(), Key::Named(NamedKey::Process))
        || matches!(evt.key(), Key::Character(ref s) if s == "Process")
}

#[cfg(test)]
mod tests {
    use dioxus::core::AttributeValue;
    use dioxus::prelude::Attribute;

    use super::{
        MergeConfig, collect_user_attrs, merge_aria_describedby, merge_props,
        merge_props_with_config, push_attr_opt, push_volatile_bool_attr, push_volatile_string_attr,
    };

    #[test]
    fn merge_props_joins_class_style_and_describedby_and_respects_invariants() {
        let base = vec![
            Attribute::new("class", "base-cls", None, false),
            Attribute::new("style", "color: red;", None, false),
            Attribute::new("aria-describedby", "desc-a desc-b", None, false),
            Attribute::new("data-state", "open", None, false),
            Attribute::new("id", "base-id", None, false),
        ];
        let user = vec![
            Attribute::new("class", "user-cls", None, false),
            Attribute::new("style", "margin: 0", None, false),
            Attribute::new("aria-describedby", "desc-b desc-c", None, false),
            Attribute::new("data-state", "tampered", None, false),
            Attribute::new("id", "user-id", None, false),
        ];

        let merged = merge_props_with_config(
            base,
            user,
            MergeConfig {
                invariant_attrs: &["data-state"],
                bookkeeping_events: &[],
            },
        );

        let find = |name: &str| {
            merged
                .iter()
                .find(|a| a.name == name)
                .map(|a| &a.value)
                .cloned()
        };

        assert_eq!(
            find("class"),
            Some(AttributeValue::Text("base-cls user-cls".into()))
        );
        assert_eq!(
            find("style"),
            Some(AttributeValue::Text("color: red; margin: 0".into()))
        );
        assert_eq!(
            find("aria-describedby"),
            Some(AttributeValue::Text("desc-a desc-b desc-c".into()))
        );
        assert_eq!(
            find("data-state"),
            Some(AttributeValue::Text("open".into()))
        );
        assert_eq!(find("id"), Some(AttributeValue::Text("user-id".into())));
    }

    #[test]
    fn volatile_helpers_set_volatile_flag_and_survive_merge_props() {
        let mut attrs = Vec::new();
        push_volatile_bool_attr(&mut attrs, "checked", true);
        push_volatile_string_attr(&mut attrs, "value", "hello");
        push_attr_opt(&mut attrs, "name", Some("field-a"));

        let merged = merge_props(attrs, collect_user_attrs(Some("u".into()), None, Vec::new()));
        let checked = merged.iter().find(|a| a.name == "checked").unwrap();
        assert!(checked.volatile);
        assert_eq!(checked.value, AttributeValue::Bool(true));

        let value = merged.iter().find(|a| a.name == "value").unwrap();
        assert!(value.volatile);
        assert_eq!(value.value, AttributeValue::Text("hello".into()));
    }

    #[test]
    fn merge_aria_describedby_deduplicates_tokens() {
        assert_eq!(
            merge_aria_describedby([Some("a  b"), None, Some("b c")]),
            Some("a b c".into())
        );
        assert_eq!(merge_aria_describedby([None, Some("   ")]), None);
    }
}
