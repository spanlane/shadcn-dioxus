//! Slide-in drawer components composed atop `monoxus::drawer` aligned 1:1
//! with upstream Base UI (`shadcn-ui/base/ui/drawer.tsx`).

use dioxus::prelude::*;
use monoxus::foundation::compose::{merge_props, push_attr_opt};
use monoxus::foundation::overlay::PortalHost;

pub use monoxus::drawer::{
    AnyDrawerHandle, DrawerCloseFocusPolicy, DrawerDirection, DrawerDragPhysics, DrawerHandle,
    DrawerHandleProp, DrawerKind, DrawerMode, DrawerOpenFocusPolicy, DrawerSnapPoint,
    DrawerSwipeDirection, use_drawer_handle, use_drawer_payload,
};
pub use monoxus::foundation::overlay::OverlayPayload;

const DRAWER_OVERLAY_CLASS: &str = "cn-drawer-overlay fixed inset-0 z-50 min-h-dvh opacity-[max(var(--drawer-overlay-min-opacity,0),calc(1-var(--drawer-swipe-progress)))] transition-opacity duration-450 ease-[cubic-bezier(0.32,0.72,0,1)] select-none data-ending-style:pointer-events-none data-ending-style:opacity-0 data-ending-style:duration-[calc(var(--drawer-swipe-strength)*400ms)] data-snap-points:[--drawer-overlay-min-opacity:0.5] data-starting-style:opacity-0 data-swiping:duration-0 supports-[-webkit-touch-callout:none]:absolute";
const DRAWER_VIEWPORT_CLASS: &str =
    "pointer-events-none fixed inset-0 z-50 select-none data-[modal=true]:pointer-events-auto";
