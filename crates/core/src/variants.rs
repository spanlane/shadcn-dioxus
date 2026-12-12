//! Canonical component variant, size, orientation, and alignment enums shared
//! across `shadcn-dioxus` registry templates and host-agnostic renderers.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Visual variants for `Alert`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

impl AlertVariant {
    /// Returns the canonical lowercase variant name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-alert-variant-default",
            Self::Destructive => "cn-alert-variant-destructive",
        }
    }
}

/// Size variants for `AlertDialogContent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AlertDialogSize {
    #[default]
    Default,
    Sm,
}

impl AlertDialogSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Transfer or processing lifecycle state for `Attachment`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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

/// Density size variants for `Attachment`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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

/// Layout orientation for `Attachment`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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

/// Visual variants for `AttachmentMedia`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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

/// Size variants for `Avatar` and `AvatarGroupCount`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum AvatarSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl AvatarSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }

    /// Returns explicit sizing classes for `AvatarGroupCount` as a Blitz
    /// Native fallback for `group-has-data-[size=*]/avatar-group:*` (`DEC-B2-05`).
    #[must_use]
    pub const fn group_count_fallback_class(self) -> &'static str {
        match self {
            Self::Default => "size-8 [&>svg]:size-4",
            Self::Sm => "size-6 [&>svg]:size-3",
            Self::Lg => "size-10 [&>svg]:size-5",
        }
    }
}

/// Visual variants for `Badge`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

impl BadgeVariant {
    /// Returns the lowercase variant name emitted in `data-variant`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Link => "link",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-badge-variant-default",
            Self::Secondary => "cn-badge-variant-secondary",
            Self::Destructive => "cn-badge-variant-destructive",
            Self::Outline => "cn-badge-variant-outline",
            Self::Ghost => "cn-badge-variant-ghost",
            Self::Link => "cn-badge-variant-link",
        }
    }
}

/// Visual variants for `Bubble`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BubbleVariant {
    #[default]
    Default,
    Secondary,
    Muted,
    Tinted,
    Outline,
    Ghost,
    Destructive,
}

impl BubbleVariant {
    /// Returns the lowercase variant name emitted in `data-variant`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Muted => "muted",
            Self::Tinted => "tinted",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-bubble-variant-default",
            Self::Secondary => "cn-bubble-variant-secondary",
            Self::Muted => "cn-bubble-variant-muted",
            Self::Tinted => "cn-bubble-variant-tinted",
            Self::Outline => "cn-bubble-variant-outline",
            Self::Ghost => "cn-bubble-variant-ghost",
            Self::Destructive => "cn-bubble-variant-destructive",
        }
    }
}

/// Horizontal alignment for `Bubble` and `BubbleReactions`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BubbleAlign {
    #[default]
    Start,
    End,
}

impl BubbleAlign {
    /// Returns the lowercase alignment name emitted in `data-align`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }

    /// Returns the `.cn-*` alignment marker class for `BubbleReactions`.
    #[must_use]
    pub const fn reactions_class(self) -> &'static str {
        match self {
            Self::Start => "cn-bubble-reactions-align-start",
            Self::End => "cn-bubble-reactions-align-end",
        }
    }
}

/// Vertical side placement for `BubbleReactions`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BubbleReactionsSide {
    Top,
    #[default]
    Bottom,
}

impl BubbleReactionsSide {
    /// Returns the lowercase side name emitted in `data-side`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }

    /// Returns the `.cn-*` side marker class for `BubbleReactions`.
    #[must_use]
    pub const fn reactions_class(self) -> &'static str {
        match self {
            Self::Top => "cn-bubble-reactions-side-top",
            Self::Bottom => "cn-bubble-reactions-side-bottom",
        }
    }
}

/// Visual style variants for `Button`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ButtonVariant {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}

