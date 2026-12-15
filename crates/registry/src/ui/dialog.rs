//! Modal dialog components wrapping `monoxus::dialog`.

use dioxus::prelude::*;
use monoxus::dialog::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent,
    PointerDownOutsideEvent,
};
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::overlay::{DismissBehavior, PortalHost};

use crate::ui::button::{Button, ButtonSize, ButtonVariant};

pub use monoxus::dialog::DialogMode;

const DIALOG_OVERLAY_CLASS: &str = "cn-dialog-overlay fixed inset-0 isolate z-50";
const DIALOG_CONTENT_CLASS: &str = "cn-dialog-content fixed top-1/2 left-1/2 z-50 w-full -translate-x-1/2 -translate-y-1/2 outline-none";
const DIALOG_HEADER_CLASS: &str = "cn-dialog-header flex flex-col";
const DIALOG_FOOTER_CLASS: &str =
    "cn-dialog-footer flex flex-col-reverse gap-2 sm:flex-row sm:justify-end";
const DIALOG_TITLE_CLASS: &str = "cn-dialog-title cn-font-heading";
const DIALOG_DESCRIPTION_CLASS: &str = "cn-dialog-description";

fn dialog_overlay_class(class: Option<&str>) -> String {
    crate::utils::cn2(DIALOG_OVERLAY_CLASS, class)
}

fn dialog_content_class(class: Option<&str>) -> String {
    let Some(extra) = class.map(str::trim).filter(|s| !s.is_empty()) else {
        return DIALOG_CONTENT_CLASS.to_owned();
    };
    thread_local! {
        static CACHE: std::cell::RefCell<Option<(String, String)>> =
            const { std::cell::RefCell::new(None) };
    }
    CACHE.with(|cache| {
        if let Some((cached_extra, cached_merged)) = cache.borrow().as_ref()
            && cached_extra == extra {
                return cached_merged.clone();
            }
        let merged = crate::utils::cn2(DIALOG_CONTENT_CLASS, Some(extra));
        *cache.borrow_mut() = Some((extra.to_owned(), merged.clone()));
        merged
    })
}

fn dialog_header_class(class: Option<&str>) -> String {
    let Some(extra) = class.map(str::trim).filter(|s| !s.is_empty()) else {
        return DIALOG_HEADER_CLASS.to_owned();
    };
    if extra == "sr-only" {
        static SR_ONLY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        return SR_ONLY
            .get_or_init(|| crate::utils::cn2(DIALOG_HEADER_CLASS, Some("sr-only")))
            .clone();
    }
    crate::utils::cn2(DIALOG_HEADER_CLASS, Some(extra))
}

/// Properties for [`Dialog`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogProps {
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

/// Root state provider for a dialog, wrapping `monoxus::dialog::DialogRoot`.
#[component]
pub fn Dialog(props: DialogProps) -> Element {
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

/// Properties for [`DialogTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogTriggerProps {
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

/// Button that opens the enclosing [`Dialog`].
#[component]
pub fn DialogTrigger(props: DialogTriggerProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "dialog-trigger", None, false)],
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

/// Properties for [`DialogPortal`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub children: Element,
}

/// Portal container for [`DialogOverlay`] and [`DialogContent`].
#[component]
pub fn DialogPortal(props: DialogPortalProps) -> Element {
    rsx! {
        monoxus::dialog::DialogPortal {
            host: props.host,
            disabled: props.disabled,
            force_mount: props.force_mount,
            {props.children}
        }
    }
}

/// Properties for [`DialogClose`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogCloseProps {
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

/// Button that closes the enclosing [`Dialog`].
#[component]
pub fn DialogClose(props: DialogCloseProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "dialog-close", None, false)],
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

/// Properties for [`DialogOverlay`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogOverlayProps {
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

/// Backdrop overlay rendered behind [`DialogContent`].
#[component]
pub fn DialogOverlay(props: DialogOverlayProps) -> Element {
    let merged_class = dialog_overlay_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "dialog-overlay", None, false)],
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

/// Properties for [`DialogContent`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogContentProps {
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
    #[props(default = true)]
    pub show_close_button: bool,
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

