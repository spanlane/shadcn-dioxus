#![forbid(unsafe_code)]

//! Base UI-style composable toast primitives (`ToastToaster`, `ToastProvider`,
//! `ToastViewport`, `ToastPortal`, `Toast`, `ToastContent`, `ToastTitle`,
//! `ToastDescription`, `ToastAction`, `ToastClose`, `ToastManager`,
//! `create_toast_manager`, `use_toast_manager`) backed by `monoxus::toast`.

use std::time::Duration;

use dioxus::prelude::*;
use monoxus::foundation::compose::{merge_props, push_attr_opt};
use monoxus::foundation::shared::Direction;
use monoxus::toast::{
    TOAST_STORE, ToastActionEvent, ToastComputedStyle, ToastConfig, ToastId, ToastItem,
    ToastOptions, ToastPhase, ToastPosition, ToastStackLayout, ToastType, toast as monoxus_toast,
    use_toast_runtime,
};

use crate::icons::{CircleCheck, Info, Loader2, OctagonX, TriangleAlert, X};
use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::utils::cn2;

/// Imperative toast queue manager wrapping `monoxus::toast::TOAST_STORE`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToastManager;

impl ToastManager {
    /// Dispatches a default toast notification.
    pub fn add(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        monoxus_toast::message(title, options)
    }

    /// Dispatches a default informational toast notification.
    pub fn message(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        monoxus_toast::message(title, options)
    }

    /// Dispatches a success toast notification.
    pub fn success(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        monoxus_toast::success(title, options)
    }

    /// Dispatches an informational toast notification.
    pub fn info(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        monoxus_toast::info(title, options)
    }

    /// Dispatches a warning toast notification.
    pub fn warning(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        monoxus_toast::warning(title, options)
    }

    /// Dispatches an error toast notification.
    pub fn error(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        monoxus_toast::error(title, options)
    }

    /// Dispatches a persistent loading toast notification.
    pub fn loading(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        monoxus_toast::loading(title, options)
    }

    /// Dismisses a single toast by ID, or all active toasts when `None`.
    pub fn close(&self, id: Option<ToastId>) {
        monoxus_toast::dismiss(id);
    }

    /// Alias for [`Self::close`].
    pub fn dismiss(&self, id: Option<ToastId>) {
        monoxus_toast::dismiss(id);
    }

    /// Returns a snapshot of currently queued toast items.
    #[must_use]
    pub fn toasts(&self) -> Vec<ToastItem> {
        TOAST_STORE
            .read()
            .toasts
            .iter()
            .cloned()
            .map(ToastItem::from)
            .collect()
    }

    /// Returns whether auto-dismiss countdown timers are currently paused.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        TOAST_STORE.read().paused
    }

    /// Pauses all active toast countdown timers.
    pub fn pause_all(&self) {
        TOAST_STORE.write().pause_all();
    }

    /// Resumes all paused toast countdown timers.
    pub fn resume_all(&self) {
        TOAST_STORE.write().resume_all();
    }
}

/// Creates a [`ToastManager`] handle backed by the global `monoxus::toast` store.
#[must_use]
pub const fn create_toast_manager() -> ToastManager {
    ToastManager
}

/// Reactive hook binding the toast viewport monitor and returning a [`ToastManager`].
#[must_use]
pub fn use_toast_manager() -> ToastManager {
    let _ = use_toast_runtime();
    ToastManager
}

/// Properties for [`ToastProvider`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastProviderProps {
    /// Optional global toast configuration overrides.
    #[props(default)]
    pub config: Option<ToastConfig>,
    /// Optional override for whether toasts show a close button by default.
    #[props(default)]
    pub close_button: Option<bool>,
    /// Optional override for whether the toast stack is expanded by default.
    #[props(default)]
    pub expand: Option<bool>,
    /// Provider subtree.
    #[props(default)]
    pub children: Element,
}

/// Establishes toast configuration defaults for descendant viewports.
#[component]
pub fn ToastProvider(props: ToastProviderProps) -> Element {
    rsx! {
        monoxus::toast::ToastProvider {
            config: props.config,
            close_button: props.close_button,
            expand: props.expand,
            {props.children}
        }
    }
}

/// Properties for [`ToastPortal`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastPortalProps {
    /// Additional CSS classes forwarded onto the portal wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the portal wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Portal contents.
    #[props(default)]
    pub children: Element,
}

