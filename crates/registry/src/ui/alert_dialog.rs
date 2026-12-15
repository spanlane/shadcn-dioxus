//! Alert dialog components wrapping `monoxus::alert_dialog`.

use dioxus::prelude::*;
use monoxus::alert_dialog::{
    CloseAutoFocusEvent, EscapeKeyDownEvent, InteractOutsideEvent, OpenAutoFocusEvent,
    PointerDownOutsideEvent,
};
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::overlay::{DismissBehavior, PortalHost};

use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};

const ALERT_DIALOG_OVERLAY_CLASS: &str = "cn-alert-dialog-overlay fixed inset-0 z-50";
const ALERT_DIALOG_CONTENT_CLASS: &str = "cn-alert-dialog-content group/alert-dialog-content fixed top-1/2 left-1/2 z-50 grid w-full -translate-x-1/2 -translate-y-1/2 outline-none";
const ALERT_DIALOG_HEADER_CLASS: &str = "cn-alert-dialog-header";
const ALERT_DIALOG_FOOTER_CLASS: &str = "cn-alert-dialog-footer flex flex-col-reverse gap-2 group-data-[size=sm]/alert-dialog-content:grid group-data-[size=sm]/alert-dialog-content:grid-cols-2 sm:flex-row sm:justify-end";
const ALERT_DIALOG_MEDIA_CLASS: &str = "cn-alert-dialog-media";
const ALERT_DIALOG_TITLE_CLASS: &str = "cn-alert-dialog-title cn-font-heading";
const ALERT_DIALOG_DESCRIPTION_CLASS: &str = "cn-alert-dialog-description";

pub use shadcn_core::variants::AlertDialogSize;

#[derive(Clone, Copy)]
struct AlertDialogStyleContext {
    size: Signal<AlertDialogSize>,
}

fn alert_dialog_content_class(class: Option<&str>) -> String {
    crate::utils::cn2(ALERT_DIALOG_CONTENT_CLASS, class)
}

/// Properties for [`AlertDialog`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default)]
    pub children: Element,
}

/// Root state provider for a modal alert dialog, wrapping `monoxus::alert_dialog::Root`.
#[component]
pub fn AlertDialog(props: AlertDialogProps) -> Element {
    rsx! {
        monoxus::alert_dialog::Root {
            id: props.id,
            open: props.open,
            default_open: props.default_open,
            on_open_change: props.on_open_change,
            {props.children}
        }
    }
}

/// Properties for [`AlertDialogTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogTriggerProps {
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

