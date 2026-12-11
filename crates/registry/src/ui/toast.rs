#![forbid(unsafe_code)]

//! Base UI-style composable toast primitives (`ToastToaster`, `ToastProvider`,
//! `ToastViewport`, `ToastPortal`, `Toast`, `ToastContent`, `ToastTitle`,
//! `ToastDescription`, `ToastAction`, `ToastClose`, `ToastManager`,
//! `create_toast_manager`, `use_toast_manager`) backed by `monoxus::toast`.

use std::time::Duration;

use dioxus::prelude::*;
use monoxus::foundation::compose::{merge_props, push_attr_opt};
use monoxus::toast::{
    ToastComputedStyle, ToastStackLayout, normalize_toaster_id, toast as monoxus_toast,
    toast_dom_id, toast_store_signal, use_toast_runtime_for, use_toast_store,
};

use crate::icons::{CircleCheck, Info, Loader2, OctagonX, TriangleAlert, X};
use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::utils::cn2;

pub use monoxus::foundation::overlay::PortalHost;
pub use monoxus::foundation::shared::Direction;
pub use monoxus::toast::{
    ScopedToaster, ToastActionData, ToastActionEvent, ToastConfig, ToastDirection, ToastId,
    ToastItem, ToastOffset, ToastOptions, ToastPhase, ToastPosition, ToastRuntime, ToastType,
    ToastUpdate,
};

/// Default isolated `toaster_id` used by [`ToastToaster`], [`ToastProvider`], and [`ToastManager`]
/// so Base UI-style `Toast` never collides with Sonner's default global `TOAST_STORE`.
pub const DEFAULT_TOAST_ID: &str = "shadcn-toast";

/// Imperative toast queue manager backed by an isolated `monoxus::toast` store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToastManager {
    toaster_id: &'static str,
}

impl Default for ToastManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastManager {
    /// Creates a [`ToastManager`] bound to [`DEFAULT_TOAST_ID`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            toaster_id: DEFAULT_TOAST_ID,
        }
    }

    /// Creates a [`ToastManager`] bound to a custom isolated `toaster_id`.
    #[must_use]
    pub const fn for_toaster(toaster_id: &'static str) -> Self {
        Self { toaster_id }
    }

    /// Returns the isolation identifier bound to this manager.
    #[must_use]
    pub const fn toaster_id(&self) -> &'static str {
        self.toaster_id
    }

    fn scoped(&self) -> ScopedToaster {
        monoxus_toast::for_toaster(self.toaster_id)
    }

    /// Dispatches a default toast notification.
    pub fn add(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        self.scoped().message(title, options)
    }

    /// Dispatches a default informational toast notification.
    pub fn message(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        self.scoped().message(title, options)
    }

    /// Dispatches a success toast notification.
    pub fn success(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        self.scoped().success(title, options)
    }

    /// Dispatches an informational toast notification.
    pub fn info(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        self.scoped().info(title, options)
    }

    /// Dispatches a warning toast notification.
    pub fn warning(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        self.scoped().warning(title, options)
    }

    /// Dispatches an error toast notification.
    pub fn error(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        self.scoped().error(title, options)
    }

    /// Dispatches a persistent loading toast notification.
    pub fn loading(&self, title: impl Into<String>, options: Option<ToastOptions>) -> ToastId {
        self.scoped().loading(title, options)
    }

    /// Dispatches a custom-rendered toast notification.
    pub fn custom(
        &self,
        renderer: impl Fn(ToastId) -> Element + 'static,
        options: Option<ToastOptions>,
    ) -> ToastId {
        self.scoped().custom(renderer, options)
    }

    /// Updates an existing toast in place and re-arms its auto-dismiss timer when exiting
    /// [`ToastType::Loading`] or changing its duration.
    pub fn update(&self, id: ToastId, patch: ToastUpdate) -> bool {
        self.scoped().update(id, patch)
    }

    /// Tracks an asynchronous future with a loading toast that transitions to success or error.
    pub async fn promise<T, E, F, S, ErrMsg>(
        &self,
        future: F,
        loading_msg: impl Into<String>,
        success_fn: S,
        error_fn: ErrMsg,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        S: FnOnce(&T) -> String,
        ErrMsg: FnOnce(&E) -> String,
    {
        self.scoped()
            .promise(future, loading_msg, success_fn, error_fn)
            .await
    }

    /// Tracks an asynchronous future with custom [`ToastOptions`].
    pub async fn promise_with_options<T, E, F, S, ErrMsg>(
        &self,
        future: F,
        loading_msg: impl Into<String>,
        success_fn: S,
        error_fn: ErrMsg,
        options: Option<ToastOptions>,
    ) -> Result<T, E>
    where
        F: std::future::Future<Output = Result<T, E>>,
        S: FnOnce(&T) -> String,
        ErrMsg: FnOnce(&E) -> String,
    {
        self.scoped()
            .promise_with_options(future, loading_msg, success_fn, error_fn, options)
            .await
    }

    /// Dismisses a single toast by ID, or all active toasts when `None`.
    pub fn close(&self, id: Option<ToastId>) {
        self.scoped().dismiss(id);
    }

    /// Alias for [`Self::close`].
    pub fn dismiss(&self, id: Option<ToastId>) {
        self.scoped().dismiss(id);
    }

    /// Returns a snapshot of currently queued toast items in this manager's isolated store.
    #[must_use]
    pub fn toasts(&self) -> Vec<ToastItem> {
        self.scoped().toasts()
    }

    /// Returns whether auto-dismiss countdown timers are currently paused.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.scoped().is_paused()
    }

    /// Pauses all active toast countdown timers.
    pub fn pause_all(&self) {
        self.scoped().pause_all();
    }

    /// Resumes all paused toast countdown timers.
    pub fn resume_all(&self) {
        self.scoped().resume_all();
    }

    /// Dynamically updates the default viewport corner position for this manager's store.
    pub fn set_position(&self, position: ToastPosition) {
        self.scoped().set_position(position);
    }

    /// Dynamically updates configuration settings for this manager's store.
    pub fn configure<F: FnOnce(&mut ToastConfig)>(&self, updater: F) {
        self.scoped().configure(updater);
    }
}