/// Semantic portal slot wrapping [`ToastViewport`].
#[component]
pub fn ToastPortal(props: ToastPortalProps) -> Element {
    let class = props.class.unwrap_or_default();

    rsx! {
        div {
            "data-slot": "toast-portal",
            class: if !class.is_empty() { "{class}" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`ToastViewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastViewportProps {
    /// Optional DOM `id` for the landmark `<ol>` viewport.
    #[props(default, into)]
    pub id: Option<String>,
    /// Optional reading direction override.
    #[props(default)]
    pub dir: Option<Direction>,
    /// Optional corner position override.
    #[props(default)]
    pub position: Option<ToastPosition>,
    /// Additional CSS classes merged onto the viewport.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles appended onto the viewport.
    #[props(default, into)]
    pub style: Option<String>,
    /// Additional HTML attributes forwarded onto the viewport.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom toast card children.
    #[props(default)]
    pub children: Option<Element>,
}

/// Landmark toast viewport (`<ol role="region">`) hosting stacked toast cards.
#[component]
pub fn ToastViewport(props: ToastViewportProps) -> Element {
    let class = cn2("toaster group outline-none", props.class.as_deref());
    let base_attrs = vec![Attribute::new("data-slot", "toast-viewport", None, false)];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastViewport {
            id: props.id,
            dir: props.dir,
            position: props.position,
            class: class,
            style: props.style,
            attributes: attrs,
            children: props.children,
        }
    }
}

/// Properties for [`Toast`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastProps {
    /// Unique identifier for this toast item.
    pub id: ToastId,
    /// Semantic notification type (`Default`, `Success`, `Info`, `Warning`, `Error`, `Loading`).
    #[props(default)]
    pub toast_type: ToastType,
    /// Lifecycle phase (`Active`, `Dismissing`, `Removed`).
    #[props(default)]
    pub phase: ToastPhase,
    /// Whether this toast can be dismissed via swipe or close controls.
    #[props(default = true)]
    pub dismissible: bool,
    /// Optional corner placement override.
    #[props(default)]
    pub position: Option<ToastPosition>,
    /// Additional CSS classes merged onto the toast card (`<li>`).
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles appended onto the toast card.
    #[props(default, into)]
    pub style: Option<String>,
    /// Additional HTML attributes forwarded onto the toast card.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Toast card contents.
    #[props(default)]
    pub children: Element,
}

const TOAST_BASE_CLASS: &str = "cn-toast group/toast pointer-events-auto border bg-popover text-popover-foreground shadow-lg outline-none select-none data-[mounted=false]:opacity-0 data-[mounted=true]:opacity-100 data-[visible=false]:pointer-events-none data-[visible=false]:opacity-0 data-[state=closed]:opacity-0 focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50";

/// Individual stacked toast card (`<li data-sonner-toast>`) backed by `monoxus::toast::ToastRoot`.
#[component]
pub fn Toast(props: ToastProps) -> Element {
    let class = cn2(TOAST_BASE_CLASS, props.class.as_deref());
    let base_attrs = vec![
        Attribute::new("data-slot", "toast", None, false),
        Attribute::new("data-styled", "true", None, false),
    ];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastRoot {
            id: props.id,
            toast_type: props.toast_type,
            phase: props.phase,
            dismissible: props.dismissible,
            position: props.position,
            class: class,
            style: props.style,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastContent`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastContentProps {
    /// Additional CSS classes merged onto the content container.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the content container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Toast content children.
    #[props(default)]
    pub children: Element,
}

/// Inner flex container arranging icon, text, action, and close button inside [`Toast`].
#[component]
pub fn ToastContent(props: ToastContentProps) -> Element {
    let class = cn2(
        "flex w-full min-w-0 items-center gap-3 overflow-hidden transition-opacity duration-200",
        props.class.as_deref(),
    );

    rsx! {
        div {
            "data-slot": "toast-content",
            class: "{class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`ToastTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastTitleProps {
    /// Additional CSS classes merged onto the title element.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles.
    #[props(default, into)]
    pub style: Option<String>,
    /// Additional HTML attributes forwarded onto the title element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title text or elements.
    #[props(default)]
    pub children: Element,
}

/// Primary title container inside [`ToastContent`].
#[component]
pub fn ToastTitle(props: ToastTitleProps) -> Element {
    let class = cn2("text-sm font-medium", props.class.as_deref());
    let base_attrs = vec![Attribute::new("data-slot", "toast-title", None, false)];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastTitle {
            class: class,
            style: props.style,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastDescriptionProps {
    /// Additional CSS classes merged onto the description element.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles.
    #[props(default, into)]
    pub style: Option<String>,
    /// Additional HTML attributes forwarded onto the description element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting description text or elements.
    #[props(default)]
    pub children: Element,
}

/// Secondary description text inside [`ToastContent`].
#[component]
pub fn ToastDescription(props: ToastDescriptionProps) -> Element {
    let class = cn2("text-sm text-muted-foreground", props.class.as_deref());
    let base_attrs = vec![Attribute::new("data-slot", "toast-description", None, false)];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastDescription {
            class: class,
            style: props.style,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastAction`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastActionProps {
    /// Accessible label (`aria-label`) describing the action for screen readers.
    #[props(into)]
    pub alt_text: String,
    /// Target toast ID dismissed automatically unless `prevent_default()` is called.
    #[props(default)]
    pub toast_id: Option<ToastId>,
    /// Optional click handler.
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Renders as secondary cancel button (`data-cancel`) when `true`.
    #[props(default = false)]
    pub cancel: bool,
    /// Button visual variant (defaults to [`ButtonVariant::Outline`]).
    #[props(default = ButtonVariant::Outline)]
    pub variant: ButtonVariant,
    /// Button size variant (defaults to [`ButtonSize::Sm`]).
    #[props(default = ButtonSize::Sm)]
    pub size: ButtonSize,
    /// Additional CSS classes merged onto the button.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles.
    #[props(default, into)]
    pub style: Option<String>,
    /// Additional HTML attributes forwarded onto the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label contents.
    #[props(default)]
    pub children: Element,
}

/// Action button inside [`ToastContent`], styled with `ButtonVariant::Outline` and `ButtonSize::Sm`.
#[component]
pub fn ToastAction(props: ToastActionProps) -> Element {
    let extra = cn2("shrink-0", props.class.as_deref());
    let class = button_variants(props.variant, props.size, Some(extra.as_str()));
    let base_attrs = vec![
        Attribute::new("data-slot", "toast-action", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
        Attribute::new("data-size", props.size.as_str(), None, false),
    ];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastAction {
            alt_text: props.alt_text,
            toast_id: props.toast_id,
            on_click: props.on_click,
            cancel: props.cancel,
            class: class,
            style: props.style,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastClose`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastCloseProps {
    /// Target toast ID dismissed on click.
    #[props(default)]
    pub toast_id: Option<ToastId>,
    /// Accessible button label (defaults to `"Close toast"`).
    #[props(default, into)]
    pub aria_label: Option<String>,
    /// Button visual variant (defaults to [`ButtonVariant::Ghost`]).
    #[props(default = ButtonVariant::Ghost)]
    pub variant: ButtonVariant,
    /// Button size variant (defaults to [`ButtonSize::IconSm`]).
    #[props(default = ButtonSize::IconSm)]
    pub size: ButtonSize,
    /// Additional CSS classes merged onto the button.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles.
    #[props(default, into)]
    pub style: Option<String>,
    /// Additional HTML attributes forwarded onto the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom close icon children (defaults to [`crate::icons::X`]).
    #[props(default)]
    pub children: Option<Element>,
}

/// Dismiss button inside [`ToastContent`], styled with `ButtonVariant::Ghost` and `ButtonSize::IconSm`.
#[component]
pub fn ToastClose(props: ToastCloseProps) -> Element {
    let extra = cn2(
        "relative shrink-0 text-muted-foreground hover:text-foreground",
        props.class.as_deref(),
    );
    let class = button_variants(props.variant, props.size, Some(extra.as_str()));
    let base_attrs = vec![
        Attribute::new("data-slot", "toast-close", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
        Attribute::new("data-size", props.size.as_str(), None, false),
    ];
    let attrs = merge_props(base_attrs, props.attributes);
    let label = props.aria_label.unwrap_or_else(|| "Close toast".to_string());
    let icon = props.children.unwrap_or_else(|| rsx! { X {} });

    rsx! {
        monoxus::toast::ToastClose {
            toast_id: props.toast_id,
            aria_label: Some(label),
            class: class,
            style: props.style,
            attributes: attrs,
            {icon}
        }
    }
}

fn render_toast_icon(toast_type: ToastType) -> Option<Element> {
    let icon = match toast_type {
        ToastType::Default => return None,
        ToastType::Success => rsx! { CircleCheck {} },
        ToastType::Info => rsx! { Info {} },
        ToastType::Warning => rsx! { TriangleAlert {} },
        ToastType::Error => rsx! { OctagonX { class: "text-destructive" } },
        ToastType::Loading => rsx! { Loader2 { class: "animate-spin" } },
    };

    Some(rsx! {
        span {
            "data-slot": "toast-icon",
            class: "shrink-0 [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4",
            {icon}
        }
    })
}

#[derive(Props, Clone, PartialEq)]
struct ManagedToastCardProps {
    id: ToastId,
    toast_type: ToastType,
    phase: ToastPhase,
    index: usize,
    visible: bool,
    expanded: bool,
    dismissible: bool,
    position: ToastPosition,
    test_id: Option<String>,
    computed_style: Option<ToastComputedStyle>,
    content_generation: u64,
    toast_class: Option<String>,
    children: Element,
}

#[component]
fn ManagedToastCard(props: ManagedToastCardProps) -> Element {
    let dom_id = format!("monoxus-toast-{}", props.id.0);
    let toast_id = props.id;
    let initial_gen = use_hook(|| props.content_generation);
    let mut tracked_gen = use_signal(|| props.content_generation);

    if *tracked_gen.peek() != props.content_generation {
        tracked_gen.set(props.content_generation);
    }

    use_effect(move || {
        let current_gen = *tracked_gen.read();
        if current_gen == initial_gen {
            return;
        }
        let dom_id_async = dom_id.clone();
        spawn(async move {
            let _ = oxidase::frame::next_frame().await;
            if let Some(height) = oxidase::dom::Document::current()
                .and_then(|doc| doc.measure_auto_height(&dom_id_async))
                .filter(|h| h.is_finite() && *h > 0.0)
            {
                let should_write = {
                    let store = TOAST_STORE.peek();
                    store.toasts.iter().any(|t| t.id == toast_id)
                        && store
                            .toast_height(toast_id)
                            .is_none_or(|old| (old - height).abs() > 0.5)
                };
                if should_write {
                    TOAST_STORE.write().set_toast_height(toast_id, height);
                }
            }
        });
    });

    let card_style = props.computed_style.map(|cs| cs.to_style_string());
    let mut attrs = Vec::with_capacity(5);
    attrs.push(Attribute::new(
        "data-index",
        props.index.to_string(),
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-front",
        if props.index == 0 { "true" } else { "false" },
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-visible",
        if props.visible { "true" } else { "false" },
        None,
        false,
    ));
    attrs.push(Attribute::new(
        "data-expanded",
        if props.expanded { "true" } else { "false" },
        None,
        false,
    ));
    push_attr_opt(
        &mut attrs,
        "data-testid",
        props.test_id.filter(|tid| !tid.is_empty()),
    );

    rsx! {
        Toast {
            id: props.id,
            toast_type: props.toast_type,
            phase: props.phase,
            dismissible: props.dismissible,
            position: Some(props.position),
            class: props.toast_class,
            style: card_style,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastToaster`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastToasterProps {
    /// Viewport corner placement on screen.
    #[props(default)]
    pub position: ToastPosition,
    /// Whether the toast stack starts expanded by default.
    #[props(default = false)]
    pub expand: bool,
    /// Maximum number of simultaneously visible stacked toasts.
    #[props(default = 3)]
    pub visible_toasts: usize,
    /// Whether to display a dismiss close button on each dismissible toast.
    #[props(default = true)]
    pub close_button: bool,
    /// Default auto-dismiss duration for newly dispatched toasts.
    #[props(default)]
    pub duration: Option<Duration>,
    /// Vertical gap in pixels between stacked toast cards.
    #[props(default = 14.0)]
    pub gap: f64,
    /// Additional CSS classes merged onto [`ToastViewport`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional CSS classes merged onto each [`Toast`] card.
    #[props(default, into)]
    pub toast_class: Option<String>,
    /// Optional app children wrapped inside [`ToastProvider`].
    #[props(default)]
    pub children: Element,
}

/// Base UI-style pre-wired toaster composing [`ToastProvider`], [`ToastPortal`],
/// [`ToastViewport`], and styled [`Toast`] cards.
#[component]
pub fn ToastToaster(props: ToastToasterProps) -> Element {
    let mut config = ToastConfig::default();
    config.position = props.position;
    config.expand = props.expand;
    config.visible_toasts = props.visible_toasts;
    config.close_button = props.close_button;
    config.gap = props.gap;
    if let Some(duration) = props.duration {
        config.duration = duration;
    }

    let store = TOAST_STORE.read();
    let is_expanded = store.expanded;
    let effective_position = props.position;
    let visible_limit = props.visible_toasts;
    let close_button_default = props.close_button;
    let close_button_aria_label = store.config.close_button_aria_label.clone();

    let visible_items = store.visible_items();
    let heights: Vec<f64> = visible_items
        .iter()
        .map(|(item, _)| store.toast_height(item.id).unwrap_or(0.0))
        .collect();
    let computed_styles = ToastStackLayout::compute(&heights, props.gap, is_expanded);

    let toast_list = rsx! {
        for (idx, (item, _)) in visible_items.into_iter().enumerate() {
            {
                let item_id = item.id;
                let is_visible = idx < visible_limit;
                let dismissible = item.meta.dismissible != Some(false)
                    && item.toast_type != ToastType::Loading;
                let item_position = item.meta.position.unwrap_or(effective_position);
                let show_close = item.meta.dismissible != Some(false)
                    && item.meta.close_button.unwrap_or(
                        close_button_default && item.toast_type != ToastType::Loading,
                    );
                let icon_slot = render_toast_icon(item.toast_type);

                rsx! {
                    ManagedToastCard {
                        key: "{item_id.0}",
                        id: item_id,
                        toast_type: item.toast_type,
                        phase: item.phase,
                        index: idx,
                        visible: is_visible,
                        expanded: is_expanded,
                        dismissible: dismissible,
                        position: item_position,
                        test_id: item.meta.test_id.clone(),
                        computed_style: computed_styles.get(idx).copied(),
                        content_generation: item.content_generation,
                        toast_class: props.toast_class.clone(),
                        if let Some(ref custom_render) = item.meta.custom_renderer {
                            {custom_render(item_id)}
                        } else {
                            ToastContent {
                                if let Some(icon_el) = icon_slot {
                                    {icon_el}
                                }
                                div {
                                    class: "flex min-w-0 flex-1 flex-col gap-1",
                                    ToastTitle { "{item.title}" }
                                    if let Some(ref desc) = item.description {
                                        ToastDescription { "{desc}" }
                                    }
                                }
                                if let Some(ref action) = item.meta.action {
                                    ToastAction {
                                        alt_text: action.alt_text.clone(),
                                        toast_id: Some(item_id),
                                        on_click: action.on_click.map(|cb| {
                                            EventHandler::new(move |evt: MouseEvent| {
                                                let action_evt = ToastActionEvent::new();
                                                cb.call(action_evt.clone());
                                                if action_evt.is_default_prevented() {
                                                    evt.prevent_default();
                                                }
                                            })
                                        }),
                                        "{action.label}"
                                    }
                                }
                                if let Some(ref cancel) = item.meta.cancel {
                                    ToastAction {
                                        alt_text: cancel.alt_text.clone(),
                                        toast_id: Some(item_id),
                                        on_click: cancel.on_click.map(|cb| {
                                            EventHandler::new(move |evt: MouseEvent| {
                                                let action_evt = ToastActionEvent::new();
                                                cb.call(action_evt.clone());
                                                if action_evt.is_default_prevented() {
                                                    evt.prevent_default();
                                                }
                                            })
                                        }),
                                        cancel: true,
                                        "{cancel.label}"
                                    }
                                }
                                if show_close {
                                    ToastClose {
                                        toast_id: Some(item_id),
                                        aria_label: Some(close_button_aria_label.clone()),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        ToastProvider {
            config: Some(config),
            close_button: Some(props.close_button),
            expand: Some(props.expand),
            {props.children}
            ToastPortal {
                ToastViewport {
                    position: Some(effective_position),
                    class: props.class,
                    children: Some(toast_list),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_base_class_uses_blitz_safe_data_attributes() {
        let tokens: Vec<&str> = TOAST_BASE_CLASS.split_whitespace().collect();
        assert!(tokens.contains(&"border"));
        assert!(tokens.contains(&"bg-popover"));
        assert!(tokens.contains(&"text-popover-foreground"));
        assert!(tokens.contains(&"data-[mounted=false]:opacity-0"));
        assert!(tokens.contains(&"data-[mounted=true]:opacity-100"));
        assert!(tokens.contains(&"data-[state=closed]:opacity-0"));
        assert!(tokens.contains(&"data-[visible=false]:opacity-0"));
        assert!(!TOAST_BASE_CLASS.contains("starting-style"));
    }

    #[test]
    fn create_toast_manager_returns_handle() {
        let manager = create_toast_manager();
        assert_eq!(manager, ToastManager);
    }

    #[component]
    fn ToastPartsScenario() -> Element {
        let _manager = use_toast_manager();
        rsx! {
            ToastToaster {
                Toast {
                    id: ToastId(99),
                    ToastContent {
                        ToastTitle { "Scheduled" }
                        ToastDescription { "Friday, February 10 at 5:57 PM" }
                        ToastAction {
                            alt_text: "Undo schedule",
                            toast_id: Some(ToastId(99)),
                            "Undo"
                        }
                        ToastClose {
                            toast_id: Some(ToastId(99)),
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn toast_toaster_and_parts_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(ToastPartsScenario);
        dom.rebuild_in_place();
    }
}