/// Portaled modal dialog panel with backdrop overlay and optional close button.
#[component]
pub fn DialogContent(props: DialogContentProps) -> Element {
    let merged_class = dialog_content_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "dialog-content", None, false)],
        props.attributes,
    );

    rsx! {
        DialogPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            DialogOverlay {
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
                        attributes: vec![Attribute::new("data-slot", "dialog-close", None, false)],
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    class: "cn-dialog-close",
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

/// Properties for [`DialogHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogHeaderProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Header section inside [`DialogContent`].
#[component]
pub fn DialogHeader(props: DialogHeaderProps) -> Element {
    let merged_class = dialog_header_class(props.class.as_deref());

    rsx! {
        div {
            "data-slot": "dialog-header",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`DialogFooter`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogFooterProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default = false)]
    pub show_close_button: bool,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Footer action row inside [`DialogContent`], with an optional close button.
#[component]
pub fn DialogFooter(props: DialogFooterProps) -> Element {
    let merged_class = crate::utils::cn2(DIALOG_FOOTER_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "dialog-footer",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
            if props.show_close_button {
                monoxus::dialog::DialogClose {
                    attributes: vec![Attribute::new("data-slot", "dialog-close", None, false)],
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                attributes: attrs,
                                "Close"
                            }
                        }
                    }),
                }
            }
        }
    }
}

/// Properties for [`DialogTitle`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogTitleProps {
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

/// Accessible heading for [`DialogContent`].
#[component]
pub fn DialogTitle(props: DialogTitleProps) -> Element {
    let merged_class = crate::utils::cn2(DIALOG_TITLE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "dialog-title", None, false)],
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

/// Properties for [`DialogDescription`].
#[derive(Clone, PartialEq, Props)]
pub struct DialogDescriptionProps {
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

/// Accessible description text for [`DialogContent`].
#[component]
pub fn DialogDescription(props: DialogDescriptionProps) -> Element {
    let merged_class = crate::utils::cn2(DIALOG_DESCRIPTION_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "dialog-description",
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
    Dialog as Root,
    DialogProps as RootProps,
    DialogTrigger as Trigger,
    DialogTriggerProps as TriggerProps,
    DialogPortal as Portal,
    DialogPortalProps as PortalProps,
    DialogClose as Close,
    DialogCloseProps as CloseProps,
    DialogOverlay as Overlay,
    DialogOverlayProps as OverlayProps,
    DialogContent as Content,
    DialogContentProps as ContentProps,
    DialogHeader as Header,
    DialogHeaderProps as HeaderProps,
    DialogFooter as Footer,
    DialogFooterProps as FooterProps,
    DialogTitle as Title,
    DialogTitleProps as TitleProps,
    DialogDescription as Description,
    DialogDescriptionProps as DescriptionProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_overlay_and_content_classes_merge_tokens() {
        let overlay = dialog_overlay_class(Some("tracking-wide"));
        let overlay_tokens: Vec<&str> = overlay.split_whitespace().collect();
        assert!(
            overlay_tokens.contains(&"fixed"),
            "missing `fixed` in: {overlay}"
        );
        assert!(
            overlay_tokens.contains(&"inset-0"),
            "missing `inset-0` in: {overlay}"
        );
        assert!(
            overlay_tokens.contains(&"z-50"),
            "missing `z-50` in: {overlay}"
        );
        assert!(
            overlay_tokens.contains(&"tracking-wide"),
            "missing `tracking-wide` in: {overlay}"
        );

        let content = dialog_content_class(Some("tracking-wide"));
        let content_tokens: Vec<&str> = content.split_whitespace().collect();
        assert!(
            content_tokens.contains(&"fixed"),
            "missing `fixed` in: {content}"
        );
        assert!(
            content_tokens.contains(&"z-50"),
            "missing `z-50` in: {content}"
        );
        assert!(
            content_tokens.contains(&"outline-none"),
            "missing `outline-none` in: {content}"
        );
        assert!(
            content_tokens.contains(&"tracking-wide"),
            "missing `tracking-wide` in: {content}"
        );
        assert_eq!(dialog_content_class(None), DIALOG_CONTENT_CLASS);
        assert_eq!(dialog_content_class(Some("  ")), DIALOG_CONTENT_CLASS);
        assert_eq!(dialog_content_class(Some("tracking-wide")), content);

        let sr_header = dialog_header_class(Some("sr-only"));
        let sr_header_tokens: Vec<&str> = sr_header.split_whitespace().collect();
        assert!(
            sr_header_tokens.contains(&"sr-only"),
            "missing `sr-only` in: {sr_header}"
        );
        assert_eq!(dialog_header_class(Some("sr-only")), sr_header);
        assert_eq!(dialog_header_class(None), DIALOG_HEADER_CLASS);
    }

    #[test]
    fn dialog_mounts_with_header_footer_and_close_button_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Dialog {
                    default_open: true,
                    DialogTrigger { "Open" }
                    DialogContent {
                        DialogHeader {
                            DialogTitle { "Edit profile" }
                            DialogDescription { "Make changes to your profile here." }
                        }
                        DialogFooter {
                            show_close_button: true,
                        }
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