/// Creates a [`ToastManager`] handle bound to [`DEFAULT_TOAST_ID`].
#[must_use]
pub const fn create_toast_manager() -> ToastManager {
    ToastManager::new()
}

/// Reactive hook binding the isolated toast store and returning a [`ToastManager`].
#[must_use]
pub fn use_toast_manager() -> ToastManager {
    let _ = use_toast_runtime_for(Some(DEFAULT_TOAST_ID));
    ToastManager::new()
}

/// Properties for [`ToastProvider`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastProviderProps {
    /// Optional isolation identifier (defaults to [`DEFAULT_TOAST_ID`]).
    #[props(default, into)]
    pub toaster_id: Option<String>,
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

/// Establishes toast configuration defaults and store isolation for descendant viewports.
#[component]
pub fn ToastProvider(props: ToastProviderProps) -> Element {
    let resolved_toaster_id = normalize_toaster_id(props.toaster_id.as_deref())
        .unwrap_or_else(|| DEFAULT_TOAST_ID.to_string());

    rsx! {
        monoxus::toast::ToastProvider {
            toaster_id: Some(resolved_toaster_id),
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
    /// Optional portal mount host override.
    #[props(default)]
    pub host: Option<PortalHost>,
    /// Disables portal teleportation when `true` (renders inline).
    #[props(default = false)]
    pub disabled: bool,
    /// Forces portal subtree mount.
    #[props(default = false)]
    pub force_mount: bool,
    /// Optional explicit DOM `id` for the portal root.
    #[props(default, into)]
    pub id: Option<String>,
    /// Optional toaster isolation identifier (`None` inherits from enclosing [`ToastProvider`]).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    /// Additional CSS classes forwarded onto an optional wrapper `<div>`.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto an optional wrapper `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Portal contents.
    #[props(default)]
    pub children: Element,
}

/// Overlay portal wrapping [`ToastViewport`] via `monoxus::toast::ToastPortal`.
#[component]
pub fn ToastPortal(props: ToastPortalProps) -> Element {
    let has_wrapper =
        props.class.as_deref().is_some_and(|c| !c.is_empty()) || !props.attributes.is_empty();
    let class = props.class.unwrap_or_default();

    rsx! {
        monoxus::toast::ToastPortal {
            host: props.host,
            disabled: props.disabled,
            force_mount: props.force_mount,
            id: props.id,
            toaster_id: props.toaster_id,
            if has_wrapper {
                div {
                    "data-slot": "toast-portal",
                    class: if !class.is_empty() { "{class}" },
                    ..props.attributes,
                    {props.children}
                }
            } else {
                {props.children}
            }
        }
    }
}

/// Properties for [`ToastViewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastViewportProps {
    /// Optional DOM `id` for the landmark `<ol>` viewport.
    #[props(default, into)]
    pub id: Option<String>,
    /// Optional toaster isolation identifier (`None` inherits from enclosing [`ToastProvider`]).
    #[props(default, into)]
    pub toaster_id: Option<String>,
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
            toaster_id: props.toaster_id,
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
    /// Optional toaster isolation identifier (`None` inherits from enclosing viewport/provider).
    #[props(default, into)]
    pub toaster_id: Option<String>,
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
    /// Content revision counter triggering auto-height re-measurement when incremented.
    #[props(default)]
    pub content_generation: u64,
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

const TOAST_BASE_CLASS: &str = "cn-toast group/toast pointer-events-auto flex w-full items-center gap-2 border bg-popover p-4 text-popover-foreground shadow-lg outline-none select-none data-[type=error]:border-destructive/50 data-[type=error]:bg-destructive/10 dark:data-[type=error]:bg-destructive/20 data-[type=error]:text-destructive data-[mounted=false]:opacity-0 data-[mounted=true]:opacity-100 data-[visible=false]:pointer-events-none data-[visible=false]:opacity-0 data-[state=closed]:opacity-0 data-[expanded=false]:data-[front=false]:[&>*]:pointer-events-none data-[expanded=false]:data-[front=false]:[&>*]:opacity-0 focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50";

/// Individual stacked toast card (`<li data-sonner-toast>`) backed by `monoxus::toast::ToastRoot`.
#[component]
pub fn Toast(props: ToastProps) -> Element {
    let class = cn2(TOAST_BASE_CLASS, props.class.as_deref());
    let base_attrs = vec![Attribute::new("data-slot", "toast", None, false)];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastRoot {
            id: props.id,
            toaster_id: props.toaster_id,
            toast_type: props.toast_type,
            phase: props.phase,
            dismissible: props.dismissible,
            position: props.position,
            content_generation: props.content_generation,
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
    let class = cn2(
        "text-sm text-muted-foreground group-data-[type=error]/toast:text-destructive/90",
        props.class.as_deref(),
    );
    let base_attrs = vec![Attribute::new(
        "data-slot",
        "toast-description",
        None,
        false,
    )];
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
    /// Optional toaster isolation identifier (`None` inherits from enclosing viewport/provider).
    #[props(default, into)]
    pub toaster_id: Option<String>,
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
            toaster_id: props.toaster_id,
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
    /// Optional toaster isolation identifier (`None` inherits from enclosing viewport/provider).
    #[props(default, into)]
    pub toaster_id: Option<String>,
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
    let label = props
        .aria_label
        .unwrap_or_else(|| "Close toast".to_string());
    let icon = props.children.unwrap_or_else(|| rsx! { X {} });

    rsx! {
        monoxus::toast::ToastClose {
            toast_id: props.toast_id,
            toaster_id: props.toaster_id,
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
    toaster_id: Option<String>,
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
    let dom_id = toast_dom_id(props.toaster_id.as_deref(), props.id);
    let toast_id = props.id;
    let toaster_id_for_measure = props.toaster_id.clone();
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
        let tid_async = toaster_id_for_measure.clone();
        spawn(async move {
            let _ = oxidase::frame::next_frame().await;
            if let Some(height) = oxidase::dom::Document::current()
                .and_then(|doc| doc.measure_auto_height(&dom_id_async))
                .filter(|h| h.is_finite() && *h > 0.0)
            {
                let mut store_sig = toast_store_signal(tid_async.as_deref());
                let should_write = {
                    let store = store_sig.peek();
                    store.toasts.iter().any(|t| t.id == toast_id)
                        && store
                            .toast_height(toast_id)
                            .is_none_or(|old| (old - height).abs() > 0.5)
                };
                if should_write {
                    store_sig.write().set_toast_height(toast_id, height);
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
            toaster_id: props.toaster_id,
            toast_type: props.toast_type,
            phase: props.phase,
            dismissible: props.dismissible,
            position: Some(props.position),
            content_generation: props.content_generation,
            class: props.toast_class,
            style: card_style,
            attributes: attrs,
            {props.children}
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct ManagedToastViewportsProps {
    toaster_id: String,
    portal_host: Option<PortalHost>,
    portal_disabled: bool,
    class: Option<String>,
    toast_class: Option<String>,
}

#[component]
fn ManagedToastViewports(props: ManagedToastViewportsProps) -> Element {
    let store_sig = use_toast_store(Some(props.toaster_id.as_str()));
    let store = store_sig.read();
    let is_expanded = store.expanded;
    let default_position = store.config.position;
    let visible_limit = store.config.visible_toasts;
    let close_button_default = store.config.close_button;
    let close_button_aria_label = store.config.close_button_aria_label.clone();
    let gap = store.config.gap;

    let mut positions = store.active_positions();
    if !positions.contains(&default_position) {
        positions.insert(0, default_position);
    }

    let rendered_viewports: Vec<(ToastPosition, Element)> = positions
        .into_iter()
        .map(|pos| {
            let visible_items = store.visible_items_for_position(pos);
            let heights: Vec<f64> = visible_items
                .iter()
                .map(|(item, _)| store.toast_height(item.id).unwrap_or(0.0))
                .collect();
            let computed_styles = ToastStackLayout::compute(&heights, gap, is_expanded);

            let toast_list = rsx! {
                for (idx, (item, _)) in visible_items.into_iter().enumerate() {
                    {
                        let item_id = item.id;
                        let is_visible = idx < visible_limit;
                        let dismissible = item.meta.dismissible != Some(false)
                            && item.toast_type != ToastType::Loading;
                        let item_position = item.meta.position.unwrap_or(pos);
                        let show_close = item.meta.dismissible != Some(false)
                            && item.meta.close_button.unwrap_or(
                                close_button_default && item.toast_type != ToastType::Loading,
                            );
                        let icon_slot = render_toast_icon(item.toast_type);

                        rsx! {
                            ManagedToastCard {
                                key: "{item_id.0}",
                                id: item_id,
                                toaster_id: Some(props.toaster_id.clone()),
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
                                                toaster_id: Some(props.toaster_id.clone()),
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
                                                toaster_id: Some(props.toaster_id.clone()),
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
                                                toaster_id: Some(props.toaster_id.clone()),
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
            (pos, toast_list)
        })
        .collect();

    rsx! {
        ToastPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            toaster_id: Some(props.toaster_id.clone()),
            for (pos, toast_list) in rendered_viewports {
                ToastViewport {
                    key: "{pos.as_str()}",
                    toaster_id: Some(props.toaster_id.clone()),
                    position: Some(pos),
                    class: props.class.clone(),
                    children: Some(toast_list),
                }
            }
        }
    }
}

/// Properties for [`ToastToaster`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastToasterProps {
    /// Optional isolation identifier (defaults to [`DEFAULT_TOAST_ID`]).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    /// Optional portal mount host override.
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    /// Disables portal teleportation when `true` (renders inline).
    #[props(default = false)]
    pub portal_disabled: bool,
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
    let resolved_toaster_id = normalize_toaster_id(props.toaster_id.as_deref())
        .unwrap_or_else(|| DEFAULT_TOAST_ID.to_string());
    let mut config = ToastConfig::default();
    config.position = props.position;
    config.expand = props.expand;
    config.visible_toasts = props.visible_toasts;
    config.close_button = props.close_button;
    config.gap = props.gap;
    if let Some(duration) = props.duration {
        config.duration = duration;
    }

    rsx! {
        ToastProvider {
            toaster_id: Some(resolved_toaster_id.clone()),
            config: Some(config),
            close_button: Some(props.close_button),
            expand: Some(props.expand),
            {props.children}
            ManagedToastViewports {
                toaster_id: resolved_toaster_id,
                portal_host: props.portal_host,
                portal_disabled: props.portal_disabled,
                class: props.class,
                toast_class: props.toast_class,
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
        assert!(tokens.contains(&"data-[type=error]:border-destructive/50"));
        assert!(tokens.contains(&"data-[type=error]:bg-destructive/10"));
        assert!(tokens.contains(&"data-[type=error]:text-destructive"));
        assert!(tokens.contains(&"data-[mounted=false]:opacity-0"));
        assert!(tokens.contains(&"data-[mounted=true]:opacity-100"));
        assert!(tokens.contains(&"data-[state=closed]:opacity-0"));
        assert!(tokens.contains(&"data-[visible=false]:opacity-0"));
        assert!(!TOAST_BASE_CLASS.contains("starting-style"));
    }

    #[test]
    fn create_toast_manager_returns_handle() {
        let manager = create_toast_manager();
        assert_eq!(manager, ToastManager::default());
        assert_eq!(manager.toaster_id(), DEFAULT_TOAST_ID);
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
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);
        assert!(
            !mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. } if *name == "data-styled"
            )),
            "Toast must not emit data-styled attribute (prevents Sonner CSS clobbering)"
        );
    }

    #[test]
    fn toast_manager_isolates_store_from_sonner_and_updates_in_place() {
        let manager = create_toast_manager();
        let mut dom = VirtualDom::new(|| {
            rsx! {
                div {
                    crate::ui::sonner::Toaster {
                        portal_disabled: true,
                    }
                    ToastToaster {
                        portal_disabled: true,
                    }
                }
            }
        });
        dom.rebuild_in_place();

        dom.in_scope(ScopeId::APP, || {
            // Clear both stores first for test isolation.
            crate::ui::sonner::toast::dismiss(None);
            manager.dismiss(None);

            let sonner_id = crate::ui::sonner::toast::success("Sonner only", None);
            let loading_id = manager.loading("Uploading...", None);

            // ToastManager must only see its own isolated store, never Sonner's default store.
            let managed_items = manager.toasts();
            assert!(
                managed_items.iter().any(|t| t.id == loading_id && t.title == "Uploading..."),
                "expected ToastManager store to contain loading toast"
            );
            assert!(
                !managed_items.iter().any(|t| t.title == "Sonner only"),
                "Sonner toast must not leak into isolated ToastManager store"
            );

            // Sonner default store must not see ToastManager's isolated toast.
            let sonner_store = monoxus::toast::toast_store_signal(None);
            let sonner_toasts = sonner_store.read().toasts.clone();
            assert!(
                sonner_toasts.iter().any(|t| t.id == sonner_id && t.title == "Sonner only"),
                "expected Sonner default store to contain Sonner toast"
            );
            assert!(
                !sonner_toasts.iter().any(|t| t.title == "Uploading..."),
                "ToastManager toast must not leak into Sonner default store"
            );

            // ToastManager::update transitions Loading -> Success in place.
            let updated = manager.update(
                loading_id,
                ToastUpdate::new()
                    .with_type(ToastType::Success)
                    .with_title("Uploaded")
                    .with_description("File saved."),
            );
            assert!(updated, "ToastManager::update must return true for active toast");
            let after_update = manager.toasts();
            let item = after_update
                .iter()
                .find(|t| t.id == loading_id)
                .expect("updated toast must remain in isolated store");
            assert_eq!(item.toast_type, ToastType::Success);
            assert_eq!(item.title, "Uploaded");
            assert_eq!(item.description.as_deref(), Some("File saved."));

            crate::ui::sonner::toast::dismiss(None);
            manager.dismiss(None);
        });
    }

    #[test]
    fn standalone_pub_uses_compile_across_copy_own_modules() {
        // Verifies CP-DEC-03 standalone re-exports remain available on every module
        // without E0252/E0659 collisions in the monolithic `ui` root.
        let _: fn() -> crate::ui::toast::ToastOptions = crate::ui::toast::ToastOptions::default;
        let _: fn() -> crate::ui::toast::ToastUpdate = crate::ui::toast::ToastUpdate::new;
        let _: crate::ui::toast::Direction = crate::ui::slider::Direction::Ltr;
        let _: crate::ui::date_field::CalendarLocale = crate::ui::date_range_field::CalendarLocale::EnUs;
        let _: crate::ui::time_field::CalendarLocale = crate::ui::time_range_field::CalendarLocale::EnUs;
        let _: fn(i32, u8, u8) -> Option<crate::ui::date_field::CalendarDate> =
            crate::ui::date_range_field::CalendarDate::new;
    }
}
