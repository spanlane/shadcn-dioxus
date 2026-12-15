//! Slide-over sheet components composed atop `monoxus::dialog`.

use dioxus::prelude::*;
use monoxus::dialog::{
    CloseAutoFocusEvent, DialogMode, EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent,
    PointerDownOutsideEvent,
};
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::overlay::{DismissBehavior, PortalHost};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};

const SHEET_OVERLAY_CLASS: &str = "cn-sheet-overlay fixed inset-0 z-50 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0";
const SHEET_CONTENT_CLASS: &str = "cn-sheet-content data-ending-style:opacity-0 data-starting-style:opacity-0 data-[side=bottom]:data-ending-style:translate-y-[2.5rem] data-[side=bottom]:data-starting-style:translate-y-[2.5rem] data-[side=left]:data-ending-style:translate-x-[-2.5rem] data-[side=left]:data-starting-style:translate-x-[-2.5rem] data-[side=right]:data-ending-style:translate-x-[2.5rem] data-[side=right]:data-starting-style:translate-x-[2.5rem] data-[side=top]:data-ending-style:translate-y-[-2.5rem] data-[side=top]:data-starting-style:translate-y-[-2.5rem]";
const SHEET_HEADER_CLASS: &str = "cn-sheet-header flex flex-col";
const SHEET_FOOTER_CLASS: &str = "cn-sheet-footer mt-auto flex flex-col";
const SHEET_TITLE_CLASS: &str = "cn-sheet-title cn-font-heading";
const SHEET_DESCRIPTION_CLASS: &str = "cn-sheet-description";

pub use shadcn_core::variants::SheetSide;

fn sheet_content_class(class: Option<&str>) -> String {
    crate::utils::cn2(SHEET_CONTENT_CLASS, class)
}

/// Properties for [`Sheet`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub mode: Option<DialogMode>,
    #[props(default)]
    pub children: Element,
}

/// Root state provider for a slide-over sheet, wrapping `monoxus::dialog::DialogRoot`.
#[component]
pub fn Sheet(props: SheetProps) -> Element {
    rsx! {
        monoxus::dialog::DialogRoot {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            mode: props.mode,
            {props.children}
        }
    }
}

/// Properties for [`SheetTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetTriggerProps {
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

/// Button that opens the enclosing [`Sheet`].
#[component]
pub fn SheetTrigger(props: SheetTriggerProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "sheet-trigger", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::dialog::DialogTrigger {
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

/// Properties for [`SheetClose`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetCloseProps {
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

/// Button that closes the enclosing [`Sheet`].
#[component]
pub fn SheetClose(props: SheetCloseProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "sheet-close", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::dialog::DialogClose {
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

/// Properties for [`SheetPortal`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub children: Element,
}

/// Portal container for [`SheetOverlay`] and [`SheetContent`].
#[component]
pub fn SheetPortal(props: SheetPortalProps) -> Element {
    rsx! {
        monoxus::dialog::DialogPortal {
            host: props.host,
            disabled: props.disabled,
            force_mount: props.force_mount,
            {props.children}
        }
    }
}

/// Properties for [`SheetOverlay`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetOverlayProps {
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

/// Backdrop overlay rendered behind [`SheetContent`].
#[component]
pub fn SheetOverlay(props: SheetOverlayProps) -> Element {
    let merged_class = crate::utils::cn2(SHEET_OVERLAY_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "sheet-overlay", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::dialog::DialogOverlay {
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

/// Properties for [`SheetContent`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub side: SheetSide,
    #[props(default = true)]
    pub show_close_button: bool,
    #[props(default, into)]
    pub aria_labelledby: Option<String>,
    #[props(default, into)]
    pub aria_describedby: Option<String>,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default = false)]
    pub keep_mounted: bool,
    #[props(default)]
    pub escape_key_down_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub interact_outside_behavior: Option<DismissBehavior>,
    #[props(default)]
    pub on_open_auto_focus: Option<EventHandler<OpenAutoFocusEvent>>,
    #[props(default)]
    pub on_close_auto_focus: Option<EventHandler<CloseAutoFocusEvent>>,
    #[props(default)]
    pub on_escape_key_down: Option<EventHandler<EscapeKeyDownEvent>>,
    #[props(default)]
    pub on_pointer_down_outside: Option<EventHandler<PointerDownOutsideEvent>>,
    #[props(default)]
    pub on_interact_outside: Option<EventHandler<InteractOutsideEvent>>,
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

/// Portaled slide-over panel with backdrop overlay and optional close button.
#[component]
pub fn SheetContent(props: SheetContentProps) -> Element {
    let merged_class = sheet_content_class(props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "sheet-content", None, false),
            Attribute::new("data-side", props.side.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        SheetPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            SheetOverlay {
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
            }
            monoxus::dialog::DialogContent {
                id: props.id,
                class: merged_class,
                style: props.style,
                aria_labelledby: props.aria_labelledby,
                aria_describedby: props.aria_describedby,
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
                escape_key_down_behavior: props.escape_key_down_behavior,
                interact_outside_behavior: props.interact_outside_behavior,
                on_open_auto_focus: props.on_open_auto_focus,
                on_close_auto_focus: props.on_close_auto_focus,
                on_escape_key_down: props.on_escape_key_down,
                on_pointer_down_outside: props.on_pointer_down_outside,
                on_interact_outside: props.on_interact_outside,
                child: props.child,
                attributes: attributes,
                {props.children}
                if props.show_close_button {
                    monoxus::dialog::DialogClose {
                        attributes: vec![Attribute::new("data-slot", "sheet-close", None, false)],
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    class: "cn-sheet-close",
                                    attributes: attrs,
                                    crate::icons::X {}
                                    span { class: "sr-only", "Close" }
                                }
                            }
                        }),
                    }
                }
            }
        }
    }
}

