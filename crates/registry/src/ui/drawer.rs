//! Slide-in drawer components composed atop `monoxus::drawer`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::overlay::PortalHost;

pub use monoxus::drawer::{DrawerDirection, DrawerDragPhysics, DrawerMode, DrawerSnapPoint};

const DRAWER_OVERLAY_CLASS: &str = "cn-drawer-overlay fixed inset-0 z-50 opacity-100 transition-opacity duration-500 ease-[cubic-bezier(0.32,0.72,0,1)] select-none data-[interactive]:pointer-events-none data-[interactive]:opacity-0 data-starting-style:opacity-0 data-ending-style:pointer-events-none data-ending-style:opacity-0 data-[state=closed]:pointer-events-none data-[state=closed]:opacity-0 data-swiping:opacity-[var(--drawer-dim,1)] data-swiping:duration-0";
const DRAWER_CONTENT_CLASS: &str = "cn-drawer-content group/drawer-content fixed z-50 outline-none will-change-transform transition-[transform,opacity,filter] duration-500 ease-[cubic-bezier(0.32,0.72,0,1)] [--drawer-bleed:3rem] [--drawer-peek:1rem] [--drawer-stack-step:0.05] [--drawer-stack-scale:max(0,calc(1_-_(var(--nested-drawers,0)_*_var(--drawer-stack-step))))] [--drawer-stack-peek:calc(var(--nested-drawers,0)_*_var(--drawer-peek))] transform-[translate3d(var(--drawer-tx,0px),var(--drawer-ty,0px),0)_scale(var(--drawer-stack-scale,1))] after:content-[''] after:pointer-events-none after:absolute after:bg-(--drawer-bleed-background,var(--popover)) data-[vaul-drawer-direction=bottom]:inset-x-0 data-[vaul-drawer-direction=bottom]:bottom-0 data-[vaul-drawer-direction=bottom]:mt-24 data-[vaul-drawer-direction=bottom]:max-h-[80vh] data-[vaul-drawer-direction=bottom]:origin-bottom data-[vaul-drawer-direction=bottom]:[--drawer-tx:0px] data-[vaul-drawer-direction=bottom]:[--drawer-ty:calc(var(--drawer-snap-point-offset,0px)_+_var(--drawer-swipe-movement-y,0px)_-_var(--drawer-stack-peek))] data-[vaul-drawer-direction=bottom]:[--drawer-closed-transform:translate3d(0,100%,0)_scale(1)] data-[vaul-drawer-direction=bottom]:after:inset-x-0 data-[vaul-drawer-direction=bottom]:after:top-full data-[vaul-drawer-direction=bottom]:after:h-(--drawer-bleed) data-[vaul-drawer-direction=top]:inset-x-0 data-[vaul-drawer-direction=top]:top-0 data-[vaul-drawer-direction=top]:mb-24 data-[vaul-drawer-direction=top]:max-h-[80vh] data-[vaul-drawer-direction=top]:origin-top data-[vaul-drawer-direction=top]:[--drawer-tx:0px] data-[vaul-drawer-direction=top]:[--drawer-ty:calc(var(--drawer-snap-point-offset,0px)_+_var(--drawer-swipe-movement-y,0px)_+_var(--drawer-stack-peek))] data-[vaul-drawer-direction=top]:[--drawer-closed-transform:translate3d(0,-100%,0)_scale(1)] data-[vaul-drawer-direction=top]:after:inset-x-0 data-[vaul-drawer-direction=top]:after:bottom-full data-[vaul-drawer-direction=top]:after:h-(--drawer-bleed) data-[vaul-drawer-direction=left]:inset-y-0 data-[vaul-drawer-direction=left]:left-0 data-[vaul-drawer-direction=left]:w-3/4 data-[vaul-drawer-direction=left]:sm:max-w-sm data-[vaul-drawer-direction=left]:origin-left data-[vaul-drawer-direction=left]:[--drawer-tx:calc(var(--drawer-snap-point-offset,0px)_+_var(--drawer-swipe-movement-x,0px)_+_var(--drawer-stack-peek))] data-[vaul-drawer-direction=left]:[--drawer-ty:0px] data-[vaul-drawer-direction=left]:[--drawer-closed-transform:translate3d(-100%,0,0)_scale(1)] data-[vaul-drawer-direction=left]:after:inset-y-0 data-[vaul-drawer-direction=left]:after:right-full data-[vaul-drawer-direction=left]:after:w-(--drawer-bleed) data-[vaul-drawer-direction=right]:inset-y-0 data-[vaul-drawer-direction=right]:right-0 data-[vaul-drawer-direction=right]:w-3/4 data-[vaul-drawer-direction=right]:sm:max-w-sm data-[vaul-drawer-direction=right]:origin-right data-[vaul-drawer-direction=right]:[--drawer-tx:calc(var(--drawer-snap-point-offset,0px)_+_var(--drawer-swipe-movement-x,0px)_-_var(--drawer-stack-peek))] data-[vaul-drawer-direction=right]:[--drawer-ty:0px] data-[vaul-drawer-direction=right]:[--drawer-closed-transform:translate3d(100%,0,0)_scale(1)] data-[vaul-drawer-direction=right]:after:inset-y-0 data-[vaul-drawer-direction=right]:after:left-full data-[vaul-drawer-direction=right]:after:w-(--drawer-bleed) data-starting-style:transform-(--drawer-closed-transform) data-ending-style:transform-(--drawer-closed-transform) data-[state=closed]:transform-(--drawer-closed-transform) data-swiping:duration-0 data-[nested-open]:overflow-hidden data-[nested-open]:brightness-95";
const DRAWER_HANDLE_CLASS: &str = "cn-drawer-handle mx-auto hidden shrink-0 group-data-[vaul-drawer-direction=bottom]/drawer-content:block";
const DRAWER_HEADER_CLASS: &str = "cn-drawer-header flex flex-col max-md:group-data-[vaul-drawer-direction=bottom]/drawer-content:text-center max-md:group-data-[vaul-drawer-direction=top]/drawer-content:text-center";
const DRAWER_FOOTER_CLASS: &str = "cn-drawer-footer mt-auto flex flex-col";
const DRAWER_TITLE_CLASS: &str = "cn-drawer-title cn-font-heading";
const DRAWER_DESCRIPTION_CLASS: &str = "cn-drawer-description";