impl ButtonVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
            Self::Link => "link",
        }
    }

    /// Returns the zero-based table index for this variant.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Default => 0,
            Self::Outline => 1,
            Self::Secondary => 2,
            Self::Ghost => 3,
            Self::Destructive => 4,
            Self::Link => 5,
        }
    }

    /// Returns the `.cn-*` style marker token for this variant.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-button-variant-default",
            Self::Outline => "cn-button-variant-outline",
            Self::Secondary => "cn-button-variant-secondary",
            Self::Ghost => "cn-button-variant-ghost",
            Self::Destructive => "cn-button-variant-destructive",
            Self::Link => "cn-button-variant-link",
        }
    }
}

/// Size variants for `Button`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ButtonSize {
    #[default]
    Default,
    Xs,
    Sm,
    Lg,
    Icon,
    IconXs,
    IconSm,
    IconLg,
}

impl ButtonSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Lg => "lg",
            Self::Icon => "icon",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
            Self::IconLg => "icon-lg",
        }
    }

    /// Returns the zero-based table index for this size.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Default => 0,
            Self::Xs => 1,
            Self::Sm => 2,
            Self::Lg => 3,
            Self::Icon => 4,
            Self::IconXs => 5,
            Self::IconSm => 6,
            Self::IconLg => 7,
        }
    }

    /// Returns the `.cn-*` style marker token for this size.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-button-size-default",
            Self::Xs => "cn-button-size-xs",
            Self::Sm => "cn-button-size-sm",
            Self::Lg => "cn-button-size-lg",
            Self::Icon => "cn-button-size-icon",
            Self::IconXs => "cn-button-size-icon-xs",
            Self::IconSm => "cn-button-size-icon-sm",
            Self::IconLg => "cn-button-size-icon-lg",
        }
    }
}

/// Layout orientation for `ButtonGroup`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ButtonGroupOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl ButtonGroupOrientation {
    /// Returns the canonical `data-orientation` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    /// Returns the orientation classes for this button group.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Horizontal => {
                "cn-button-group-orientation-horizontal [&>*:not(:first-child)]:rounded-s-none [&>*:not(:first-child)]:border-s-0 [&>*:not(:last-child)]:rounded-e-none"
            }
            Self::Vertical => {
                "cn-button-group-orientation-vertical flex-col [&>*:not(:first-child)]:rounded-t-none [&>*:not(:first-child)]:border-t-0 [&>*:not(:last-child)]:rounded-b-none"
            }
        }
    }
}

/// Caption layout mode for `Calendar` and `RangeCalendar`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CalendarCaptionLayout {
    #[default]
    Label,
    Dropdown,
    DropdownMonths,
    DropdownYears,
}

impl CalendarCaptionLayout {
    /// Returns the canonical lowercase caption layout value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Label => "label",
            Self::Dropdown => "dropdown",
            Self::DropdownMonths => "dropdown-months",
            Self::DropdownYears => "dropdown-years",
        }
    }
}

/// Size variants for `Card`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CardSize {
    #[default]
    Default,
    Sm,
}

impl CardSize {
    /// Returns the lowercase size name emitted in `data-size`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Visual indicator style rendered next to each row in `ChartTooltipContent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ChartTooltipIndicator {
    #[default]
    Dot,
    Line,
    Dashed,
}

impl ChartTooltipIndicator {
    /// Returns the canonical lowercase indicator style name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dot => "dot",
            Self::Line => "line",
            Self::Dashed => "dashed",
        }
    }
}

/// Vertical alignment for `ChartLegendContent`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ChartLegendAlign {
    Top,
    #[default]
    Bottom,
}

impl ChartLegendAlign {
    /// Returns the canonical lowercase alignment name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

/// Visual variants for `ContextMenuItem`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ContextMenuItemVariant {
    /// Standard menu item styling (`data-variant="default"`).
    #[default]
    Default,
    /// Destructive action styling (`data-variant="destructive"`).
    Destructive,
}

impl ContextMenuItemVariant {
    /// Returns the `data-variant` attribute value for this variant.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
        }
    }
}

/// Horizontal cell alignment for `DataTableColumn` headers and cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum DataTableAlign {
    #[default]
    Left,
    Center,
    Right,
}