/// Properties for [`SheetHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetHeaderProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Header section inside [`SheetContent`].
#[component]
pub fn SheetHeader(props: SheetHeaderProps) -> Element {
    let merged_class = crate::utils::cn2(SHEET_HEADER_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "sheet-header",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`SheetFooter`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetFooterProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Footer section pinned to the bottom of [`SheetContent`].
#[component]
pub fn SheetFooter(props: SheetFooterProps) -> Element {
    let merged_class = crate::utils::cn2(SHEET_FOOTER_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "sheet-footer",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`SheetTitle`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetTitleProps {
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

/// Accessible heading for [`SheetContent`].
#[component]
pub fn SheetTitle(props: SheetTitleProps) -> Element {
    let merged_class = crate::utils::cn2(SHEET_TITLE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "sheet-title", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::dialog::DialogTitle {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`SheetDescription`].
#[derive(Clone, PartialEq, Props)]
pub struct SheetDescriptionProps {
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

/// Accessible description text for [`SheetContent`].
#[component]
pub fn SheetDescription(props: SheetDescriptionProps) -> Element {
    let merged_class = crate::utils::cn2(SHEET_DESCRIPTION_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "sheet-description",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::dialog::DialogDescription {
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
    Sheet as Root,
    SheetProps as RootProps,
    SheetTrigger as Trigger,
    SheetTriggerProps as TriggerProps,
    SheetClose as Close,
    SheetCloseProps as CloseProps,
    SheetPortal as Portal,
    SheetPortalProps as PortalProps,
    SheetOverlay as Overlay,
    SheetOverlayProps as OverlayProps,
    SheetContent as Content,
    SheetContentProps as ContentProps,
    SheetHeader as Header,
    SheetHeaderProps as HeaderProps,
    SheetFooter as Footer,
    SheetFooterProps as FooterProps,
    SheetTitle as Title,
    SheetTitleProps as TitleProps,
    SheetDescription as Description,
    SheetDescriptionProps as DescriptionProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_side_defaults_and_content_class_tokens() {
        assert_eq!(SheetSide::default(), SheetSide::Right);
        assert_eq!(SheetSide::Top.as_str(), "top");
        assert_eq!(SheetSide::Right.as_str(), "right");
        assert_eq!(SheetSide::Bottom.as_str(), "bottom");
        assert_eq!(SheetSide::Left.as_str(), "left");

        let merged = sheet_content_class(Some("tracking-wide"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        assert!(
            tokens.contains(&"data-starting-style:opacity-0"),
            "missing `data-starting-style:opacity-0` in: {merged}"
        );
        assert!(
            tokens.contains(&"data-ending-style:opacity-0"),
            "missing `data-ending-style:opacity-0` in: {merged}"
        );
        assert!(
            tokens.contains(&"data-[side=right]:data-starting-style:translate-x-[2.5rem]"),
            "missing `data-[side=right]:data-starting-style:translate-x-[2.5rem]` in: {merged}"
        );
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing `tracking-wide` in: {merged}"
        );
    }

    #[test]
    fn sheet_mounts_with_side_and_close_button_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Sheet {
                    default_open: true,
                    SheetTrigger { "Open" }
                    SheetContent {
                        side: SheetSide::Left,
                        SheetHeader {
                            SheetTitle { "Navigation" }
                            SheetDescription { "Browse workspace sections." }
                        }
                        SheetFooter {
                            SheetClose { "Done" }
                        }
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