fn drawer_content_class(class: Option<&str>) -> String {
    crate::utils::cn2(DRAWER_CONTENT_CLASS, class)
}

fn drawer_handle_class(direction: DrawerDirection, class: Option<&str>) -> String {
    let blitz_visible = (direction == DrawerDirection::Bottom).then_some("block");
    crate::utils::cn([
        DRAWER_HANDLE_CLASS,
        blitz_visible.unwrap_or_default(),
        class.unwrap_or_default(),
    ])
}

fn drawer_header_class(direction: Option<DrawerDirection>, class: Option<&str>) -> String {
    let blitz_align = matches!(
        direction,
        Some(DrawerDirection::Bottom | DrawerDirection::Top)
    )
    .then_some("text-center md:text-start");
    match blitz_align {
        Some(align) => crate::utils::cn([
            DRAWER_HEADER_CLASS,
            align,
            class.unwrap_or_default(),
        ]),
        None => crate::utils::cn2(DRAWER_HEADER_CLASS, class),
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
    #[props(default)]
    pub direction: DrawerDirection,
    #[props(default)]
    pub dir: Option<monoxus::foundation::shared::Direction>,
    #[props(default)]
    pub snap_points: Vec<DrawerSnapPoint>,
    #[props(default)]
    pub active_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub default_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub on_snap_point_change: Option<EventHandler<Option<DrawerSnapPoint>>>,
    #[props(default)]
    pub modal_above: Option<DrawerSnapPoint>,
    #[props(default = true)]
    pub dismissible: bool,
    #[props(default = true)]
    pub modal: bool,
    #[props(default = true)]
    pub should_scale_background: bool,
    #[props(default = false)]
    pub nested: bool,
    #[props(default)]
    pub physics: Option<DrawerDragPhysics>,
    #[props(default)]
    pub children: Element,
}

/// Root state provider for a drawer, wrapping `monoxus::drawer::DrawerRoot`.
#[component]
pub fn Drawer(props: DrawerProps) -> Element {
    rsx! {
        monoxus::drawer::DrawerRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_details: props.on_open_change_details,
            on_open_change_complete: props.on_open_change_complete,
            on_dismiss_attempt: props.on_dismiss_attempt,
            direction: props.direction,
            dir: props.dir,
            snap_points: props.snap_points,
            active_snap_point: props.active_snap_point,
            default_snap_point: props.default_snap_point,
            on_snap_point_change: props.on_snap_point_change,
            modal_above: props.modal_above,
            dismissible: props.dismissible,
            modal: props.modal,
            should_scale_background: props.should_scale_background,
            nested: props.nested,
            physics: props.physics,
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
    #[props(default)]
    pub direction: DrawerDirection,
    #[props(default)]
    pub dir: Option<monoxus::foundation::shared::Direction>,
    #[props(default)]
    pub snap_points: Vec<DrawerSnapPoint>,
    #[props(default)]
    pub active_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub default_snap_point: Option<DrawerSnapPoint>,
    #[props(default)]
    pub on_snap_point_change: Option<EventHandler<Option<DrawerSnapPoint>>>,
    #[props(default)]
    pub modal_above: Option<DrawerSnapPoint>,
    #[props(default = true)]
    pub dismissible: bool,
    #[props(default = true)]
    pub modal: bool,
    #[props(default = true)]
    pub should_scale_background: bool,
    #[props(default)]
    pub physics: Option<DrawerDragPhysics>,
    #[props(default)]
    pub children: Element,
}

/// Nested drawer root composed inside a parent [`Drawer`].
#[component]
pub fn DrawerNestedRoot(props: DrawerNestedRootProps) -> Element {
    rsx! {
        monoxus::drawer::DrawerNestedRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            on_open_change_details: props.on_open_change_details,
            on_open_change_complete: props.on_open_change_complete,
            on_dismiss_attempt: props.on_dismiss_attempt,
            direction: props.direction,
            dir: props.dir,
            snap_points: props.snap_points,
            active_snap_point: props.active_snap_point,
            default_snap_point: props.default_snap_point,
            on_snap_point_change: props.on_snap_point_change,
            modal_above: props.modal_above,
            dismissible: props.dismissible,
            modal: props.modal,
            should_scale_background: props.should_scale_background,
            physics: props.physics,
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

/// Background content wrapper that scales and projects `--drawer-progress` / `--drawer-expand`
/// when `should_scale_background` is enabled on the enclosing [`Drawer`].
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
    #[props(default = false)]
    pub disabled: bool,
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
            disabled: props.disabled,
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

/// Backdrop overlay rendered behind [`DrawerContent`].
#[component]
pub fn DrawerOverlay(props: DrawerOverlayProps) -> Element {
    let merged_class = crate::utils::cn2(DRAWER_OVERLAY_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-overlay", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerOverlay {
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
    pub portal_host: Option<PortalHost>,
    #[props(default = false)]
    pub portal_disabled: bool,
    /// Renders a decorative [`DrawerHandle`] drag pill at the top of bottom drawers when `true`.
    #[props(default = true)]
    pub show_handle: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Portaled drawer panel with backdrop overlay and direction-aware drag handle bar.
#[component]
pub fn DrawerContent(props: DrawerContentProps) -> Element {
    let is_modal = monoxus::drawer::use_drawer_context().is_modal();
    let merged_class = drawer_content_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-content", None, false)],
        props.attributes,
    );

    rsx! {
        DrawerPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            if is_modal {
                DrawerOverlay {
                    force_mount: props.force_mount,
                    keep_mounted: props.keep_mounted,
                }
            }
            monoxus::drawer::DrawerContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                aria_labelledby: props.aria_labelledby,
                aria_describedby: props.aria_describedby,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                child: props.child,
                attributes: attributes,
                if props.show_handle {
                    DrawerHandle {}
                }
                {props.children}
            }
        }
    }
}

/// Properties for [`DrawerHandle`].
#[derive(Clone, PartialEq, Props)]
pub struct DrawerHandleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    /// When `true`, renders a keyboard-focusable `<button>` that steps snap points on click/arrow keys.
    /// Defaults to `false`, rendering a non-focusable `<div aria-hidden="true">` drag pill.
    #[props(default = false)]
    pub interactive: bool,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Drag handle pill wrapping `monoxus::drawer::DrawerHandle`.
#[component]
pub fn DrawerHandle(props: DrawerHandleProps) -> Element {
    let direction = monoxus::drawer::use_drawer_context().direction();
    let merged_class = drawer_handle_class(direction, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "drawer-handle", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::drawer::DrawerHandle {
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
    let direction = monoxus::drawer::try_use_drawer_context().map(|ctx| ctx.direction());
    let merged_class = drawer_header_class(direction, props.class.as_deref());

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawer_class_helpers_apply_blitz_direction_tokens() {
        let overlay = crate::utils::cn2(DRAWER_OVERLAY_CLASS, Some("bg-black/40"));
        let overlay_tokens: Vec<&str> = overlay.split_whitespace().collect();
        assert!(overlay_tokens.contains(&"transition-opacity"));
        assert!(overlay_tokens.contains(&"duration-500"));
        assert!(overlay_tokens.contains(&"ease-[cubic-bezier(0.32,0.72,0,1)]"));
        assert!(overlay_tokens.contains(&"data-starting-style:opacity-0"));
        assert!(overlay_tokens.contains(&"data-ending-style:opacity-0"));
        assert!(overlay_tokens.contains(&"data-[state=closed]:opacity-0"));
        assert!(overlay_tokens.contains(&"data-swiping:duration-0"));
        assert!(overlay_tokens.contains(&"bg-black/40"));

        let content = drawer_content_class(Some("tracking-wide"));
        let content_tokens: Vec<&str> = content.split_whitespace().collect();
        assert!(content_tokens.contains(&"fixed"));
        assert!(content_tokens.contains(&"z-50"));
        assert!(content_tokens.contains(&"duration-500"));
        assert!(content_tokens.contains(&"ease-[cubic-bezier(0.32,0.72,0,1)]"));
        assert!(content_tokens.contains(&"data-swiping:duration-0"));
        assert!(content_tokens.contains(&"data-starting-style:transform-(--drawer-closed-transform)"));
        assert!(content_tokens.contains(&"data-ending-style:transform-(--drawer-closed-transform)"));
        assert!(content_tokens.contains(&"data-[state=closed]:transform-(--drawer-closed-transform)"));
        assert!(content_tokens.contains(&"data-[nested-open]:overflow-hidden"));
        assert!(content_tokens.contains(&"data-[nested-open]:brightness-95"));
        assert!(content_tokens.contains(&"after:bg-(--drawer-bleed-background,var(--popover))"));
        assert!(content_tokens.contains(&"data-[vaul-drawer-direction=bottom]:after:top-full"));
        assert!(content_tokens.contains(&"data-[vaul-drawer-direction=top]:after:bottom-full"));
        assert!(content_tokens.contains(&"data-[vaul-drawer-direction=left]:after:right-full"));
        assert!(content_tokens.contains(&"data-[vaul-drawer-direction=right]:after:left-full"));
        assert!(content_tokens.contains(&"tracking-wide"));
        assert!(content.contains("--drawer-swipe-movement-y"));
        assert!(content.contains("--drawer-swipe-movement-x"));
        assert!(content.contains("--drawer-snap-point-offset"));
        assert!(content.contains("--nested-drawers"));
        assert!(content.contains("translate3d(0,100%,0)"));
        assert!(content.contains("translate3d(0,-100%,0)"));
        assert!(content.contains("translate3d(-100%,0,0)"));
        assert!(content.contains("translate3d(100%,0,0)"));

        let bottom_handle = drawer_handle_class(DrawerDirection::Bottom, Some("tracking-wide"));
        let bottom_tokens: Vec<&str> = bottom_handle.split_whitespace().collect();
        assert!(bottom_tokens.contains(&"block"));
        assert!(bottom_tokens.contains(&"shrink-0"));
        assert!(bottom_tokens.contains(&"tracking-wide"));

        let right_handle = drawer_handle_class(DrawerDirection::Right, None);
        let right_tokens: Vec<&str> = right_handle.split_whitespace().collect();
        assert!(right_tokens.contains(&"hidden"));
        assert!(!right_tokens.contains(&"block"));

        let bottom_header =
            drawer_header_class(Some(DrawerDirection::Bottom), Some("tracking-wide"));
        let header_tokens: Vec<&str> = bottom_header.split_whitespace().collect();
        assert!(header_tokens.contains(&"flex"));
        assert!(header_tokens.contains(&"text-center"));
        assert!(header_tokens.contains(&"md:text-start"));
        assert!(header_tokens.contains(&"tracking-wide"));

        let left_header = drawer_header_class(Some(DrawerDirection::Left), None);
        let left_tokens: Vec<&str> = left_header.split_whitespace().collect();
        assert!(left_tokens.contains(&"flex-col"));
        assert!(!left_tokens.contains(&"text-center"));
        assert!(!left_tokens.contains(&"md:text-start"));
    }

    #[test]
    fn drawer_mounts_with_content_header_footer_and_handle_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    default_open: true,
                    direction: DrawerDirection::Bottom,
                    DrawerTrigger { "Open" }
                    DrawerContent {
                        portal_disabled: true,
                        class: "bg-popover",
                        DrawerHeader {
                            DrawerTitle { "Move Goal" }
                            DrawerDescription { "Set your daily activity goal." }
                        }
                        DrawerFooter {
                            DrawerClose { "Cancel" }
                        }
                    }
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let overlay_slot_count = mutations
            .edits
            .iter()
            .filter(|edit| {
                matches!(
                    edit,
                    dioxus::core::Mutation::SetAttribute {
                        name,
                        value: dioxus::core::AttributeValue::Text(val),
                        ..
                    } if name == "data-slot" && val == "drawer-overlay"
                )
            })
            .count();
        assert_eq!(
            overlay_slot_count, 1,
            "Modal DrawerContent should mount DrawerOverlay"
        );

        let handle_slot_count = mutations
            .edits
            .iter()
            .filter(|edit| {
                matches!(
                    edit,
                    dioxus::core::Mutation::SetAttribute {
                        name,
                        value: dioxus::core::AttributeValue::Text(val),
                        ..
                    } if name == "data-slot" && val == "drawer-handle"
                )
            })
            .count();
        let handle_marker_count = mutations
            .edits
            .iter()
            .filter(|edit| {
                matches!(
                    edit,
                    dioxus::core::Mutation::SetAttribute { name, .. }
                        if name == "data-drawer-handle"
                )
            })
            .count();
        assert_eq!(
            handle_slot_count, 1,
            "DrawerContent should render exactly one handle by default"
        );
        assert_eq!(
            handle_marker_count, 1,
            "DrawerContent default handle must render monoxus DrawerHandle"
        );
        assert!(
            !mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "style" && val.contains("background-color:")
            )),
            "DrawerContent must not emit inline background-color edge_style"
        );

        // Non-modal Drawer suppresses DrawerOverlay completely and default DrawerHandle is a non-focusable `<div>`.
        let mut dom_non_modal = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    default_open: true,
                    modal: false,
                    direction: DrawerDirection::Right,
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
        assert!(
            !muts_non_modal.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "data-slot" && val == "drawer-overlay"
            )),
            "modal: false Drawer must suppress DrawerOverlay"
        );
        assert!(
            !muts_non_modal.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "type" && val == "button"
            )),
            "default DrawerHandle must render non-focusable <div> without type=button"
        );
        assert!(
            muts_non_modal.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "aria-hidden" && val == "true"
            )),
            "default DrawerHandle must set aria-hidden=true"
        );

        // `show_handle: false` suppresses the default handle; explicit `DrawerHandle { interactive: true }` opts in.
        let mut dom_no_handle = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    default_open: true,
                    direction: DrawerDirection::Bottom,
                    DrawerContent {
                        portal_disabled: true,
                        show_handle: false,
                        DrawerHeader {
                            DrawerTitle { "No Handle" }
                        }
                    }
                }
            }
        });
        let mut muts_no_handle = dioxus::core::Mutations::default();
        dom_no_handle.rebuild(&mut muts_no_handle);
        assert!(
            !muts_no_handle.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. } if name == "data-drawer-handle"
            )),
            "show_handle: false must omit DrawerHandle"
        );

        let mut dom_interactive_handle = VirtualDom::new(|| {
            rsx! {
                Drawer {
                    default_open: true,
                    direction: DrawerDirection::Bottom,
                    DrawerContent {
                        portal_disabled: true,
                        show_handle: false,
                        DrawerHandle { interactive: true }
                        DrawerHeader {
                            DrawerTitle { "Interactive Handle" }
                        }
                    }
                }
            }
        });
        let mut muts_interactive = dioxus::core::Mutations::default();
        dom_interactive_handle.rebuild(&mut muts_interactive);
        assert!(
            muts_interactive.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. } if name == "data-drawer-handle"
            )),
            "explicit interactive DrawerHandle must mount"
        );
        assert!(
            muts_interactive.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "type" && val == "button"
            )),
            "interactive DrawerHandle must render <button type=button>"
        );
    }
}
