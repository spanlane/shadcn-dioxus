use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use oxidase::WatcherGuard;

use crate::compose::{
    collect_user_attrs, merge_props, push_attr_opt, push_event_handler, use_stable_id,
};

use super::runtime::{
    MessageScrollerContext, MessageScrollerProviderConfig, MessageScrollerRootConfig,
    try_use_message_scroller_context, use_message_scroller_context, use_message_scroller_runtime,
};
use super::types::{
    ButtonDirection, DefaultScrollPosition, MessageScrollerVisibilityState, ScrollBehavior,
    ScrollOptions,
};

fn keyboard_event_to_scroll_key(key: &Key) -> Option<&'static str> {
    match key {
        Key::Named(NamedKey::ArrowUp) => Some("ArrowUp"),
        Key::Named(NamedKey::ArrowDown) => Some("ArrowDown"),
        Key::Named(NamedKey::Home) => Some("Home"),
        Key::Named(NamedKey::End) => Some("End"),
        Key::Named(NamedKey::PageUp) => Some("PageUp"),
        Key::Named(NamedKey::PageDown) => Some("PageDown"),
        Key::Character(s) if s == " " || s == "Space" || s == "Spacebar" => Some(" "),
        _ => None,
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerProviderProps {
    #[props(default, into)]
    pub auto_scroll: Option<bool>,
    #[props(default)]
    pub default_scroll_position: Option<DefaultScrollPosition>,
    #[props(default)]
    pub scroll_edge_threshold: Option<f64>,
    #[props(default)]
    pub scroll_previous_item_peek: Option<f64>,
    #[props(default)]
    pub scroll_margin: Option<f64>,
    #[props(default)]
    pub on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    pub children: Element,
}

/// Optional provider that shares a [`super::MessageScrollerRuntime`] across a
/// sibling [`MessageScrollerRoot`] and external controls (e.g., buttons or
/// transcript indicators).
#[component]
pub fn MessageScrollerProvider(props: MessageScrollerProviderProps) -> Element {
    let runtime = use_message_scroller_runtime();
    use_context_provider(|| MessageScrollerContext { runtime });

    runtime.configure_provider(
        MessageScrollerProviderConfig {
            auto_scroll: props.auto_scroll,
            default_scroll_position: props.default_scroll_position,
            scroll_edge_threshold: props.scroll_edge_threshold,
            scroll_previous_item_peek: props.scroll_previous_item_peek,
            scroll_margin: props.scroll_margin,
        },
        props.on_visibility_change,
    );

    props.children
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub auto_scroll: Option<bool>,
    #[props(default = Some(DefaultScrollPosition::End))]
    pub default_scroll_position: Option<DefaultScrollPosition>,
    #[props(default)]
    pub scroll_edge_threshold: Option<f64>,
    #[props(default)]
    pub scroll_previous_item_peek: Option<f64>,
    #[props(default)]
    pub scroll_margin: Option<f64>,
    #[props(default, into)]
    pub preserve_scroll_on_prepend: Option<bool>,
    #[props(default)]
    pub on_visibility_change: Option<EventHandler<MessageScrollerVisibilityState>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Root container for a message scroller. Reuses an enclosing
/// [`MessageScrollerProvider`] context if present, or creates its own.
#[component]
pub fn MessageScrollerRoot(props: MessageScrollerRootProps) -> Element {
    let inherited = use_hook(try_use_message_scroller_context);
    let own_runtime = use_message_scroller_runtime();
    let runtime = inherited.map(|ctx| ctx.runtime).unwrap_or(own_runtime);
    use_context_provider(|| MessageScrollerContext { runtime });

    runtime.configure_root(
        MessageScrollerRootConfig {
            auto_scroll: props.auto_scroll,
            default_scroll_position: props.default_scroll_position,
            scroll_edge_threshold: props.scroll_edge_threshold,
            scroll_previous_item_peek: props.scroll_previous_item_peek,
            scroll_margin: props.scroll_margin,
            preserve_scroll_on_prepend: props.preserve_scroll_on_prepend,
        },
        props.on_visibility_change,
    );

    let attrs = runtime.state.read().root_attrs();
    let mut base = Vec::with_capacity(5);
    push_attr_opt(&mut base, "id", props.id.clone());
    push_attr_opt(&mut base, "data-scrollable", attrs.data_scrollable());
    push_attr_opt(&mut base, "data-autoscrolling", attrs.data_autoscrolling());
    push_attr_opt(&mut base, "data-pending-scroll", attrs.data_pending_scroll());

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

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerViewportProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub preserve_scroll_on_prepend: Option<bool>,
    #[props(default)]
    pub on_scroll: Option<EventHandler<ScrollEvent>>,
    #[props(default)]
    pub on_wheel: Option<EventHandler<WheelEvent>>,
    #[props(default)]
    pub on_pointer_down: Option<EventHandler<PointerEvent>>,
    #[props(default)]
    pub on_touch_move: Option<EventHandler<TouchEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Scrollable region that owns viewport measurement, user scroll intent
/// detection, and imperative scroll command execution.
#[component]
pub fn MessageScrollerViewport(props: MessageScrollerViewportProps) -> Element {
    let ctx = use_message_scroller_context();
    let runtime = ctx.runtime;
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let viewport_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("message-scroller-viewport-{}", stable_id));

    runtime.register_viewport(viewport_id.clone());
    if props.preserve_scroll_on_prepend.is_some() {
        runtime.set_viewport_preserve_scroll_on_prepend(props.preserve_scroll_on_prepend);
    }

    let mut mounted_rev = use_signal(|| 0_u64);
    #[cfg(not(target_arch = "wasm32"))]
    let scroll_guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));
    let resize_guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    use_effect(use_reactive((&viewport_id, &mounted_rev()), {
        #[cfg(not(target_arch = "wasm32"))]
        let scroll_guard_cell = Rc::clone(&scroll_guard_cell);
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        move |(vid, _rev)| {
            runtime.schedule_content_change();

            #[cfg(not(target_arch = "wasm32"))]
            {
                let rt_scroll = runtime;
                let next_scroll = crate::dom::start_element_scroll_monitor(&vid, move || {
                    rt_scroll.handle_viewport_scroll();
                });
                let prev_scroll =
                    std::mem::replace(&mut *scroll_guard_cell.borrow_mut(), next_scroll);
                prev_scroll.stop();
            }

            let rt_resize = runtime;
            let next_resize = crate::dom::start_resize_monitor(&vid, move || {
                rt_resize.schedule_coalesced_resize();
            });
            let prev_resize = std::mem::replace(&mut *resize_guard_cell.borrow_mut(), next_resize);
            prev_resize.stop();
        }
    }));

    use_drop({
        #[cfg(not(target_arch = "wasm32"))]
        let scroll_guard_cell = Rc::clone(&scroll_guard_cell);
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        move || {
            #[cfg(not(target_arch = "wasm32"))]
            std::mem::replace(&mut *scroll_guard_cell.borrow_mut(), WatcherGuard::noop()).stop();
            std::mem::replace(&mut *resize_guard_cell.borrow_mut(), WatcherGuard::noop()).stop();
        }
    });

    let attrs = runtime.state.read().viewport_attrs();
    let mut base = Vec::with_capacity(12);
    base.push(Attribute::new("id", viewport_id, None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new("aria-label", attrs.aria_label(), None, false));
    base.push(Attribute::new(
        "tabindex",
        attrs.tabindex().to_string(),
        None,
        false,
    ));
    push_attr_opt(&mut base, "data-scrollable", attrs.data_scrollable());
    push_attr_opt(&mut base, "data-autoscrolling", attrs.data_autoscrolling());
    push_attr_opt(&mut base, "data-pending-scroll", attrs.data_pending_scroll());

    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |evt: MountedEvent| {
            runtime.set_viewport_mounted(evt.data());
            mounted_rev += 1;
        })),
    );
    #[cfg(target_arch = "wasm32")]
    push_event_handler(
        &mut base,
        "onscroll",
        Some(EventHandler::new(move |_evt: ScrollEvent| {
            runtime.handle_viewport_scroll();
        })),
    );
    push_event_handler(
        &mut base,
        "onwheel",
        Some(EventHandler::new(move |_evt: WheelEvent| {
            runtime.handle_user_scroll_intent();
        })),
    );
    push_event_handler(
        &mut base,
        "ontouchmove",
        Some(EventHandler::new(move |_evt: TouchEvent| {
            runtime.handle_user_scroll_intent();
        })),
    );
    push_event_handler(
        &mut base,
        "onkeydown",
        Some(EventHandler::new(move |evt: KeyboardEvent| {
            if let Some(key_str) = keyboard_event_to_scroll_key(&evt.key()) {
                runtime.handle_viewport_keydown(key_str);
            }
        })),
    );

    let mut user = collect_user_attrs(props.class, props.style, props.attributes);
    push_event_handler(&mut user, "onscroll", props.on_scroll);
    push_event_handler(&mut user, "onwheel", props.on_wheel);
    push_event_handler(&mut user, "onpointerdown", props.on_pointer_down);
    push_event_handler(&mut user, "ontouchmove", props.on_touch_move);
    push_event_handler(&mut user, "onkeydown", props.on_key_down);
    push_event_handler(&mut user, "onmounted", props.on_mounted);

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

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub spacer_class_name: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Live transcript log container (`role="log"`, `aria-relevant="additions"`)
/// that renders children followed by the internal tail spacer.
#[component]
pub fn MessageScrollerContent(props: MessageScrollerContentProps) -> Element {
    let ctx = use_message_scroller_context();
    let runtime = ctx.runtime;
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let content_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("message-scroller-content-{}", stable_id));

    runtime.register_content(content_id.clone());

    let mut mounted_rev = use_signal(|| 0_u64);
    let resize_guard_cell = use_hook(|| Rc::new(RefCell::new(WatcherGuard::noop())));

    use_effect(use_reactive((&content_id, &mounted_rev(), &runtime.items_rev()), {
        move |(_cid, _mrev, _irev)| {
            runtime.schedule_content_change();
        }
    }));

    use_effect(use_reactive((&content_id, &mounted_rev()), {
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        move |(cid, _mrev)| {
            let rt_resize = runtime;
            let next_guard = crate::dom::start_resize_monitor(&cid, move || {
                rt_resize.schedule_coalesced_resize();
            });
            let prev = std::mem::replace(&mut *resize_guard_cell.borrow_mut(), next_guard);
            prev.stop();
        }
    }));

    use_drop({
        let resize_guard_cell = Rc::clone(&resize_guard_cell);
        move || {
            std::mem::replace(&mut *resize_guard_cell.borrow_mut(), WatcherGuard::noop()).stop();
        }
    });

    let attrs = runtime.state.read().content_attrs();
    let spacer = runtime.state.read().spacer_attrs();
    let spacer_style = spacer.inline_style();

    let mut base = Vec::with_capacity(5);
    base.push(Attribute::new("id", content_id, None, false));
    base.push(Attribute::new("role", attrs.role(), None, false));
    base.push(Attribute::new(
        "aria-relevant",
        attrs.aria_relevant(),
        None,
        false,
    ));
    push_event_handler(
        &mut base,
        "onmounted",
        Some(EventHandler::new(move |_evt: MountedEvent| {
            mounted_rev += 1;
        })),
    );

    let user = collect_user_attrs(props.class, props.style, props.attributes);
    let merged = merge_props(base, user);

    if let Some(child) = props.child {
        return child.call(merged);
    }

    let mut spacer_attrs = Vec::with_capacity(5);
    spacer_attrs.push(Attribute::new("aria-hidden", spacer.aria_hidden(), None, false));
    spacer_attrs.push(Attribute::new(
        "data-message-scroller-spacer",
        spacer.data_message_scroller_spacer(),
        None,
        false,
    ));
    if spacer.is_hidden() {
        spacer_attrs.push(Attribute::new("hidden", true, None, false));
    }
    push_attr_opt(&mut spacer_attrs, "class", props.spacer_class_name.clone());
    spacer_attrs.push(Attribute::new("style", spacer_style, None, false));

    rsx! {
        div {
            ..merged,
            {props.children}
            div {
                ..spacer_attrs,
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerItemProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub message_id: Option<String>,
    #[props(default = false)]
    pub scroll_anchor: bool,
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

/// Individual transcript item row that registers `message_id` and
/// `scroll_anchor` metadata with the scroller runtime.
#[component]
pub fn MessageScrollerItem(props: MessageScrollerItemProps) -> Element {
    let ctx = use_message_scroller_context();
    let runtime = ctx.runtime;
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let dom_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("message-scroller-item-{}", stable_id));

    runtime.register_item(dom_id.clone(), props.message_id.clone(), props.scroll_anchor);

    let dom_id_for_drop = dom_id.clone();
    use_drop(move || {
        runtime.unregister_item(&dom_id_for_drop);
    });

    let attrs = runtime
        .state
        .read()
        .item_attrs(props.message_id.clone(), props.scroll_anchor);

    let mut base = Vec::with_capacity(4);
    base.push(Attribute::new("id", dom_id, None, false));
    push_attr_opt(
        &mut base,
        "data-message-id",
        attrs.data_message_id().map(str::to_string),
    );
    base.push(Attribute::new(
        "data-scroll-anchor",
        attrs.data_scroll_anchor(),
        None,
        false,
    ));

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

#[derive(Props, Clone, PartialEq)]
pub struct MessageScrollerButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default = ButtonDirection::End)]
    pub direction: ButtonDirection,
    #[props(default = ScrollBehavior::Smooth)]
    pub behavior: ScrollBehavior,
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
    pub children: Element,
}