const DRAWER_POPUP_CLASS: &str = concat!(
    // Base.
    "cn-drawer-popup group/drawer-popup pointer-events-auto fixed z-50 m-(--drawer-inset,0px) flex h-(--drawer-content-height) max-h-(--drawer-content-max-height,none) min-h-0 w-(--drawer-content-width,auto) transform-[translate3d(var(--translate-x,0px),var(--translate-y,0px),0)_scale(var(--stack-scale))] flex-col transition-[transform,height,opacity,filter] duration-450 ease-[cubic-bezier(0.22,1,0.36,1)] will-change-transform outline-none select-none [interpolate-size:allow-keywords] ",
    // Nested.
    "data-nested-drawer-open:overflow-hidden data-nested-drawer-open:brightness-95 ",
    // Bleed.
    "after:pointer-events-none after:absolute after:bg-(--drawer-bleed-background,var(--color-popover)) data-[swipe-axis=x]:after:inset-y-0 data-[swipe-axis=x]:after:w-(--bleed) data-[swipe-axis=y]:after:inset-x-0 data-[swipe-axis=y]:after:h-(--bleed) data-[swipe-direction=down]:after:top-full data-[swipe-direction=left]:after:right-full data-[swipe-direction=right]:after:left-full data-[swipe-direction=up]:after:bottom-full ",
    // Sizing.
    "[--drawer-content-height:var(--drawer-height,auto)] data-[swipe-axis=x]:[--drawer-content-width:75%] data-[swipe-axis=y]:[--drawer-content-max-height:calc(100dvh-6rem)] data-[swipe-axis=y]:data-snap-points:[--drawer-content-height:100dvh] data-[swipe-axis=x]:sm:[--drawer-content-width:24rem] ",
    // Stack.
    "[--bleed:3rem] [--peek:1rem] [--stack-height:var(--drawer-frontmost-height,var(--drawer-height,0px))] [--stack-peek-offset:max(0px,calc((var(--nested-drawers)-var(--stack-progress))*var(--peek)))] [--stack-progress:clamp(0,var(--drawer-swipe-progress),1)] [--stack-scale-base:max(0,calc(1-(var(--nested-drawers)*var(--stack-step))))] [--stack-scale:clamp(0,calc(var(--stack-scale-base)+(var(--stack-step)*var(--stack-progress))),1)] [--stack-shrink:calc(1-var(--stack-scale))] [--stack-step:0.05] ",
    // Transitions.
    "data-ending-style:transform-(--closed-transform) data-ending-style:opacity-[0.9999] data-ending-style:duration-[calc(var(--drawer-swipe-strength)*400ms)] data-nested-drawer-swiping:duration-0 data-ending-style:data-nested-drawer-swiping:duration-[calc(var(--drawer-swipe-strength)*400ms)] data-starting-style:transform-(--closed-transform) data-swiping:duration-0 data-ending-style:data-swiping:duration-[calc(var(--drawer-swipe-strength)*400ms)] ",
    // Axis: y.
    "data-[swipe-axis=y]:inset-x-0 data-[swipe-axis=y]:data-nested-drawer-open:h-(--stack-height) ",
    // Axis: x.
    "data-[swipe-axis=x]:inset-y-0 data-[swipe-axis=x]:flex-row ",
    // Direction: down.
    "data-[swipe-direction=down]:bottom-0 data-[swipe-direction=down]:origin-bottom data-[swipe-direction=down]:[--closed-transform:translate3d(0,calc(100%+var(--drawer-inset,0px)+2px),0)] data-[swipe-direction=down]:[--translate-y:calc(var(--drawer-snap-point-offset,0px)+var(--drawer-swipe-movement-y)-var(--stack-peek-offset)-(var(--stack-shrink)*var(--stack-height)))] ",
    // Direction: up.
    "data-[swipe-direction=up]:top-0 data-[swipe-direction=up]:origin-top data-[swipe-direction=up]:[--closed-transform:translate3d(0,calc(-100%-var(--drawer-inset,0px)-2px),0)] data-[swipe-direction=up]:[--translate-y:calc(var(--drawer-snap-point-offset,0px)+var(--drawer-swipe-movement-y)+var(--stack-peek-offset)+(var(--stack-shrink)*var(--stack-height)))] ",
    // Direction: left.
    "data-[swipe-direction=left]:left-0 data-[swipe-direction=left]:origin-left data-[swipe-direction=left]:[--closed-transform:translate3d(calc(-100%-var(--drawer-inset,0px)-2px),0,0)] data-[swipe-direction=left]:[--translate-x:calc(var(--drawer-swipe-movement-x)+var(--stack-peek-offset)+(var(--stack-shrink)*100%))] ",
    // Direction: right.
    "data-[swipe-direction=right]:right-0 data-[swipe-direction=right]:origin-right data-[swipe-direction=right]:[--closed-transform:translate3d(calc(100%+var(--drawer-inset,0px)+2px),0,0)] data-[swipe-direction=right]:[--translate-x:calc(var(--drawer-swipe-movement-x)-var(--stack-peek-offset)-(var(--stack-shrink)*100%))]"
);
const DRAWER_CONTENT_BASE_CLASS: &str = "cn-drawer-content-base flex min-h-0 flex-1 flex-col overflow-hidden overscroll-contain rounded-[inherit] transition-opacity duration-300 ease-[cubic-bezier(0.45,1.005,0,1.005)] select-text group-data-nested-drawer-open/drawer-popup:opacity-0 group-data-nested-drawer-swiping/drawer-popup:opacity-100 group-data-swiping/drawer-popup:select-none";
const DRAWER_SWIPE_HANDLE_CLASS: &str = "cn-drawer-swipe-handle relative z-10 flex shrink-0 cursor-grab transition-opacity duration-200 group-data-nested-drawer-open/drawer-popup:opacity-0 group-data-nested-drawer-swiping/drawer-popup:opacity-100 group-data-[swipe-direction=left]/drawer-popup:order-last group-data-[swipe-direction=up]/drawer-popup:order-last active:cursor-grabbing";
const DRAWER_SWIPE_AREA_CLASS: &str = "fixed z-40 select-none";
const DRAWER_HEADER_CLASS: &str =
    "cn-drawer-header-base flex shrink-0 flex-col group-data-[swipe-axis=y]/drawer-popup:text-center";
const DRAWER_FOOTER_CLASS: &str = "cn-drawer-footer-base mt-auto flex shrink-0 flex-col";
const DRAWER_TITLE_CLASS: &str = "cn-drawer-title cn-font-heading";
const DRAWER_DESCRIPTION_CLASS: &str = "cn-drawer-description text-balance";

#[derive(Clone, Copy, PartialEq)]
struct ShadcnDrawerContext {
    has_snap_points: Signal<bool>,
    modal: Signal<DrawerMode>,
    show_swipe_handle: Signal<bool>,
    swipe_direction: Signal<DrawerSwipeDirection>,
}

fn drawer_popup_class(class: Option<&str>) -> String {
    crate::utils::cn2(DRAWER_POPUP_CLASS, class)
}

fn drawer_mode_attr(mode: DrawerMode) -> &'static str {
    match mode {
        DrawerMode::Modal => "true",
        DrawerMode::NonModal => "false",
        DrawerMode::TrapFocus => "trap-focus",
    }
}