impl DataTableAlign {
    /// Returns the canonical lowercase alignment name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
        }
    }

    /// Returns the Tailwind text alignment class.
    #[must_use]
    pub const fn text_class(self) -> &'static str {
        match self {
            Self::Left => "text-start",
            Self::Center => "text-center",
            Self::Right => "text-end",
        }
    }

    /// Returns the Tailwind flex justify alignment class.
    #[must_use]
    pub const fn justify_class(self) -> &'static str {
        match self {
            Self::Left => "justify-start",
            Self::Center => "justify-center",
            Self::Right => "justify-end",
        }
    }
}

/// Visual variants for `DropdownMenuItem`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum DropdownMenuItemVariant {
    /// Standard menu item styling (`data-variant="default"`).
    #[default]
    Default,
    /// Destructive action styling (`data-variant="destructive"`).
    Destructive,
}

impl DropdownMenuItemVariant {
    /// Returns the `data-variant` attribute value for this variant.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
        }
    }
}

/// Visual variants for `EmptyMedia`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum EmptyMediaVariant {
    #[default]
    Default,
    Icon,
}

impl EmptyMediaVariant {
    /// Returns the lowercase variant name emitted in `data-variant`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-empty-media-default",
            Self::Icon => "cn-empty-media-icon",
        }
    }
}

/// Alignment options for `InputGroupAddon`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum InputGroupAddonAlign {
    #[default]
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

impl InputGroupAddonAlign {
    /// Returns the canonical `data-align` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
            Self::BlockStart => "block-start",
            Self::BlockEnd => "block-end",
        }
    }

    /// Returns the zero-based table index for this alignment.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::InlineStart => 0,
            Self::InlineEnd => 1,
            Self::BlockStart => 2,
            Self::BlockEnd => 3,
        }
    }

    /// Returns the alignment classes for this addon position.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::InlineStart => "cn-input-group-addon-align-inline-start order-first",
            Self::InlineEnd => "cn-input-group-addon-align-inline-end order-last",
            Self::BlockStart => {
                "cn-input-group-addon-align-block-start order-first w-full justify-start"
            }
            Self::BlockEnd => {
                "cn-input-group-addon-align-block-end order-last w-full justify-start"
            }
        }
    }
}

/// Compact size variants for `InputGroupButton`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum InputGroupButtonSize {
    #[default]
    Xs,
    Sm,
    IconXs,
    IconSm,
}

impl InputGroupButtonSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
        }
    }

    /// Returns the zero-based table index for this size.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Xs => 0,
            Self::Sm => 1,
            Self::IconXs => 2,
            Self::IconSm => 3,
        }
    }

    /// Returns the `.cn-*` size marker token for this button size.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Xs => "cn-input-group-button-size-xs",
            Self::Sm => "cn-input-group-button-size-sm",
            Self::IconXs => "cn-input-group-button-size-icon-xs",
            Self::IconSm => "cn-input-group-button-size-icon-sm",
        }
    }
}

/// Visual style variants for `Item`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}

impl ItemVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Muted => "muted",
        }
    }

    /// Returns the `.cn-*` variant marker class.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-item-variant-default",
            Self::Outline => "cn-item-variant-outline",
            Self::Muted => "cn-item-variant-muted",
        }
    }
}

/// Density size variants for `Item` and `ItemGroup`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
    Xs,
}

impl ItemSize {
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
            Self::Default => "cn-item-size-default",
            Self::Sm => "cn-item-size-sm",
            Self::Xs => "cn-item-size-xs",
        }
    }
}

/// Visual variants for `ItemMedia`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ItemMediaVariant {
    #[default]
    Default,
    Icon,
    Image,
}

impl ItemMediaVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
            Self::Image => "image",
        }
    }

    /// Returns the `.cn-*` variant marker class.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-item-media-variant-default",
            Self::Icon => "cn-item-media-variant-icon",
            Self::Image => "cn-item-media-variant-image",
        }
    }
}