/// Jump button targeting either the start or end edge of the transcript.
#[component]
pub fn MessageScrollerButton(props: MessageScrollerButtonProps) -> Element {
    let ctx = use_message_scroller_context();
    let runtime = ctx.runtime;
    let direction = props.direction;
    let behavior = props.behavior;
    let stable_id = use_stable_id(props.id.clone().map(Cow::Owned));
    let btn_id = props
        .id
        .clone()
        .unwrap_or_else(|| format!("message-scroller-button-{}", stable_id));

    let attrs = runtime.state.read().button_attrs(direction);

    let mut base = Vec::with_capacity(8);
    base.push(Attribute::new("id", btn_id.clone(), None, false));
    base.push(Attribute::new("type", attrs.button_type(), None, false));
    base.push(Attribute::new(
        "data-active",
        attrs.data_active(),
        None,
        false,
    ));
    base.push(Attribute::new(
        "data-direction",
        attrs.data_direction(),
        None,
        false,
    ));
    if let Some(tabindex) = attrs.tabindex() {
        base.push(Attribute::new("tabindex", tabindex.to_string(), None, false));
    }
    if attrs.is_inert() {
        base.push(Attribute::new("inert", true, None, false));
    }

    let btn_id_for_click = btn_id;
    push_event_handler(
        &mut base,
        "onclick",
        Some(EventHandler::new(move |_evt: MouseEvent| {
            let is_active = runtime.state.peek().scrollable().is_active_for(direction);
            if !is_active {
                return;
            }
            crate::dom::blur_element_by_id(&btn_id_for_click);
            let options = ScrollOptions::new().with_behavior(behavior);
            match direction {
                ButtonDirection::Start => runtime.scroll_to_start(options),
                ButtonDirection::End => runtime.scroll_to_end(options),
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
            {props.children}
        }
    }
}
