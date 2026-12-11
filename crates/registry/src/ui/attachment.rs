#![forbid(unsafe_code)]

//! Attachment component family (`Attachment`, `AttachmentMedia`, `AttachmentContent`,
//! `AttachmentTitle`, `AttachmentDescription`, `AttachmentActions`, `AttachmentAction`,
//! `AttachmentTrigger`, `AttachmentGroup`).

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::ui::button::{Button, ButtonSize, ButtonType, ButtonVariant};
use crate::utils::cn;

const ATTACHMENT_BASE_CLASS: &str = "cn-attachment group/attachment relative flex max-w-full min-w-0 shrink-0 flex-wrap border bg-card text-card-foreground transition-colors has-[>a,>button]:hover:bg-muted/50 data-[state=error]:border-destructive/30 data-[state=idle]:border-dashed";
const ATTACHMENT_MEDIA_BASE_CLASS: &str = "cn-attachment-media relative flex aspect-square shrink-0 items-center justify-center overflow-hidden group-data-[state=error]/attachment:bg-destructive/10 group-data-[state=error]/attachment:text-destructive [&_svg]:pointer-events-none";
const ATTACHMENT_CONTENT_BASE_CLASS: &str = "cn-attachment-content max-w-full min-w-0 flex-1";
const ATTACHMENT_TITLE_BASE_CLASS: &str = "cn-attachment-title block max-w-full min-w-0 truncate group-data-[state=processing]/attachment:shimmer group-data-[state=uploading]/attachment:shimmer";
const ATTACHMENT_DESCRIPTION_BASE_CLASS: &str = "cn-attachment-description block max-w-full min-w-0 truncate text-muted-foreground group-data-[state=error]/attachment:text-destructive/80";
const ATTACHMENT_ACTIONS_BASE_CLASS: &str = "cn-attachment-actions flex shrink-0 items-center";
const ATTACHMENT_ACTION_BASE_CLASS: &str = "cn-attachment-action";
const ATTACHMENT_TRIGGER_BASE_CLASS: &str =
    "cn-attachment-trigger absolute inset-0 z-10 outline-none";
const ATTACHMENT_GROUP_BASE_CLASS: &str = "cn-attachment-group flex min-w-0 snap-x snap-mandatory no-scrollbar overflow-x-auto overscroll-x-contain *:data-[slot=attachment]:flex-none *:data-[slot=attachment]:snap-start";

/// Transfer or processing lifecycle state for [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentState {
    Idle,
    Uploading,
    Processing,
    Error,
    #[default]
    Done,
}

impl AttachmentState {
    /// Returns the canonical `data-state` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Uploading => "uploading",
            Self::Processing => "processing",
            Self::Error => "error",
            Self::Done => "done",
        }
    }
}

/// Density size variants for [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentSize {
    #[default]
    Default,
    Sm,
    Xs,
}

impl AttachmentSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }

    /// Returns the `.cn-*` size marker class.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-attachment-size-default",
            Self::Sm => "cn-attachment-size-sm",
            Self::Xs => "cn-attachment-size-xs",
        }
    }
}

/// Layout orientation for [`Attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl AttachmentOrientation {
    /// Returns the canonical `data-orientation` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    /// Returns the orientation classes for this attachment.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Horizontal => "cn-attachment-orientation-horizontal items-center",
            Self::Vertical => "cn-attachment-orientation-vertical flex-col",
        }
    }
}

/// Computes the merged Tailwind class list for [`Attachment`].
#[must_use]
pub fn attachment_variants(
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    class: Option<&str>,
) -> String {
    cn([
        ATTACHMENT_BASE_CLASS,
        size.cn_class(),
        orientation.cn_class(),
        class.unwrap_or_default(),
    ])
}

fn attachment_class(
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    interactive: bool,
    has_content: bool,
    has_media: bool,
    class: Option<&str>,
) -> String {
    let base = attachment_variants(size, orientation, None);
    let vertical_content_width = match (orientation, has_content) {
        (AttachmentOrientation::Vertical, true) => "w-30",
        _ => "",
    };
    let content_padding = match (size, has_content) {
        (AttachmentSize::Default, true) => "px-2.5 py-2",
        (AttachmentSize::Sm, true) => "px-2 py-1.5",
        (AttachmentSize::Xs, true) => "px-1.5 py-1",
        _ => "",
    };
    let media_padding = match (size, has_media) {
        (AttachmentSize::Default, true) => "p-2",
        (AttachmentSize::Sm, true) => "p-1.5",
        (AttachmentSize::Xs, true) => "p-1",
        _ => "",
    };
    cn([
        base.as_str(),
        if interactive { "hover:bg-muted/50" } else { "" },
        vertical_content_width,
        content_padding,
        media_padding,
        class.unwrap_or_default(),
    ])
}