/// Properties for [`Drawer`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<monoxus::kernel::ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_dismiss_attempt: Option<EventHandler<()>>,
    /// Base UI swipe direction (`Down | Up | Left | Right`); takes precedence over `direction`.
    #[props(default, into)]
    pub swipe_direction: Option<DrawerSwipeDirection>,
    /// Compat edge direction (`Bottom | Top | Left | Right`); bridged to `swipe_direction`.
    #[props(default, into)]
    pub direction: Option<DrawerDirection>,
    /// Renders a decorative [`DrawerSwipeHandle`] inside [`DrawerContent`] when `true` (default `false`).
    #[props(default = false)]
    pub show_swipe_handle: bool,
    #[props(default)]
    pub dir: Option<monoxus::foundation::shared::Direction>,
    #[props(default)]
    pub snap_points: Vec<DrawerSnapPoint>,
    /// Controlled active snap point (Base UI prop name; takes precedence over `active_snap_point`).
    #[props(default)]
    pub snap_point: Option<DrawerSnapPoint>,
    /// Controlled active snap point (compat alias).
    #[props(default)]
    pub active_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub default_snap_point: Option<DrawerSnapPoint>,
    /// Restricts flick momentum to advance at most one adjacent snap point per release.
    #[props(default = false)]
    pub snap_to_sequential_points: bool,
    #[props(default)]
    pub on_snap_point_change: Option<EventHandler<Option<DrawerSnapPoint>>>,
    #[props(default)]
    pub on_snap_point_change_details:
        Option<EventHandler<monoxus::kernel::ChangeEvent<Option<DrawerSnapPoint>>>>,
    #[props(default)]
    pub modal_above: Option<DrawerSnapPoint>,
    /// Compat full-lock toggle blocking Escape, outside press, focus-out, and swipe dismissal.
    #[props(default = true)]
    pub dismissible: bool,
    /// Blocks outside-press and non-modal focus-out dismissal while keeping Escape and swipe active.
    #[props(default = false)]
    pub disable_pointer_dismissal: bool,
    /// Modality mode (`Modal`, `NonModal`, `TrapFocus`); accepts `bool` via `From<bool>`.
    #[props(default, into)]
    pub modal: DrawerMode,
    #[props(default)]
    pub initial_focus: Option<DrawerOpenFocusPolicy>,
    #[props(default)]
    pub final_focus: Option<DrawerCloseFocusPolicy>,
    #[props(default = false)]
    pub should_scale_background: bool,
    #[props(default = false)]
    pub nested: bool,
    #[props(default)]
    pub physics: Option<DrawerDragPhysics>,
    #[props(default, into)]
    pub handle: DrawerHandleProp,
    #[props(default, into)]
    pub trigger_id: Option<String>,
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default)]
    pub children: Element,
}

/// Root state provider for a drawer, wrapping `monoxus::drawer::DrawerRoot`.
#[component]
pub fn Drawer(props: DrawerProps) -> Element {
    let resolved_swipe_direction = props
        .swipe_direction
        .or_else(|| props.direction.map(DrawerDirection::to_swipe_direction))
        .unwrap_or(DrawerSwipeDirection::Down);
    let has_snap_points = !props.snap_points.is_empty();

    let mut has_snap_sig = use_signal(|| has_snap_points);
    if *has_snap_sig.peek() != has_snap_points {
        has_snap_sig.set(has_snap_points);
    }
    let mut modal_sig = use_signal(|| props.modal);
    if *modal_sig.peek() != props.modal {
        modal_sig.set(props.modal);
    }
    let mut handle_sig = use_signal(|| props.show_swipe_handle);
    if *handle_sig.peek() != props.show_swipe_handle {
        handle_sig.set(props.show_swipe_handle);
    }
    let mut dir_sig = use_signal(|| resolved_swipe_direction);
    if *dir_sig.peek() != resolved_swipe_direction {
        dir_sig.set(resolved_swipe_direction);
    }

    use_context_provider(|| ShadcnDrawerContext {
        has_snap_points: has_snap_sig,
        modal: modal_sig,
        show_swipe_handle: handle_sig,
        swipe_direction: dir_sig,
    });

    rsx! {
        monoxus::drawer::DrawerRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_details: props.on_open_change_details,
            on_open_change_complete: props.on_open_change_complete,
            on_dismiss_attempt: props.on_dismiss_attempt,
            swipe_direction: Some(resolved_swipe_direction),
            direction: props.direction,
            dir: props.dir,
            snap_points: props.snap_points,
            snap_point: props.snap_point,
            active_snap_point: props.active_snap_point,
            default_snap_point: props.default_snap_point,
            snap_to_sequential_points: props.snap_to_sequential_points,
            on_snap_point_change: props.on_snap_point_change,
            on_snap_point_change_details: props.on_snap_point_change_details,
            modal_above: props.modal_above,
            dismissible: props.dismissible,
            disable_pointer_dismissal: props.disable_pointer_dismissal,
            modal: props.modal,
            initial_focus: props.initial_focus,
            final_focus: props.final_focus,
            should_scale_background: props.should_scale_background,
            nested: props.nested,
            physics: props.physics,
            handle: props.handle,
            trigger_id: props.trigger_id,
            default_trigger_id: props.default_trigger_id,
            {props.children}
        }
    }
}