/// Button that opens the enclosing [`AlertDialog`].
#[component]
pub fn AlertDialogTrigger(props: AlertDialogTriggerProps) -> Element {
    let merged_class = props.class.as_deref().map(|c| crate::utils::cn([c]));
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "alert-dialog-trigger",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::alert_dialog::Trigger {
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

/// Properties for [`AlertDialogPortal`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogPortalProps {
    #[props(default)]
    pub host: Option<PortalHost>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub force_mount: bool,
    #[props(default)]
    pub children: Element,
}

/// Portal container for [`AlertDialogOverlay`] and [`AlertDialogContent`].
#[component]
pub fn AlertDialogPortal(props: AlertDialogPortalProps) -> Element {
    rsx! {
        monoxus::alert_dialog::Portal {
            host: props.host,
            disabled: props.disabled,
            force_mount: props.force_mount,
            {props.children}
        }
    }
}

/// Properties for [`AlertDialogOverlay`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogOverlayProps {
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

/// Backdrop overlay rendered behind [`AlertDialogContent`].
#[component]
pub fn AlertDialogOverlay(props: AlertDialogOverlayProps) -> Element {
    let merged_class = crate::utils::cn2(ALERT_DIALOG_OVERLAY_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "alert-dialog-overlay",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::alert_dialog::Overlay {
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

/// Properties for [`AlertDialogContent`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogContentProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub size: AlertDialogSize,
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

/// Portaled modal alert dialog surface with backdrop overlay.
#[component]
pub fn AlertDialogContent(props: AlertDialogContentProps) -> Element {
    let mut size_sig = use_signal(|| props.size);
    if *size_sig.peek() != props.size {
        size_sig.set(props.size);
    }
    use_context_provider(|| AlertDialogStyleContext { size: size_sig });

    let merged_class = alert_dialog_content_class(props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "alert-dialog-content", None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        AlertDialogPortal {
            host: props.portal_host,
            disabled: props.portal_disabled,
            force_mount: props.force_mount || props.keep_mounted,
            AlertDialogOverlay {
                force_mount: props.force_mount,
                keep_mounted: props.keep_mounted,
            }
            monoxus::alert_dialog::Content {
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
            }
        }
    }
}

/// Properties for [`AlertDialogHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogHeaderProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Header container inside [`AlertDialogContent`].
#[component]
pub fn AlertDialogHeader(props: AlertDialogHeaderProps) -> Element {
    let merged_class = crate::utils::cn2(ALERT_DIALOG_HEADER_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "alert-dialog-header",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertDialogFooter`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogFooterProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Footer action row inside [`AlertDialogContent`].
#[component]
pub fn AlertDialogFooter(props: AlertDialogFooterProps) -> Element {
    let size = try_use_context::<AlertDialogStyleContext>()
        .map(|ctx| *ctx.size.read())
        .unwrap_or(AlertDialogSize::Default);
    let size_class = match size {
        AlertDialogSize::Sm => "grid grid-cols-2",
        AlertDialogSize::Default => "",
    };
    let merged_class = crate::utils::cn([
        ALERT_DIALOG_FOOTER_CLASS,
        size_class,
        props.class.as_deref().unwrap_or_default(),
    ]);

    rsx! {
        div {
            "data-slot": "alert-dialog-footer",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertDialogMedia`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogMediaProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Optional media/icon slot inside [`AlertDialogHeader`].
#[component]
pub fn AlertDialogMedia(props: AlertDialogMediaProps) -> Element {
    let merged_class = crate::utils::cn2(ALERT_DIALOG_MEDIA_CLASS, props.class.as_deref());

    rsx! {
        div {
            "data-slot": "alert-dialog-media",
            class: "{merged_class}",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertDialogTitle`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogTitleProps {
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

/// Accessible heading for [`AlertDialogContent`].
#[component]
pub fn AlertDialogTitle(props: AlertDialogTitleProps) -> Element {
    let merged_class = crate::utils::cn2(ALERT_DIALOG_TITLE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "alert-dialog-title",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::alert_dialog::Title {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertDialogDescription`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogDescriptionProps {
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

/// Accessible description text for [`AlertDialogContent`].
#[component]
pub fn AlertDialogDescription(props: AlertDialogDescriptionProps) -> Element {
    let merged_class = crate::utils::cn2(ALERT_DIALOG_DESCRIPTION_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "alert-dialog-description",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::alert_dialog::Description {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertDialogAction`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogActionProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub variant: ButtonVariant,
    #[props(default)]
    pub size: ButtonSize,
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

/// Confirming action button that closes the enclosing [`AlertDialog`].
#[component]
pub fn AlertDialogAction(props: AlertDialogActionProps) -> Element {
    let button_class = button_variants(props.variant, props.size, None);
    let merged_class = crate::utils::cn([
        button_class.as_str(),
        "cn-alert-dialog-action",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "alert-dialog-action", None, false),
            Attribute::new("data-variant", props.variant.as_str(), None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::alert_dialog::Action {
            id: props.id,
            class: merged_class,
            style: props.style,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`AlertDialogCancel`].
#[derive(Clone, PartialEq, Props)]
pub struct AlertDialogCancelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ButtonVariant::Outline)]
    pub variant: ButtonVariant,
    #[props(default)]
    pub size: ButtonSize,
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

/// Cancel button that receives initial focus and closes the enclosing [`AlertDialog`].
#[component]
pub fn AlertDialogCancel(props: AlertDialogCancelProps) -> Element {
    let button_class = button_variants(props.variant, props.size, None);
    let merged_class = crate::utils::cn([
        button_class.as_str(),
        "cn-alert-dialog-cancel",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "alert-dialog-cancel", None, false),
            Attribute::new("data-variant", props.variant.as_str(), None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        monoxus::alert_dialog::Cancel {
            id: props.id,
            class: merged_class,
            style: props.style,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

pub use self::{
    AlertDialog as Root,
    AlertDialogProps as RootProps,
    AlertDialogTrigger as Trigger,
    AlertDialogTriggerProps as TriggerProps,
    AlertDialogPortal as Portal,
    AlertDialogPortalProps as PortalProps,
    AlertDialogOverlay as Overlay,
    AlertDialogOverlayProps as OverlayProps,
    AlertDialogContent as Content,
    AlertDialogContentProps as ContentProps,
    AlertDialogHeader as Header,
    AlertDialogHeaderProps as HeaderProps,
    AlertDialogFooter as Footer,
    AlertDialogFooterProps as FooterProps,
    AlertDialogMedia as Media,
    AlertDialogMediaProps as MediaProps,
    AlertDialogTitle as Title,
    AlertDialogTitleProps as TitleProps,
    AlertDialogDescription as Description,
    AlertDialogDescriptionProps as DescriptionProps,
    AlertDialogAction as Action,
    AlertDialogActionProps as ActionProps,
    AlertDialogCancel as Cancel,
    AlertDialogCancelProps as CancelProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alert_dialog_size_and_content_class_defaults() {
        assert_eq!(AlertDialogSize::default(), AlertDialogSize::Default);
        assert_eq!(AlertDialogSize::Default.as_str(), "default");
        assert_eq!(AlertDialogSize::Sm.as_str(), "sm");

        let merged = alert_dialog_content_class(Some("tracking-wide"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        assert!(tokens.contains(&"fixed"), "missing `fixed` in: {merged}");
        assert!(tokens.contains(&"z-50"), "missing `z-50` in: {merged}");
        assert!(tokens.contains(&"grid"), "missing `grid` in: {merged}");
        assert!(
            tokens.contains(&"tracking-wide"),
            "missing `tracking-wide` in: {merged}"
        );
    }

    #[test]
    fn alert_dialog_mounts_with_actions_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                AlertDialog {
                    default_open: true,
                    AlertDialogTrigger { "Delete" }
                    AlertDialogContent {
                        size: AlertDialogSize::Sm,
                        AlertDialogHeader {
                            AlertDialogMedia { "!" }
                            AlertDialogTitle { "Are you sure?" }
                            AlertDialogDescription { "This action cannot be undone." }
                        }
                        AlertDialogFooter {
                            AlertDialogCancel { "Cancel" }
                            AlertDialogAction { "Continue" }
                        }
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