/// Properties for [`Attachment`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentProps {
    /// Lifecycle state (`Idle`, `Uploading`, `Processing`, `Error`, `Done`).
    #[props(default)]
    pub state: AttachmentState,
    /// Density size variant.
    #[props(default)]
    pub size: AttachmentSize,
    /// Layout orientation (`Horizontal` or `Vertical`).
    #[props(default)]
    pub orientation: AttachmentOrientation,
    /// Blitz `has-[>a,>button]:hover:bg-muted/50` mitigation: applies `hover:bg-muted/50`.
    #[props(default = false)]
    pub interactive: bool,
    /// Blitz `has-data-[slot=attachment-content]` mitigation: applies content padding and
    /// vertical width (`w-30`).
    #[props(default = false)]
    pub has_content: bool,
    /// Blitz `has-data-[slot=attachment-media]` mitigation: applies media padding.
    #[props(default = false)]
    pub has_media: bool,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Attachment contents.
    #[props(default)]
    pub children: Element,
}

/// Displays a file or media attachment card with status, preview, metadata, and actions.
#[component]
pub fn Attachment(props: AttachmentProps) -> Element {
    let merged_class = attachment_class(
        props.size,
        props.orientation,
        props.interactive,
        props.has_content,
        props.has_media,
        props.class.as_deref(),
    );
    let base = vec![
        Attribute::new("data-slot", "attachment", None, false),
        Attribute::new("data-state", props.state.as_str(), None, false),
        Attribute::new("data-size", props.size.as_str(), None, false),
        Attribute::new("data-orientation", props.orientation.as_str(), None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Visual variants for [`AttachmentMedia`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentMediaVariant {
    #[default]
    Icon,
    Image,
}

impl AttachmentMediaVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Icon => "icon",
            Self::Image => "image",
        }
    }

    /// Returns the variant classes for this media slot.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Icon => "cn-attachment-media-variant-icon",
            Self::Image => {
                "cn-attachment-media-variant-image *:[img]:aspect-square *:[img]:w-full *:[img]:object-cover"
            }
        }
    }
}

/// Computes the merged Tailwind class list for [`AttachmentMedia`].
#[must_use]
pub fn attachment_media_variants(variant: AttachmentMediaVariant, class: Option<&str>) -> String {
    cn([
        ATTACHMENT_MEDIA_BASE_CLASS,
        variant.cn_class(),
        class.unwrap_or_default(),
    ])
}

/// Properties for [`AttachmentMedia`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentMediaProps {
    /// Media presentation variant (`Icon` or `Image`).
    #[props(default)]
    pub variant: AttachmentMediaVariant,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional HTML attributes forwarded onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Icon or thumbnail image content.
    #[props(default)]
    pub children: Element,
}