/// Properties for [`DrawerNestedRoot`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerNestedRootProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_open_change_details: Option<EventHandler<monoxus::kernel::ChangeEvent<bool>>>,
    #[props(default)]
    pub on_open_change_complete: Option<EventHandler<bool>>,
    #[props(default)]
    pub on_dismiss_attempt: Option<EventHandler<()>>,
    #[props(default, into)]
    pub swipe_direction: Option<DrawerSwipeDirection>,
    #[props(default, into)]
    pub direction: Option<DrawerDirection>,
    #[props(default = false)]
    pub show_swipe_handle: bool,
    #[props(default)]
    pub dir: Option<monoxus::foundation::shared::Direction>,
    #[props(default)]
    pub snap_points: Vec<DrawerSnapPoint>,
    #[props(default)]
    pub snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub active_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub default_snap_point: Option<DrawerSnapPoint>,
    #[props(default = false)]
    pub snap_to_sequential_points: bool,
    #[props(default)]
    pub on_snap_point_change: Option<EventHandler<Option<DrawerSnapPoint>>>,
    #[props(default)]
    pub on_snap_point_change_details:
        Option<EventHandler<monoxus::kernel::ChangeEvent<Option<DrawerSnapPoint>>>>,
    #[props(default)]
    pub modal_above: Option<DrawerSnapPoint>,
    #[props(default = true)]
    pub dismissible: bool,
    #[props(default = false)]
    pub disable_pointer_dismissal: bool,
    #[props(default, into)]
    pub modal: DrawerMode,
    #[props(default)]
    pub initial_focus: Option<DrawerOpenFocusPolicy>,
    #[props(default)]
    pub final_focus: Option<DrawerCloseFocusPolicy>,
    #[props(default = false)]
    pub should_scale_background: bool,
    #[props(default)]
    pub physics: Option<DrawerDragPhysics>,
    #[props(default, into)]
    pub handle: DrawerHandleProp,
    #[props(default, into)]
    pub trigger_id: Option<String>,
    #[props(default, into)]
    pub default_trigger_id: Option<String>,
    #[props(default)]
    pub children: Element,
}

/// Nested drawer root composed inside a parent [`Drawer`] (compat wrapper; plain nested [`Drawer`] works directly).
#[component]
pub fn DrawerNestedRoot(props: DrawerNestedRootProps) -> Element {
    rsx! {
        Drawer {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_details: props.on_open_change_details,
            on_open_change_complete: props.on_open_change_complete,
            on_dismiss_attempt: props.on_dismiss_attempt,
            swipe_direction: props.swipe_direction,
            direction: props.direction,
            show_swipe_handle: props.show_swipe_handle,
            dir: props.dir,
            snap_points: props.snap_points,
            snap_point: props.snap_point,
            active_snap_point: props.active_snap_point,
            default_snap_point: props.default_snap_point,
            snap_to_sequential_points: props.snap_to_sequential_points,
            on_snap_point_change: props.on_snap_point_change,
            on_snap_point_change_details: props.on_snap_point_change_details,
            modal_above: props.modal_above,
            dismissible: props.dismissible,
            disable_pointer_dismissal: props.disable_pointer_dismissal,
            modal: props.modal,
            initial_focus: props.initial_focus,
            final_focus: props.final_focus,
            should_scale_background: props.should_scale_background,
            nested: true,
            physics: props.physics,
            handle: props.handle,
            trigger_id: props.trigger_id,
            default_trigger_id: props.default_trigger_id,
            {props.children}
        }
    }
}

/// Properties for [`DrawerOutlet`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerOutletProps {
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
    pub children: Element,
}

/// Background content wrapper that scales when `should_scale_background` is enabled.
#[component]
pub fn DrawerOutlet(props: DrawerOutletProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-outlet", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerOutlet {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`DrawerTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerTriggerProps {
    #[props(default, into)]
    pub id: Option<String>,
    /// Optional detached drawer handle binding this trigger outside [`Drawer`].
    #[props(default, into)]
    pub handle: DrawerHandleProp,
    /// Optional payload associated with this trigger when activated via a handle.
    #[props(default)]
    pub payload: Option<OverlayPayload>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Button that opens the enclosing [`Drawer`].
#[component]
pub fn DrawerTrigger(props: DrawerTriggerProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-trigger", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerTrigger {
            id: props.id,
            handle: props.handle,
            payload: props.payload,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`DrawerPortal`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default)]
    pub container: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub children: Element,
}

/// Portal container for [`DrawerOverlay`] and [`DrawerContent`].
#[component]
pub fn DrawerPortal(props: DrawerPortalProps) -> Element {
    rsx! {
        monoxus::drawer::DrawerPortal {
            host: props.host,
            container: props.container,
            disabled: props.disabled,
            keep_mounted: props.keep_mounted,
            force_mount: props.force_mount,
            {props.children}
        }
    }
}