/// Visual variants for `Marker`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MarkerVariant {
    #[default]
    Default,
    Separator,
    Border,
}

impl MarkerVariant {
    /// Returns the lowercase variant name emitted in `data-variant`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Separator => "separator",
            Self::Border => "border",
        }
    }

    /// Returns the `.cn-*` variant marker class for this variant.
    #[must_use]
    pub const fn variant_class(self) -> &'static str {
        match self {
            Self::Default => "cn-marker-variant-default",
            Self::Separator => "cn-marker-variant-separator",
            Self::Border => "cn-marker-variant-border",
        }
    }
}

/// Visual emphasis variants for `MenubarItem`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MenubarItemVariant {
    #[default]
    Default,
    Destructive,
}

impl MenubarItemVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
        }
    }
}

/// Horizontal alignment of a `Message` row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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

/// Size variants for `NativeSelect`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum NativeSelectSize {
    /// Standard control height (`data-size="default"`).
    #[default]
    Default,
    /// Compact control height (`data-size="sm"`).
    Sm,
}

impl NativeSelectSize {
    /// Returns the `data-size` attribute string value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Size variants for `SelectTrigger`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SelectTriggerSize {
    /// Standard trigger height (`data-size="default"`).
    #[default]
    Default,
    /// Compact trigger height (`data-size="sm"`).
    Sm,
}

impl SelectTriggerSize {
    /// Returns the `data-size` attribute value for this variant.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Viewport edge from which `SheetContent` enters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

impl SheetSide {
    /// Returns the canonical `data-side` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }
}

/// Expanded or collapsed visual state of a `Sidebar`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SidebarState {
    #[default]
    Expanded,
    Collapsed,
}

impl SidebarState {
    /// Returns the canonical `data-state` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Expanded => "expanded",
            Self::Collapsed => "collapsed",
        }
    }
}

/// Edge of the viewport to which `Sidebar` attaches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

impl SidebarSide {
    /// Returns the canonical `data-side` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// Converts this sidebar edge into the matching [`SheetSide`] for mobile drawers.
    #[must_use]
    pub const fn to_sheet_side(self) -> SheetSide {
        match self {
            Self::Left => SheetSide::Left,
            Self::Right => SheetSide::Right,
        }
    }
}

/// Visual presentation variant for `Sidebar`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    Floating,
    Inset,
}

impl SidebarVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar",
            Self::Floating => "floating",
            Self::Inset => "inset",
        }
    }
}

/// Collapse behavior for `Sidebar`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SidebarCollapsible {
    #[default]
    Offcanvas,
    Icon,
    None,
}

impl SidebarCollapsible {
    /// Returns the canonical `data-collapsible` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Offcanvas => "offcanvas",
            Self::Icon => "icon",
            Self::None => "none",
        }
    }
}

/// Visual style variants for `SidebarMenuButton`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SidebarMenuButtonVariant {
    #[default]
    Default,
    Outline,
}

impl SidebarMenuButtonVariant {
    /// Returns the canonical variant string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }

    /// Returns the `.cn-*` style marker class for this variant.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-sidebar-menu-button-variant-default",
            Self::Outline => "cn-sidebar-menu-button-variant-outline",
        }
    }
}

/// Size variants for `SidebarMenuButton`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl SidebarMenuButtonSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }

    /// Returns the `.cn-*` style marker class for this size.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-sidebar-menu-button-size-default",
            Self::Sm => "cn-sidebar-menu-button-size-sm",
            Self::Lg => "cn-sidebar-menu-button-size-lg",
        }
    }
}

/// Size variants for `SidebarMenuSubButton`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SidebarMenuSubButtonSize {
    Sm,
    #[default]
    Md,
}

impl SidebarMenuSubButtonSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
        }
    }
}

/// Color theme mode for `Toaster`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SonnerTheme {
    Light,
    Dark,
    #[default]
    System,
}

impl SonnerTheme {
    /// Returns the canonical `data-sonner-theme` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::System => "system",
        }
    }
}