/// Square icon or thumbnail preview container inside an [`Attachment`].
#[component]
pub fn AttachmentMedia(props: AttachmentMediaProps) -> Element {
    let merged_class = attachment_media_variants(props.variant, props.class.as_deref());
    let base = vec![
        Attribute::new("data-slot", "attachment-media", None, false),
        Attribute::new("data-variant", props.variant.as_str(), None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`AttachmentContent`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentContentProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Metadata text column inside an [`Attachment`].
#[component]
pub fn AttachmentContent(props: AttachmentContentProps) -> Element {
    let merged_class = cn([
        ATTACHMENT_CONTENT_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "attachment-content", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`AttachmentTitle`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentTitleProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Truncated filename or primary label inside an [`AttachmentContent`].
#[component]
pub fn AttachmentTitle(props: AttachmentTitleProps) -> Element {
    let merged_class = cn([
        ATTACHMENT_TITLE_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "attachment-title", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`AttachmentDescription`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentDescriptionProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Secondary file size or status text inside an [`AttachmentContent`].
#[component]
pub fn AttachmentDescription(props: AttachmentDescriptionProps) -> Element {
    let merged_class = cn([
        ATTACHMENT_DESCRIPTION_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "attachment-description", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        span {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`AttachmentActions`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentActionsProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Action button group positioned inside an [`Attachment`].
#[component]
pub fn AttachmentActions(props: AttachmentActionsProps) -> Element {
    let merged_class = cn([
        ATTACHMENT_ACTIONS_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "attachment-actions", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`AttachmentAction`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentActionProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub gui_test_id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ButtonVariant::Ghost)]
    pub variant: ButtonVariant,
    #[props(default = ButtonSize::IconXs)]
    pub size: ButtonSize,
    #[props(default)]
    pub r#type: ButtonType,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub pending: bool,
    #[props(default, into)]
    pub href: Option<String>,
    #[props(default, into)]
    pub target: Option<String>,
    #[props(default, into)]
    pub rel: Option<String>,
    #[props(default)]
    pub on_press: Option<EventHandler<()>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Compact action button inside [`AttachmentActions`], defaulting to `Ghost` and `IconXs`.
#[component]
pub fn AttachmentAction(props: AttachmentActionProps) -> Element {
    let merged_class = cn([
        ATTACHMENT_ACTION_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "attachment-action",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        Button {
            id: props.id,
            gui_test_id: props.gui_test_id,
            class: merged_class,
            style: props.style,
            variant: props.variant,
            size: props.size,
            r#type: props.r#type,
            disabled: props.disabled,
            pending: props.pending,
            href: props.href,
            target: props.target,
            rel: props.rel,
            on_press: props.on_press,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`AttachmentTrigger`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentTriggerProps {
    /// HTML button `type` attribute when rendered as a `<button>` (defaults to `"button"`).
    #[props(default, into)]
    pub r#type: Option<String>,
    /// Optional polymorphic render callback receiving merged attributes instead of rendering `<button>`.
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional CSS classes merged via [`cn`].
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional `<button>` and global HTML attributes forwarded onto the rendered element.
    #[props(extends = button, extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional visually hidden or accessible trigger content.
    #[props(default)]
    pub children: Element,
}

/// Full-card overlay trigger inside an [`Attachment`] (e.g. to preview or download the file).
#[component]
pub fn AttachmentTrigger(props: AttachmentTriggerProps) -> Element {
    let merged_class = cn([
        ATTACHMENT_TRIGGER_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let mut base = vec![
        Attribute::new("data-slot", "attachment-trigger", None, false),
        Attribute::new("class", merged_class, None, false),
    ];
    if props.child.is_none() {
        let button_type = props.r#type.unwrap_or_else(|| "button".to_string());
        base.push(Attribute::new("type", button_type, None, false));
    }

    let merged = merge_props(base, props.attributes);

    if let Some(render_child) = props.child {
        return render_child.call(merged);
    }

    rsx! {
        button {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`AttachmentGroup`].
#[derive(Clone, PartialEq, Props)]
pub struct AttachmentGroupProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Horizontally scrollable snap strip for displaying multiple [`Attachment`] cards.
#[component]
pub fn AttachmentGroup(props: AttachmentGroupProps) -> Element {
    let merged_class = cn([
        ATTACHMENT_GROUP_BASE_CLASS,
        props.class.as_deref().unwrap_or_default(),
    ]);
    let merged = merge_props(
        vec![
            Attribute::new("data-slot", "attachment-group", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attachment_enums_variants_and_blitz_fallbacks() {
        assert_eq!(AttachmentState::default(), AttachmentState::Done);
        assert_eq!(AttachmentSize::default(), AttachmentSize::Default);
        assert_eq!(
            AttachmentOrientation::default(),
            AttachmentOrientation::Horizontal
        );
        assert_eq!(
            AttachmentMediaVariant::default(),
            AttachmentMediaVariant::Icon
        );

        assert_eq!(AttachmentState::Idle.as_str(), "idle");
        assert_eq!(AttachmentState::Uploading.as_str(), "uploading");
        assert_eq!(AttachmentState::Processing.as_str(), "processing");
        assert_eq!(AttachmentState::Error.as_str(), "error");
        assert_eq!(AttachmentState::Done.as_str(), "done");

        let classes = attachment_class(
            AttachmentSize::Sm,
            AttachmentOrientation::Vertical,
            true,
            true,
            true,
            Some("tracking-wide"),
        );
        let tokens: Vec<&str> = classes.split_whitespace().collect();
        assert!(tokens.contains(&"flex"), "got: {classes}");
        assert!(tokens.contains(&"flex-col"), "got: {classes}");
        assert!(tokens.contains(&"hover:bg-muted/50"), "got: {classes}");
        assert!(tokens.contains(&"w-30"), "got: {classes}");
        assert!(tokens.contains(&"p-1.5"), "got: {classes}");
        assert!(tokens.contains(&"tracking-wide"), "got: {classes}");

        let media = attachment_media_variants(AttachmentMediaVariant::Image, None);
        let media_tokens: Vec<&str> = media.split_whitespace().collect();
        assert!(media_tokens.contains(&"aspect-square"), "got: {media}");
        assert!(
            media_tokens.contains(&"*:[img]:object-cover"),
            "got: {media}"
        );

        let group_tokens: Vec<&str> = ATTACHMENT_GROUP_BASE_CLASS.split_whitespace().collect();
        assert!(group_tokens.contains(&"no-scrollbar"));
        assert!(!group_tokens.contains(&"scrollbar-none"));
        assert!(!group_tokens.contains(&"scroll-fade-x"));

        let base_tokens: Vec<&str> = ATTACHMENT_BASE_CLASS.split_whitespace().collect();
        assert!(base_tokens.contains(&"group/attachment"));

        let title_tokens: Vec<&str> = ATTACHMENT_TITLE_BASE_CLASS.split_whitespace().collect();
        assert!(title_tokens.contains(&"group-data-[state=processing]/attachment:shimmer"));
        assert!(title_tokens.contains(&"group-data-[state=uploading]/attachment:shimmer"));
    }

    #[test]
    fn attachment_action_defaults_to_ghost_icon_xs() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                rsx! {
                    AttachmentAction {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = captured.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! { button { ..attrs } }
                        }),
                    }
                }
            },
            captured_in_child,
        );
        dom.rebuild_in_place();

        let attrs = captured.borrow();
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-slot" && v == "attachment-action"),
            "got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-variant" && v == "ghost"),
            "got: {attrs:?}"
        );
        assert!(
            attrs
                .iter()
                .any(|(k, v)| k == "data-size" && v == "icon-xs"),
            "got: {attrs:?}"
        );
    }
}