/// Properties for [`DrawerClose`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerCloseProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Button that closes the enclosing [`Drawer`].
#[component]
pub fn DrawerClose(props: DrawerCloseProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-close", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerClose {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`DrawerOverlay`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerOverlayProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default = false)]
    pub force_render: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Backdrop overlay rendered behind [`DrawerContent`], wrapping `monoxus::drawer::DrawerBackdrop`.
#[component]
pub fn DrawerOverlay(props: DrawerOverlayProps) -> Element {
    let merged_class = crate::utils::cn2(DRAWER_OVERLAY_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-overlay", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerBackdrop {
            id: props.id,
            class: merged_class,
            style: props.style,
            force_mount: props.force_mount,
            keep_mounted: props.keep_mounted,
            force_render: props.force_render,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`DrawerSwipeArea`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerSwipeAreaProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    /// Disables edge swipe-to-open gestures when `true`.
    #[props(default = false)]
    pub disabled: bool,
    /// Optional swipe-open gesture direction override (defaults to the opposite of the root drawer's dismiss direction).
    #[props(default)]
    pub swipe_direction: Option<DrawerSwipeDirection>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Edge swipe-to-open gesture zone wrapping `monoxus::drawer::DrawerSwipeArea`.
#[component]
pub fn DrawerSwipeArea(props: DrawerSwipeAreaProps) -> Element {
    let merged_class = crate::utils::cn2(DRAWER_SWIPE_AREA_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-swipe-area", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerSwipeArea {
            id: props.id,
            class: merged_class,
            style: props.style,
            disabled: props.disabled,
            swipe_direction: props.swipe_direction,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`DrawerSwipeHandle`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerSwipeHandleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    /// When `true`, renders a keyboard-focusable `<button>` that steps snap points on click/arrow keys.
    /// Defaults to `false`, rendering a decorative `<div aria-hidden="true">` grab handle.
    #[props(default = false)]
    pub interactive: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Grab handle pill placed inside [`DrawerContent`] wrapping `monoxus::drawer::DrawerSwipeHandle`.
#[component]
pub fn DrawerSwipeHandle(props: DrawerSwipeHandleProps) -> Element {
    let merged_class = crate::utils::cn2(DRAWER_SWIPE_HANDLE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "drawer-swipe-handle",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerSwipeHandle {
            id: props.id,
            class: merged_class,
            style: props.style,
            interactive: props.interactive,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`DrawerContent`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub initial_focus: Option<DrawerOpenFocusPolicy>,
    #[props(default)]
    pub final_focus: Option<DrawerCloseFocusPolicy>,
    #[props(default)]
    pub portal_host: Option<PortalHost>,
    #[props(default = false)]
    pub portal_disabled: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Portaled 3-layer Base UI drawer surface composing
/// `DrawerPortal > [if modal == Modal { DrawerOverlay }] + DrawerViewport > DrawerPopup > [if show_swipe_handle { DrawerSwipeHandle }] + monoxus::drawer::DrawerContent`.
#[component]
pub fn DrawerContent(props: DrawerContentProps) -> Element {
    let drawer_ctx = monoxus::drawer::use_drawer_context();
    let ui_ctx = try_use_context::<ShadcnDrawerContext>();

    let modal = ui_ctx
        .map(|ctx| *ctx.modal.read())
        .unwrap_or_else(|| drawer_ctx.mode());
    let has_snap_points = ui_ctx
        .map(|ctx| *ctx.has_snap_points.read())
        .unwrap_or_else(|| drawer_ctx.runtime.read().has_snap_points());
    let show_swipe_handle = ui_ctx
        .map(|ctx| *ctx.show_swipe_handle.read())
        .unwrap_or(false);
    let swipe_direction = ui_ctx
        .map(|ctx| *ctx.swipe_direction.read())
        .unwrap_or_else(|| drawer_ctx.swipe_direction());
    let swipe_axis = swipe_direction.swipe_axis_str();

    let popup_class = drawer_popup_class(props.class.as_deref());

    let mut overlay_attrs = Vec::new();
    push_attr_opt(
        &mut overlay_attrs,
        "data-snap-points",
        has_snap_points.then_some(""),
    );

    let viewport_attrs = vec![
        Attribute::new("data-slot", "drawer-viewport", None, false),
        Attribute::new("data-modal", drawer_mode_attr(modal), None, false),
    ];

    let mut popup_base_attrs = vec![
        Attribute::new("data-slot", "drawer-popup", None, false),
        Attribute::new("data-swipe-axis", swipe_axis, None, false),
    ];
    push_attr_opt(
        &mut popup_base_attrs,
        "data-snap-points",
        has_snap_points.then_some(""),
    );
    let popup_attrs = merge_props(popup_base_attrs, props.attributes);

    let inner_content_attrs = vec![Attribute::new("data-slot", "drawer-content", None, false)];

    rsx! {
        DrawerPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount,
            keep_mounted: props.keep_mounted,
            if modal == DrawerMode::Modal {
                DrawerOverlay {
                    force_mount: props.force_mount,
                    keep_mounted: props.keep_mounted,
                    attributes: overlay_attrs,
                }
            }
            monoxus::drawer::DrawerViewport {
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                class: DRAWER_VIEWPORT_CLASS,
                attributes: viewport_attrs,
                monoxus::drawer::DrawerPopup {
                    id: props.id,
                    class: popup_class,
                    style: props.style,
                    aria_labelledby: props.aria_labelledby,
                    aria_describedby: props.aria_describedby,
                    force_mount: props.force_mount,
                    keep_mounted: props.keep_mounted,
                    initial_focus: props.initial_focus,
                    final_focus: props.final_focus,
                    child: props.child,
                    attributes: popup_attrs,
                    if show_swipe_handle {
                        DrawerSwipeHandle {}
                    }
                    monoxus::drawer::DrawerContent {
                        class: DRAWER_CONTENT_BASE_CLASS,
                        attributes: inner_content_attrs,
                        {props.children}
                    }
                }
            }
        }
    }
}

/// Properties for [`DrawerHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerHeaderProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Header section inside [`DrawerContent`].
#[component]
pub fn DrawerHeader(props: DrawerHeaderProps) -> Element {
    let merged_class = crate::utils::cn2(DRAWER_HEADER_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "drawer-header",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`DrawerFooter`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerFooterProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Footer section pinned to the bottom of [`DrawerContent`].
#[component]
pub fn DrawerFooter(props: DrawerFooterProps) -> Element {
    let merged_class = crate::utils::cn2(DRAWER_FOOTER_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "drawer-footer",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`DrawerTitle`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerTitleProps {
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
    pub children: Element,
}

/// Accessible heading for [`DrawerContent`].
#[component]
pub fn DrawerTitle(props: DrawerTitleProps) -> Element {
    let merged_class = crate::utils::cn2(DRAWER_TITLE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-title", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerTitle {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`DrawerDescription`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerDescriptionProps {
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
    pub children: Element,
}

/// Accessible description text for [`DrawerContent`].
#[component]
pub fn DrawerDescription(props: DrawerDescriptionProps) -> Element {
    let merged_class = crate::utils::cn2(DRAWER_DESCRIPTION_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "drawer-description",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerDescription {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

pub use self::{
    Drawer as Root,
    DrawerProps as RootProps,
    DrawerNestedRoot as NestedRoot,
    DrawerNestedRootProps as NestedRootProps,
    DrawerOutlet as Outlet,
    DrawerOutletProps as OutletProps,
    DrawerTrigger as Trigger,
    DrawerTriggerProps as TriggerProps,
    DrawerPortal as Portal,
    DrawerPortalProps as PortalProps,
    DrawerClose as Close,
    DrawerCloseProps as CloseProps,
    DrawerOverlay as Overlay,
    DrawerOverlayProps as OverlayProps,
    DrawerSwipeArea as SwipeArea,
    DrawerSwipeAreaProps as SwipeAreaProps,
    DrawerSwipeHandle as SwipeHandle,
    DrawerSwipeHandleProps as SwipeHandleProps,
    DrawerContent as Content,
    DrawerContentProps as ContentProps,
    DrawerHeader as Header,
    DrawerHeaderProps as HeaderProps,
    DrawerFooter as Footer,
    DrawerFooterProps as FooterProps,
    DrawerTitle as Title,
    DrawerTitleProps as TitleProps,
    DrawerDescription as Description,
    DrawerDescriptionProps as DescriptionProps,
    use_drawer_handle as use_handle,
    use_drawer_payload as use_payload,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawer_base_ui_classes_match_contract() {
        let overlay = crate::utils::cn2(DRAWER_OVERLAY_CLASS, Some("bg-black/40"));
        let overlay_tokens: Vec<&str> = overlay.split_whitespace().collect();
        assert!(overlay_tokens.contains(&"cn-drawer-overlay"));
        assert!(overlay_tokens.contains(&"transition-opacity"));
        assert!(overlay_tokens.contains(&"duration-450"));
        assert!(overlay_tokens.contains(&"data-starting-style:opacity-0"));
        assert!(overlay_tokens.contains(&"data-ending-style:opacity-0"));
        assert!(overlay_tokens.contains(&"data-swiping:duration-0"));
        assert!(overlay.contains("--drawer-swipe-progress"));
        assert!(overlay.contains("--drawer-swipe-strength"));
        assert!(overlay_tokens.contains(&"bg-black/40"));

        let popup = drawer_popup_class(Some("tracking-wide"));
        let popup_tokens: Vec<&str> = popup.split_whitespace().collect();
        assert!(popup_tokens.contains(&"cn-drawer-popup"));
        assert!(popup_tokens.contains(&"group/drawer-popup"));
        assert!(popup_tokens.contains(&"fixed"));
        assert!(popup_tokens.contains(&"z-50"));
        assert!(popup_tokens.contains(&"duration-450"));
        assert!(popup_tokens.contains(&"data-swiping:duration-0"));
        assert!(popup_tokens.contains(&"data-starting-style:transform-(--closed-transform)"));
        assert!(popup_tokens.contains(&"data-ending-style:transform-(--closed-transform)"));
        assert!(popup_tokens.contains(&"data-nested-drawer-open:overflow-hidden"));
        assert!(popup_tokens.contains(&"data-nested-drawer-open:brightness-95"));
        assert!(popup_tokens.contains(&"data-[swipe-direction=down]:after:top-full"));
        assert!(popup_tokens.contains(&"data-[swipe-direction=up]:after:bottom-full"));
        assert!(popup_tokens.contains(&"data-[swipe-direction=left]:after:right-full"));
        assert!(popup_tokens.contains(&"data-[swipe-direction=right]:after:left-full"));
        assert!(popup_tokens.contains(&"tracking-wide"));
        assert!(popup.contains("--drawer-swipe-movement-y"));
        assert!(popup.contains("--drawer-swipe-movement-x"));
        assert!(popup.contains("--drawer-snap-point-offset"));
        assert!(popup.contains("--drawer-frontmost-height"));
        assert!(popup.contains("--drawer-swipe-progress"));
        assert!(popup.contains("--drawer-swipe-strength"));
        assert!(popup.contains("--nested-drawers"));
        assert!(!popup.contains("data-vaul-drawer-direction"));

        assert!(DRAWER_SWIPE_HANDLE_CLASS.contains("cn-drawer-swipe-handle"));
        assert!(DRAWER_HEADER_CLASS.contains("cn-drawer-header-base"));
        assert!(DRAWER_FOOTER_CLASS.contains("cn-drawer-footer-base"));
        assert!(DRAWER_DESCRIPTION_CLASS.contains("text-balance"));
    }

    #[test]
    fn drawer_mounts_three_layer_base_ui_structure_and_handle_opt_in() {
        // Default `show_swipe_handle` is `false` per shadcn-ui/base/ui/drawer.tsx.
        let mut dom_default = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    default_open: true,
                    direction: DrawerDirection::Bottom,
                    DrawerTrigger { "Open" }
                    DrawerContent {
                        id: "test-drawer-popup",
                        portal_disabled: true,
                        class: "bg-popover",
                        DrawerHeader {
                            DrawerTitle { "Pick a delivery time" }
                            DrawerDescription { "Choose a window for delivery." }
                        }
                        DrawerFooter {
                            DrawerClose { "Cancel" }
                        }
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom_default.rebuild(&mut mutations);

        let count_slot = |edits: &[dioxus::core::Mutation], slot: &str| {
            edits
                .iter()
                .filter(|edit| {
                    matches!(
                        edit,
                        dioxus::core::Mutation::SetAttribute {
                            name,
                            value: dioxus::core::AttributeValue::Text(val),
                            ..
                        } if name == "data-slot" && val == slot
                    )
                })
                .count()
        };

        assert_eq!(
            count_slot(&mutations.edits, "drawer-overlay"),
            1,
            "Modal DrawerContent must mount DrawerOverlay"
        );
        assert_eq!(
            count_slot(&mutations.edits, "drawer-viewport"),
            1,
            "DrawerContent must mount DrawerViewport"
        );
        assert_eq!(
            count_slot(&mutations.edits, "drawer-popup"),
            1,
            "DrawerContent must mount DrawerPopup"
        );
        assert_eq!(
            count_slot(&mutations.edits, "drawer-content"),
            1,
            "DrawerContent must mount inner monoxus::drawer::DrawerContent"
        );
        assert_eq!(
            count_slot(&mutations.edits, "drawer-swipe-handle"),
            0,
            "show_swipe_handle defaults to false"
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "id" && val == "test-drawer-popup"
            )),
            "props.id must land on DrawerPopup"
        );

        // `show_swipe_handle: true` renders decorative `<div aria-hidden="true">` DrawerSwipeHandle.
        let mut dom_handle = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    default_open: true,
                    swipe_direction: DrawerSwipeDirection::Down,
                    show_swipe_handle: true,
                    DrawerContent {
                        portal_disabled: true,
                        DrawerHeader {
                            DrawerTitle { "With Swipe Handle" }
                        }
                    }
                }
            }
        });
        let mut muts_handle = dioxus::core::Mutations::default();
        dom_handle.rebuild(&mut muts_handle);
        assert_eq!(
            count_slot(&muts_handle.edits, "drawer-swipe-handle"),
            1,
            "show_swipe_handle: true must render DrawerSwipeHandle"
        );
        assert!(
            muts_handle.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. }
                    if name == "data-drawer-swipe-handle"
            )),
            "DrawerSwipeHandle must wrap monoxus::drawer::DrawerSwipeHandle"
        );

        // `modal: false` and `modal: DrawerMode::TrapFocus` suppress DrawerOverlay.
        let mut dom_non_modal = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    default_open: true,
                    modal: false,
                    disable_pointer_dismissal: true,
                    swipe_direction: DrawerSwipeDirection::Right,
                    DrawerContent {
                        portal_disabled: true,
                        DrawerHeader {
                            DrawerTitle { "Non-Modal" }
                        }
                    }
                }
            }
        });
        let mut muts_non_modal = dioxus::core::Mutations::default();
        dom_non_modal.rebuild(&mut muts_non_modal);
        assert_eq!(
            count_slot(&muts_non_modal.edits, "drawer-overlay"),
            0,
            "modal: false Drawer must suppress DrawerOverlay"
        );

        let mut dom_trap = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    default_open: true,
                    modal: DrawerMode::TrapFocus,
                    DrawerContent {
                        portal_disabled: true,
                        DrawerHeader {
                            DrawerTitle { "Trap Focus" }
                        }
                    }
                }
            }
        });
        let mut muts_trap = dioxus::core::Mutations::default();
        dom_trap.rebuild(&mut muts_trap);
        assert_eq!(
            count_slot(&muts_trap.edits, "drawer-overlay"),
            0,
            "DrawerMode::TrapFocus must suppress DrawerOverlay"
        );
    }

    #[test]
    fn drawer_swipe_area_renders_slot_and_flat_utility_safe_classes() {
        for forbidden in ["var(--", "calc(", "group-data-", "after:", "before:"] {
            assert!(
                !DRAWER_SWIPE_AREA_CLASS.contains(forbidden),
                "DRAWER_SWIPE_AREA_CLASS must not contain `{forbidden}`"
            );
        }

        let mut dom = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    swipe_direction: DrawerSwipeDirection::Down,
                    DrawerSwipeArea {
                        id: "edge-swipe-zone",
                        class: "inset-x-0 bottom-0 h-8",
                    }
                    DrawerContent {
                        portal_disabled: true,
                        DrawerHeader {
                            DrawerTitle { "Edge Drawer" }
                        }
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-slot" && val == "drawer-swipe-area"
            )),
            "DrawerSwipeArea must emit data-slot=\"drawer-swipe-area\""
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "id" && val == "edge-swipe-zone"
            )),
            "DrawerSwipeArea must forward props.id"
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
            "DrawerSwipeArea must emit role=\"presentation\""
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-swipe-direction" && val == "up"
            )),
            "DrawerSwipeArea must default swipe direction to opposite of root dismiss direction"
        );
    }

    #[test]
    fn drawer_detached_handle_and_payload_forwarding() {
        #[component]
        fn DetachedScenario() -> Element {
            let handle = use_drawer_handle::<String>();
            let active_payload = use_drawer_payload::<String>();
            let title_text = handle.payload().or(active_payload).unwrap_or_default();
            let nested_handle = use_drawer_handle::<String>();

            rsx! {
                div {
                    DrawerTrigger {
                        id: "ext-trigger-a",
                        handle: handle.clone(),
                        payload: Some(OverlayPayload::new("Alpha".to_string())),
                        "Open Alpha"
                    }
                    DrawerTrigger {
                        id: "ext-trigger-b",
                        handle: handle.clone(),
                        payload: Some(OverlayPayload::new("Beta".to_string())),
                        "Open Beta"
                    }
                    Drawer {
                        handle: handle.clone(),
                        default_open: true,
                        default_trigger_id: Some("ext-trigger-a".to_string()),
                        DrawerContent {
                            id: "detached-drawer-popup",
                            portal_disabled: true,
                            DrawerHeader {
                                DrawerTitle {
                                    "{title_text}"
                                }
                            }
                            DrawerNestedRoot {
                                handle: nested_handle.clone(),
                                trigger_id: Some("nested-trigger".to_string()),
                                DrawerContent {
                                    portal_disabled: true,
                                    DrawerHeader {
                                        DrawerTitle { "Nested" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let mut dom = VirtualDom::new(DetachedScenario);
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "id" && val == "ext-trigger-a"
            )),
            "external DrawerTrigger A must render outside Drawer"
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "id" && val == "ext-trigger-b"
            )),
            "external DrawerTrigger B must render outside Drawer"
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "id" && val == "detached-drawer-popup"
            )),
            "Drawer with handle must mount DrawerContent popup"
        );
    }
}