/// Size variants for `Switch`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SwitchSize {
    #[default]
    Default,
    Sm,
}

impl SwitchSize {
    /// Returns the canonical `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// Visual style variants for `TabsList`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TabsListVariant {
    #[default]
    Default,
    Line,
}

impl TabsListVariant {
    /// Returns the canonical `data-variant` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Line => "line",
        }
    }

    /// Returns the `.cn-*` and variant utility tokens for this variant.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-tabs-list-variant-default bg-muted",
            Self::Line => "cn-tabs-list-variant-line gap-1 bg-transparent",
        }
    }
}

/// Visual style variants for `Toggle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

impl ToggleVariant {
    /// Returns the canonical variant name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }

    /// Returns the `.cn-*` style marker token for this variant.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-toggle-variant-default",
            Self::Outline => "cn-toggle-variant-outline",
        }
    }
}

/// Size variants for `Toggle`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ToggleSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl ToggleSize {
    /// Returns the canonical size name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }

    /// Returns the `.cn-*` style marker token for this size.
    #[must_use]
    pub const fn cn_class(self) -> &'static str {
        match self {
            Self::Default => "cn-toggle-size-default",
            Self::Sm => "cn-toggle-size-sm",
            Self::Lg => "cn-toggle-size-lg",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_45_variants_defaults_and_strings_are_non_empty() {
        let samples: [&str; 45] = [
            AlertVariant::default().as_str(),
            AlertDialogSize::default().as_str(),
            AttachmentState::default().as_str(),
            AttachmentSize::default().as_str(),
            AttachmentOrientation::default().as_str(),
            AttachmentMediaVariant::default().as_str(),
            AvatarSize::default().as_str(),
            BadgeVariant::default().as_str(),
            BubbleVariant::default().as_str(),
            BubbleAlign::default().as_str(),
            BubbleReactionsSide::default().as_str(),
            ButtonVariant::default().as_str(),
            ButtonSize::default().as_str(),
            ButtonGroupOrientation::default().as_str(),
            CalendarCaptionLayout::default().as_str(),
            CardSize::default().as_str(),
            ChartTooltipIndicator::default().as_str(),
            ChartLegendAlign::default().as_str(),
            ContextMenuItemVariant::default().as_str(),
            DataTableAlign::default().as_str(),
            DropdownMenuItemVariant::default().as_str(),
            EmptyMediaVariant::default().as_str(),
            InputGroupAddonAlign::default().as_str(),
            InputGroupButtonSize::default().as_str(),
            ItemVariant::default().as_str(),
            ItemSize::default().as_str(),
            ItemMediaVariant::default().as_str(),
            MarkerVariant::default().as_str(),
            MenubarItemVariant::default().as_str(),
            MessageAlign::default().as_str(),
            NativeSelectSize::default().as_str(),
            SelectTriggerSize::default().as_str(),
            SheetSide::default().as_str(),
            SidebarState::default().as_str(),
            SidebarSide::default().as_str(),
            SidebarVariant::default().as_str(),
            SidebarCollapsible::default().as_str(),
            SidebarMenuButtonVariant::default().as_str(),
            SidebarMenuButtonSize::default().as_str(),
            SidebarMenuSubButtonSize::default().as_str(),
            SonnerTheme::default().as_str(),
            SwitchSize::default().as_str(),
            TabsListVariant::default().as_str(),
            ToggleVariant::default().as_str(),
            ToggleSize::default().as_str(),
        ];

        assert_eq!(samples.len(), 45);
        for s in samples {
            assert!(!s.is_empty());
        }

        assert_eq!(ButtonVariant::Destructive.cn_class(), "cn-button-variant-destructive");
        assert_eq!(ButtonSize::IconLg.index(), 7);
        assert_eq!(SidebarSide::Right.to_sheet_side(), SheetSide::Right);
        assert_eq!(TabsListVariant::Line.cn_class(), "cn-tabs-list-variant-line gap-1 bg-transparent");
    }
}
