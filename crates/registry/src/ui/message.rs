//! Conversational message layout primitives with Blitz `:has()` mitigation props.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::utils::cn;

/// Horizontal alignment of a [`Message`] row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageAlign {
    /// Align message to the inline start (incoming).
    #[default]
    Start,
    /// Align message to the inline end (outgoing).
    End,
}

impl MessageAlign {
    /// Returns the `data-align` attribute string value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Properties for [`MessageGroup`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageGroupProps {
    /// Additional CSS classes merged with the base message group styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded to the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Message`] items.
    #[props(default)]
    pub children: Element,
}

/// Vertical stack grouping related [`Message`] items.
#[component]
pub fn MessageGroup(props: MessageGroupProps) -> Element {
    let class = cn([
        "cn-message-group flex min-w-0 flex-col",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "message-group", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`Message`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageProps {
    /// Inline alignment of the message (`start` or `end`).
    #[props(default)]
    pub align: MessageAlign,
    /// Explicit Blitz `:has()` fallback indicating this message contains a [`MessageFooter`].
    /// Sets `data-has-footer="true"` so [`MessageAvatar`] offsets vertically without `:has()`.
    #[props(default)]
    pub has_footer: bool,
    /// Explicit Blitz `:has()` fallback indicating this message renders a ghost bubble.
    /// Sets `data-ghost-bubble="true"` so [`MessageHeader`] and [`MessageFooter`] reset horizontal
    /// padding without `:has()`.
    #[props(default)]
    pub ghost_bubble: bool,
    /// Additional CSS classes merged with the base message styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded to the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Message sub-parts ([`MessageAvatar`], [`MessageContent`], etc.).
    #[props(default)]
    pub children: Element,
}

/// Container for a single message row.
#[component]
pub fn Message(props: MessageProps) -> Element {
    let class = cn([
        "cn-message group/message relative flex w-full min-w-0 data-[align=end]:flex-row-reverse",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let mut base = vec![
        Attribute::new("data-slot", "message", None, false),
        Attribute::new("data-align", props.align.as_str(), None, false),
        Attribute::new("class", class, None, false),
    ];
    if props.has_footer {
        base.push(Attribute::new("data-has-footer", "true", None, false));
    }
    if props.ghost_bubble {
        base.push(Attribute::new("data-ghost-bubble", "true", None, false));
    }
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`MessageAvatar`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageAvatarProps {
    /// Additional CSS classes merged with the base avatar container styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded to the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Avatar image or fallback content.
    #[props(default)]
    pub children: Element,
}

/// Avatar slot aligned to the bottom of a [`Message`].
#[component]
pub fn MessageAvatar(props: MessageAvatarProps) -> Element {
    let class = cn([
        "cn-message-avatar flex w-fit shrink-0 items-center justify-center self-end overflow-hidden rounded-full bg-muted group-data-[has-footer=true]/message:-translate-y-8",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "message-avatar", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`MessageContent`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageContentProps {
    /// Additional CSS classes merged with the base message content styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded to the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header, bubble, and footer content.
    #[props(default)]
    pub children: Element,
}

/// Main column holding a [`Message`]'s header, bubble(s), and footer.
#[component]
pub fn MessageContent(props: MessageContentProps) -> Element {
    let class = cn([
        "cn-message-content flex w-full min-w-0 flex-col wrap-break-word",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "message-content", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`MessageHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageHeaderProps {
    /// Additional CSS classes merged with the base header styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded to the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Author name, timestamp, or metadata elements.
    #[props(default)]
    pub children: Element,
}

/// Header metadata row displayed above message body content.
#[component]
pub fn MessageHeader(props: MessageHeaderProps) -> Element {
    let class = cn([
        "cn-message-header flex max-w-full min-w-0 items-center group-data-[ghost-bubble=true]/message:px-0",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "message-header", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}

/// Properties for [`MessageFooter`].
#[derive(Props, Clone, PartialEq)]
pub struct MessageFooterProps {
    /// Additional CSS classes merged with the base footer styling.
    #[props(default, into)]
    pub class: Option<String>,
    /// Additional global HTML attributes forwarded to the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Delivery status, reactions, or action controls.
    #[props(default)]
    pub children: Element,
}

/// Footer metadata row displayed below message body content.
#[component]
pub fn MessageFooter(props: MessageFooterProps) -> Element {
    let class = cn([
        "cn-message-footer flex max-w-full min-w-0 items-center group-data-[align=end]/message:justify-end group-data-[ghost-bubble=true]/message:px-0",
        props.class.as_deref().unwrap_or_default(),
    ]);
    let base = vec![
        Attribute::new("data-slot", "message-footer", None, false),
        Attribute::new("class", class, None, false),
    ];
    let merged = merge_props(base, props.attributes);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
