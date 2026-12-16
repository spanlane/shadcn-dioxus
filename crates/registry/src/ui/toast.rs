#![forbid(unsafe_code)]

//! Base UI-style composable toast primitives (`ToastToaster`, `ToastProvider`,
//! `ToastViewport`, `ToastPortal`, `ToastPositioner`, `ToastArrow`, `Toast`, `ToastContent`,
//! `ToastTitle`, `ToastDescription`, `ToastAction`, `ToastClose`, `ToastManager`, `toast`,
//! `create_toast_manager`, `use_toast_manager`) backed directly by `monoxus::toast`
//! and aligned 1:1 with upstream Base UI (`shadcn-ui/base/ui/toast.tsx`).

use std::sync::LazyLock;
use std::time::Duration;

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::overlay::{
    FloatingCollisionAvoidance, FloatingPositionMethod, PlacementAlign, PlacementSide,
};
use monoxus::toast::normalize_toaster_id;

use crate::icons::{CircleCheck, Info, Loader2, OctagonX, TriangleAlert, X};
use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::utils::cn2;

pub use monoxus::foundation::overlay::PortalHost;
pub use monoxus::foundation::shared::Direction;
pub use monoxus::toast::{
    ScopedToaster, SwipeDirection, ToastActionData, ToastActionEvent, ToastConfig, ToastDirection,
    ToastId, ToastItem, ToastManager, ToastOffset, ToastOptions, ToastPhase, ToastPosition,
    ToastPositionerConfig, ToastPriority, ToastPromiseState, ToastRuntime, ToastTransitionStatus,
    ToastType, ToastUpdate, create_toast_manager, use_toast_manager,
};

/// Legacy isolation identifier constant retained for backward compatibility.
pub const DEFAULT_TOAST_ID: &str = "shadcn-toast";

static DEFAULT_TOAST_MANAGER: LazyLock<ToastManager> = LazyLock::new(create_toast_manager);

/// Returns the shared module-level [`ToastManager`] created via [`create_toast_manager`]
/// and bound by default to [`ToastToaster`] (1:1 with `const toast = ToastPrimitive.createToastManager()`).
#[must_use]
pub fn toast() -> ToastManager {
    DEFAULT_TOAST_MANAGER.clone()
}

/// Properties for [`ToastProvider`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastProviderProps {
    /// Default auto-dismiss timeout (defaults to `5000ms`; `Duration::ZERO` disables auto-dismiss).
    #[props(default)]
    pub timeout: Option<Duration>,
    /// Maximum number of simultaneously visible non-limited toasts (defaults to `3`).
    #[props(default)]
    pub limit: Option<usize>,
    /// Optional external [`ToastManager`] (e.g., from [`toast()`] or [`create_toast_manager()`]).
    #[props(default)]
    pub toast_manager: Option<ToastManager>,
    /// Optional isolation identifier when `toast_manager` is not supplied.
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

/// Establishes toast configuration defaults and store isolation for descendant viewports
/// and [`use_toast_manager`] hooks.
#[component]
pub fn ToastProvider(props: ToastProviderProps) -> Element {
    rsx! {
        monoxus::toast::ToastProvider {
            timeout: props.timeout,
            limit: props.limit,
            toast_manager: props.toast_manager,
            toaster_id: props.toaster_id,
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

const TOAST_VIEWPORT_BASE_CLASS: &str = "pointer-events-none fixed inset-x-4 bottom-4 z-50 mx-auto w-auto max-w-sm outline-none sm:right-4 sm:left-auto sm:mx-0 sm:w-full";

/// Properties for [`ToastViewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastViewportProps {
    /// Optional DOM `id` for the landmark viewport.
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

/// Landmark toast viewport (`<div role="region">`) hosting stacked Base UI toast cards.
#[component]
pub fn ToastViewport(props: ToastViewportProps) -> Element {
    let class = cn2(TOAST_VIEWPORT_BASE_CLASS, props.class.as_deref());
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

const TOAST_POSITIONER_BASE_CLASS: &str = "z-[calc(1000-var(--toast-index,0))] max-w-(--available-width) outline-none data-anchor-hidden:invisible data-anchor-hidden:pointer-events-none";
const TOAST_ARROW_BASE_CLASS: &str = "pointer-events-none flex size-2.5 items-center justify-center data-[side=top]:-bottom-[5px] data-[side=top]:rotate-0 data-[side=bottom]:-top-[5px] data-[side=bottom]:rotate-180 data-[side=left]:-right-[5px] data-[side=left]:-rotate-90 data-[side=right]:-left-[5px] data-[side=right]:rotate-90";

/// Properties for [`ToastPositioner`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastPositionerProps {
    /// Target toast ID bound to this positioner.
    pub toast_id: ToastId,
    /// Optional explicit DOM `id` for the positioner element.
    #[props(default, into)]
    pub id: Option<String>,
    /// Optional toaster isolation identifier (`None` inherits from enclosing [`ToastProvider`]).
    #[props(default, into)]
    pub toaster_id: Option<String>,
    /// Optional anchor element DOM `id` override (takes precedence over `ToastOptions::positioner_props`).
    #[props(default, into)]
    pub anchor: Option<String>,
    /// Optional CSS positioning method override (`Absolute` or `Fixed`).
    #[props(default)]
    pub position_method: Option<FloatingPositionMethod>,
    /// Optional preferred side relative to the anchor.
    #[props(default)]
    pub side: Option<PlacementSide>,
    /// Optional preferred alignment along the anchor edge.
    #[props(default)]
    pub align: Option<PlacementAlign>,
    /// Optional main-axis offset in pixels from the anchor.
    #[props(default)]
    pub side_offset: Option<f32>,
    /// Optional cross-axis offset in pixels along the anchor.
    #[props(default)]
    pub align_offset: Option<f32>,
    /// Optional collision boundary element DOM `id`.
    #[props(default, into)]
    pub collision_boundary: Option<String>,
    /// Optional collision padding in pixels.
    #[props(default)]
    pub collision_padding: Option<f32>,
    /// Optional arrow padding in pixels.
    #[props(default)]
    pub arrow_padding: Option<f32>,
    /// Optional sticky flag preserving visibility when anchor clips out of view.
    #[props(default)]
    pub sticky: Option<bool>,
    /// Optional flag disabling continuous anchor tracking after initial measurement.
    #[props(default)]
    pub disable_anchor_tracking: Option<bool>,
    /// Optional collision avoidance strategy override.
    #[props(default)]
    pub collision_avoidance: Option<FloatingCollisionAvoidance>,
    /// Additional CSS classes merged onto the positioner wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles appended onto the positioner wrapper.
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional mount callback.
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    /// Optional composition override.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes forwarded onto the positioner wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Anchored toast card and optional [`ToastArrow`] children.
    pub children: Element,
}

/// Floating anchor positioner wrapping `monoxus::toast::ToastPositioner` (`data-slot="toast-positioner"`).
#[component]
pub fn ToastPositioner(props: ToastPositionerProps) -> Element {
    let class = cn2(TOAST_POSITIONER_BASE_CLASS, props.class.as_deref());
    let base_attrs = vec![Attribute::new(
        "data-slot",
        "toast-positioner",
        None,
        false,
    )];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastPositioner {
            toast_id: props.toast_id,
            id: props.id,
            toaster_id: props.toaster_id,
            anchor: props.anchor,
            position_method: props.position_method,
            side: props.side,
            align: props.align,
            side_offset: props.side_offset,
            align_offset: props.align_offset,
            collision_boundary: props.collision_boundary,
            collision_padding: props.collision_padding,
            arrow_padding: props.arrow_padding,
            sticky: props.sticky,
            disable_anchor_tracking: props.disable_anchor_tracking,
            collision_avoidance: props.collision_avoidance,
            class: class,
            style: props.style,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastArrow`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastArrowProps {
    /// Optional explicit DOM `id` for the arrow element.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged onto the arrow element.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles appended onto the arrow element.
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional composition override.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Optional mount callback.
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    /// Additional HTML attributes forwarded onto the arrow element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom arrow graphic children (defaults to a bordered diamond indicator).
    #[props(default)]
    pub children: Option<Element>,
}

/// Decorative floating arrow wrapping `monoxus::toast::ToastArrow` (`data-slot="toast-arrow"`).
#[component]
pub fn ToastArrow(props: ToastArrowProps) -> Element {
    let class = cn2(TOAST_ARROW_BASE_CLASS, props.class.as_deref());
    let base_attrs = vec![Attribute::new("data-slot", "toast-arrow", None, false)];
    let attrs = merge_props(base_attrs, props.attributes);
    let children = props.children.or_else(|| {
        Some(rsx! {
            span {
                class: "block size-2.5 rotate-45 border-r border-b border-border bg-popover",
                "aria-hidden": "true",
            }
        })
    });

    rsx! {
        monoxus::toast::ToastArrow {
            id: props.id,
            class: class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attrs,
            children: children,
        }
    }
}

const TOAST_BASE_CLASS: &str = concat!(
    "cn-toast group/toast pointer-events-auto absolute right-0 bottom-0 z-[calc(1000-var(--toast-index))] w-full origin-bottom border bg-popover text-popover-foreground shadow-lg will-change-transform outline-none select-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 ",
    "[--gap:0.75rem] [--height:var(--toast-frontmost-height,var(--toast-height))] [--offset-y:calc(var(--toast-offset-y)*-1+calc(var(--toast-index)*var(--gap)*-1)+var(--toast-swipe-movement-y))] [--peek:0.75rem] [--scale:calc(max(0,1-(var(--toast-index)*0.1)))] [--shrink:calc(1-var(--scale))] ",
    "h-(--height) [transform:translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--toast-swipe-movement-y)-(var(--toast-index)*var(--peek))-(var(--shrink)*var(--height))))_scale(var(--scale))] [transition:transform_500ms_cubic-bezier(0.22,1,0.36,1),opacity_500ms,height_150ms] ",
    "after:absolute after:top-full after:left-0 after:h-[calc(var(--gap)+1px)] after:w-full after:content-[''] ",
    "data-expanded:h-(--toast-height) data-expanded:[transform:translateX(var(--toast-swipe-movement-x))_translateY(var(--offset-y))] ",
    "data-limited:opacity-0 data-starting-style:[transform:translateY(150%)] ",
    "[&[data-ending-style]:not([data-limited]):not([data-swipe-direction])]:[transform:translateY(150%)] ",
    "data-ending-style:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-movement-y)+150%))] ",
    "data-ending-style:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-movement-x)-150%))_translateY(var(--offset-y))] ",
    "data-ending-style:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-movement-x)+150%))_translateY(var(--offset-y))] ",
    "data-ending-style:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-movement-y)-150%))] ",
    "data-expanded:data-ending-style:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-movement-y)+150%))] ",
    "data-expanded:data-ending-style:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-movement-x)-150%))_translateY(var(--offset-y))] ",
    "data-expanded:data-ending-style:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-movement-x)+150%))_translateY(var(--offset-y))] ",
    "data-expanded:data-ending-style:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-movement-y)-150%))]"
);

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
    /// Optional per-root allowed swipe directions (`None` inherits Base UI default `[Bottom, Right]`).
    #[props(default)]
    pub swipe_direction: Option<Vec<SwipeDirection>>,
    /// Content revision counter triggering auto-height re-measurement when incremented.
    #[props(default)]
    pub content_generation: u64,
    /// Additional CSS classes merged onto the toast card (`<div>`).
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

/// Individual stacked Base UI toast card backed by `monoxus::toast::ToastRoot`.
///
/// Emits zero `data-sonner-toast` attributes and delegates height measurement and stack
/// CSS variables (`--toast-index`, `--toast-offset-y`, `--toast-height`, `--toast-swipe-movement-*`)
/// directly to `monoxus::toast`.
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
            swipe_direction: props.swipe_direction,
            content_generation: props.content_generation,
            class: class,
            style: props.style,
            attributes: attrs,
            {props.children}
        }
    }
}

const TOAST_CONTENT_BASE_CLASS: &str = "flex h-full items-center gap-3 overflow-hidden p-4 transition-opacity duration-250 ease-[cubic-bezier(0.22,1,0.36,1)] data-behind:opacity-0 data-expanded:opacity-100";

/// Properties for [`ToastContent`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastContentProps {
    /// Optional DOM `id`.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged onto the content container.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles.
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional composition override.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes forwarded onto the content container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Toast content children.
    #[props(default)]
    pub children: Element,
}

/// Inner content container wrapping `monoxus::toast::ToastContent` (`data-expanded`,
/// `data-behind`, and `ResizeObserver` height recalculation).
#[component]
pub fn ToastContent(props: ToastContentProps) -> Element {
    let class = cn2(TOAST_CONTENT_BASE_CLASS, props.class.as_deref());
    let base_attrs = vec![Attribute::new("data-slot", "toast-content", None, false)];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastContent {
            id: props.id,
            class: class,
            style: props.style,
            child: props.child,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastTitleProps {
    /// Optional DOM `id`.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged onto the title element.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles.
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional composition override.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes forwarded onto the title element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title text or elements (falls back to `toast.title` from `ToastRootContext` when empty).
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
            id: props.id,
            class: class,
            style: props.style,
            child: props.child,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastDescriptionProps {
    /// Optional DOM `id`.
    #[props(default, into)]
    pub id: Option<String>,
    /// Additional CSS classes merged onto the description element.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional inline CSS styles.
    #[props(default, into)]
    pub style: Option<String>,
    /// Optional composition override.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes forwarded onto the description element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting description text or elements (falls back to `toast.description` when empty).
    #[props(default)]
    pub children: Element,
}

/// Secondary description text inside [`ToastContent`].
#[component]
pub fn ToastDescription(props: ToastDescriptionProps) -> Element {
    let class = cn2("text-sm text-muted-foreground", props.class.as_deref());
    let base_attrs = vec![Attribute::new(
        "data-slot",
        "toast-description",
        None,
        false,
    )];
    let attrs = merge_props(base_attrs, props.attributes);

    rsx! {
        monoxus::toast::ToastDescription {
            id: props.id,
            class: class,
            style: props.style,
            child: props.child,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastAction`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastActionProps {
    /// Optional accessible label (`aria-label`) describing the action for screen readers.
    #[props(default, into)]
    pub alt_text: Option<String>,
    /// Target toast ID (`None` inherits from enclosing [`Toast`]).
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
    /// Whether clicking automatically dismisses the toast (defaults to `false` per Base UI contract).
    #[props(default = false)]
    pub auto_dismiss: bool,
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
    /// Optional composition override.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes forwarded onto the button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label contents (falls back to `toast.action` label from context when empty).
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
            auto_dismiss: props.auto_dismiss,
            class: class,
            style: props.style,
            child: props.child,
            attributes: attrs,
            {props.children}
        }
    }
}

/// Properties for [`ToastClose`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastCloseProps {
    /// Target toast ID dismissed on click (`None` inherits from enclosing [`Toast`]).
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
    /// Optional composition override.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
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
        "relative shrink-0 text-muted-foreground after:absolute after:-inset-2 after:content-[''] hover:text-foreground",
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
    let icon = props
        .children
        .unwrap_or_else(|| rsx! { X { "aria-hidden": "true" } });

    rsx! {
        monoxus::toast::ToastClose {
            toast_id: props.toast_id,
            toaster_id: props.toaster_id,
            aria_label: Some(label),
            class: class,
            style: props.style,
            child: props.child,
            attributes: attrs,
            {icon}
        }
    }
}

fn render_toast_icon(toast_type: ToastType) -> Option<Element> {
    let icon = match toast_type {
        ToastType::Default => return None,
        ToastType::Success => rsx! { CircleCheck { "aria-hidden": "true" } },
        ToastType::Info => rsx! { Info { "aria-hidden": "true" } },
        ToastType::Warning => rsx! { TriangleAlert { "aria-hidden": "true" } },
        ToastType::Error => rsx! { OctagonX { class: "text-destructive", "aria-hidden": "true" } },
        ToastType::Loading => rsx! { Loader2 { class: "animate-spin", "aria-hidden": "true" } },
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
struct ToastListProps {
    toast_class: Option<String>,
}

#[component]
fn ToastList(props: ToastListProps) -> Element {
    let manager = use_toast_manager();
    let store_sig = manager.store_signal();
    let (toasts, close_button_default) = {
        let store = store_sig.read();
        (store.toasts.clone(), store.config.close_button)
    };

    rsx! {
        {toasts.into_iter().map(|item| {
            let item_id = item.id;
            let dismissible =
                item.meta.dismissible != Some(false) && item.toast_type != ToastType::Loading;
            let show_close = item.meta.dismissible != Some(false)
                && item.meta.close_button.unwrap_or(
                    close_button_default && item.toast_type != ToastType::Loading,
                );
            let has_cancel = item.meta.cancel.is_some();
            let icon_slot = render_toast_icon(item.toast_type);

            rsx! {
                Toast {
                    key: "{item_id.0}",
                    id: item_id,
                    toast_type: item.toast_type,
                    phase: item.phase,
                    dismissible: dismissible,
                    position: item.meta.position,
                    content_generation: item.content_generation,
                    class: props.toast_class.clone(),
                    if let Some(ref custom_render) = item.meta.custom_renderer {
                        {custom_render(item_id)}
                    } else {
                        ToastContent {
                            if let Some(icon_el) = icon_slot {
                                {icon_el}
                            }
                            div {
                                class: "flex min-w-0 flex-1 flex-col gap-1",
                                ToastTitle {}
                                ToastDescription {}
                            }
                            ToastAction {}
                            if has_cancel {
                                ToastAction { cancel: true }
                            }
                            if show_close {
                                ToastClose {}
                            }
                        }
                    }
                }
            }
        })}
    }
}

/// Properties for [`ToastToaster`].
#[derive(Props, Clone, PartialEq)]
pub struct ToastToasterProps {
    /// External [`ToastManager`] (defaults to the module-level [`toast()`] manager).
    #[props(default)]
    pub toast_manager: Option<ToastManager>,
    /// Optional explicit isolation identifier when `toast_manager` is not supplied.
    #[props(default, into)]
    pub toaster_id: Option<String>,
    /// Default auto-dismiss timeout (defaults to `5000ms`; `Duration::ZERO` disables auto-dismiss).
    #[props(default)]
    pub timeout: Option<Duration>,
    /// Maximum number of simultaneously visible non-limited toasts (defaults to `3`).
    #[props(default)]
    pub limit: Option<usize>,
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
    /// Legacy alias for `limit` (defaults to `3`).
    #[props(default = 3)]
    pub visible_toasts: usize,
    /// Whether to display a dismiss close button on each dismissible toast.
    #[props(default = true)]
    pub close_button: bool,
    /// Legacy alias for `timeout`.
    #[props(default)]
    pub duration: Option<Duration>,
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
/// [`ToastViewport`], and styled [`Toast`] cards (1:1 with `shadcn-ui/base/ui/toast.tsx`).
#[component]
pub fn ToastToaster(props: ToastToasterProps) -> Element {
    let explicit_tid = normalize_toaster_id(props.toaster_id.as_deref());
    let resolved_manager = if props.toast_manager.is_some() {
        props.toast_manager
    } else if explicit_tid.is_some() {
        None
    } else {
        Some(toast())
    };

    let effective_limit = props.limit.unwrap_or(props.visible_toasts);
    let effective_timeout = props.timeout.or(props.duration);
    let mut config = ToastConfig {
        position: props.position,
        expand: props.expand,
        visible_toasts: effective_limit,
        close_button: props.close_button,
        ..Default::default()
    };
    if let Some(timeout) = effective_timeout {
        config.duration = timeout;
    }

    rsx! {
        ToastProvider {
            timeout: effective_timeout,
            limit: Some(effective_limit),
            toast_manager: resolved_manager,
            toaster_id: explicit_tid,
            config: Some(config),
            close_button: Some(props.close_button),
            expand: Some(props.expand),
            {props.children}
            ToastPortal {
                host: props.portal_host,
                disabled: props.portal_disabled,
                ToastViewport {
                    position: Some(props.position),
                    class: props.class,
                    children: Some(rsx! {
                        ToastList {
                            toast_class: props.toast_class,
                        }
                    }),
                }
            }
        }
    }
}

pub use self::{
    ToastProvider as Provider,
    ToastProviderProps as ProviderProps,
    ToastPortal as Portal,
    ToastPortalProps as PortalProps,
    ToastViewport as Viewport,
    ToastViewportProps as ViewportProps,
    ToastPositioner as Positioner,
    ToastPositionerProps as PositionerProps,
    ToastArrow as Arrow,
    ToastArrowProps as ArrowProps,
    Toast as Root,
    ToastProps as RootProps,
    ToastContent as Content,
    ToastContentProps as ContentProps,
    ToastTitle as Title,
    ToastTitleProps as TitleProps,
    ToastDescription as Description,
    ToastDescriptionProps as DescriptionProps,
    ToastAction as Action,
    ToastActionProps as ActionProps,
    ToastClose as Close,
    ToastCloseProps as CloseProps,
    ToastToaster as Toaster,
    ToastToasterProps as ToasterProps,
    create_toast_manager as create_manager,
    use_toast_manager as use_manager,
    ToastManager as Manager,
    ToastOptions as Options,
    ToastActionData as ActionData,
    ToastPosition as Position,
    ToastPriority as Priority,
    ToastPromiseState as PromiseState,
    ToastPositionerConfig as PositionerConfig,
    ToastTransitionStatus as TransitionStatus,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toast_base_class_matches_base_ui_tailwind_contract() {
        let tokens: Vec<&str> = TOAST_BASE_CLASS.split_whitespace().collect();
        assert!(tokens.contains(&"cn-toast"));
        assert!(tokens.contains(&"group/toast"));
        assert!(tokens.contains(&"border"));
        assert!(tokens.contains(&"bg-popover"));
        assert!(tokens.contains(&"text-popover-foreground"));
        assert!(tokens.contains(&"data-expanded:h-(--toast-height)"));
        assert!(tokens.contains(&"data-limited:opacity-0"));
        assert!(tokens.contains(&"data-starting-style:[transform:translateY(150%)]"));
        assert!(TOAST_BASE_CLASS.contains("--toast-index"));
        assert!(TOAST_BASE_CLASS.contains("--toast-offset-y"));
        assert!(TOAST_BASE_CLASS.contains("--toast-frontmost-height"));
        assert!(TOAST_BASE_CLASS.contains("--toast-swipe-movement-x"));
        assert!(TOAST_BASE_CLASS.contains("--toast-swipe-movement-y"));
        assert!(TOAST_BASE_CLASS.contains("after:h-[calc(var(--gap)+1px)]"));
        assert!(TOAST_CONTENT_BASE_CLASS.contains("data-behind:opacity-0"));
        assert!(TOAST_CONTENT_BASE_CLASS.contains("data-expanded:opacity-100"));
    }

    #[test]
    fn module_level_toast_manager_is_stable_and_isolated_from_global() {
        let m1 = toast();
        let m2 = toast();
        assert_eq!(m1, m2);
        assert!(
            m1.toaster_id().is_some(),
            "module-level toast() must use an isolated manager store, not global TOAST_STORE"
        );
        let m3 = create_toast_manager();
        assert_ne!(m1, m3, "create_toast_manager() must allocate a unique manager ID");
    }

    #[component]
    fn ToastPartsScenario() -> Element {
        rsx! {
            ToastToaster {
                portal_disabled: true,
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
    fn toast_toaster_and_parts_emit_zero_sonner_attrs() {
        let mut dom = VirtualDom::new(ToastPartsScenario);
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        assert!(
            !mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. }
                    if *name == "data-sonner-toast"
                        || *name == "data-sonner-toaster"
                        || *name == "data-styled"
            )),
            "Base UI Toast must emit zero data-sonner-* or data-styled attributes"
        );
    }

    #[test]
    fn toast_manager_isolates_store_from_sonner_and_updates_in_place() {
        let manager = create_toast_manager();
        let manager_for_dom = manager.clone();
        let mut dom = VirtualDom::new_with_props(
            |mgr: ToastManager| {
                rsx! {
                    div {
                        crate::ui::sonner::Toaster {
                            portal_disabled: true,
                        }
                        ToastToaster {
                            toast_manager: Some(mgr),
                            portal_disabled: true,
                        }
                    }
                }
            },
            manager_for_dom,
        );
        dom.rebuild_in_place();

        dom.in_scope(ScopeId::APP, || {
            crate::ui::sonner::toast::dismiss(None);
            manager.close(None);

            let sonner_id = crate::ui::sonner::toast::success("Sonner only", None);
            let loading_id = manager.loading("Uploading...", None);

            let managed_items = manager.toasts();
            assert!(
                managed_items
                    .iter()
                    .any(|t| t.id == loading_id && t.title == "Uploading..."),
                "expected ToastManager store to contain loading toast"
            );
            assert!(
                !managed_items.iter().any(|t| t.title == "Sonner only"),
                "Sonner toast must not leak into isolated ToastManager store"
            );

            let sonner_store = monoxus::toast::toast_store_signal(None);
            let sonner_toasts = sonner_store.read().toasts.clone();
            assert!(
                sonner_toasts
                    .iter()
                    .any(|t| t.id == sonner_id && t.title == "Sonner only"),
                "expected Sonner default store to contain Sonner toast"
            );
            assert!(
                !sonner_toasts.iter().any(|t| t.title == "Uploading..."),
                "ToastManager toast must not leak into Sonner default store"
            );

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
            manager.close(None);
        });
    }

    #[test]
    #[cfg(feature = "forms")]
    fn standalone_pub_uses_compile_across_copy_own_modules() {
        let _: fn() -> crate::ui::toast::ToastOptions = crate::ui::toast::ToastOptions::default;
        let _: fn() -> crate::ui::toast::ToastUpdate = crate::ui::toast::ToastUpdate::new;
        let _: crate::ui::toast::Direction = crate::ui::slider::Direction::Ltr;
        let _: crate::ui::date_field::CalendarLocale = crate::ui::date_range_field::CalendarLocale::EnUs;
        let _: crate::ui::time_field::CalendarLocale = crate::ui::time_range_field::CalendarLocale::EnUs;
        let _: fn(i32, u8, u8) -> Option<crate::ui::date_field::CalendarDate> =
            crate::ui::date_range_field::CalendarDate::new;
        let _: fn() -> crate::ui::toast::ToastPositionerConfig =
            crate::ui::toast::ToastPositionerConfig::default;
    }

    #[test]
    fn toast_positioner_and_arrow_render_expected_slots_and_attrs() {
        let manager = create_toast_manager();
        let manager_for_dom = manager.clone();
        let mut dom = VirtualDom::new_with_props(
            |mgr: ToastManager| {
                let toast_id = ToastId(77);
                rsx! {
                    ToastProvider {
                        toast_manager: Some(mgr),
                        button { id: "toast-anchor-btn", "Anchor" }
                        ToastPortal {
                            disabled: true,
                            ToastViewport {
                                children: Some(rsx! {
                                    ToastPositioner {
                                        id: "anchored-pos-77",
                                        toast_id: toast_id,
                                        anchor: Some("toast-anchor-btn".to_string()),
                                        side: Some(PlacementSide::Top),
                                        align: Some(PlacementAlign::Center),
                                        side_offset: Some(8.0),
                                        Toast {
                                            id: toast_id,
                                            class: "relative static w-auto",
                                            ToastArrow {
                                                id: "anchored-arrow-77",
                                            }
                                            ToastContent {
                                                ToastTitle { "Copied" }
                                            }
                                        }
                                    }
                                }),
                            }
                        }
                    }
                }
            },
            manager_for_dom,
        );
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-slot" && val == "toast-positioner"
            )),
            "ToastPositioner must emit data-slot=\"toast-positioner\""
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "role" && val == "presentation"
            )),
            "ToastPositioner must emit role=\"presentation\""
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-slot" && val == "toast-arrow"
            )),
            "ToastArrow must emit data-slot=\"toast-arrow\""
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "id" && val == "anchored-arrow-77"
            )),
            "ToastArrow must forward props.id"
        );
    }
}
