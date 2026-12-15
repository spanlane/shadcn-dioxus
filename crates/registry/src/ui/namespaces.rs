//! Curated PascalCase compound component namespaces (`Accordion::Root`, `Dialog::Content`, ...).
//!
//! Re-exported alongside flat component exports in [`super`] so consumers can choose
//! either `use shadcn_dioxus::Accordion; Accordion::Root { ... }` or flat `Accordion { ... }`
//! without module/value collisions or `non_snake_case` warnings.

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Accordion {
    pub use crate::ui::accordion::{
        Root,
        RootProps,
        Item,
        ItemProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Alert {
    pub use crate::ui::alert::{
        Root,
        RootProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Action,
        ActionProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod AlertDialog {
    pub use crate::ui::alert_dialog::{
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Portal,
        PortalProps,
        Overlay,
        OverlayProps,
        Content,
        ContentProps,
        Header,
        HeaderProps,
        Footer,
        FooterProps,
        Media,
        MediaProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Action,
        ActionProps,
        Cancel,
        CancelProps,
    };
}

#[cfg(feature = "data")]
#[allow(non_snake_case)]
pub mod Attachment {
    pub use crate::ui::attachment::{
        Root,
        RootProps,
        Media,
        MediaProps,
        Content,
        ContentProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Actions,
        ActionsProps,
        Action,
        ActionProps,
        Trigger,
        TriggerProps,
        Group,
        GroupProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Avatar {
    pub use crate::ui::avatar::{
        Root,
        RootProps,
        Image,
        ImageProps,
        Fallback,
        FallbackProps,
        Badge,
        BadgeProps,
        Group,
        GroupProps,
        GroupCount,
        GroupCountProps,
    };
}

#[cfg(feature = "navigation")]
#[allow(non_snake_case)]
pub mod Breadcrumb {
    pub use crate::ui::breadcrumb::{
        Root,
        RootProps,
        List,
        ListProps,
        Item,
        ItemProps,
        Link,
        LinkProps,
        Page,
        PageProps,
        Separator,
        SeparatorProps,
        Ellipsis,
        EllipsisProps,
    };
}

#[cfg(feature = "data")]
#[allow(non_snake_case)]
pub mod Bubble {
    pub use crate::ui::bubble::{
        Group,
        GroupProps,
        Root,
        RootProps,
        Content,
        ContentProps,
        Reactions,
        ReactionsProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod ButtonGroup {
    pub use crate::ui::button_group::{
        Root,
        RootProps,
        Text,
        TextProps,
        Separator,
        SeparatorProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod Calendar {
    pub use crate::ui::calendar::{
        Root,
        RootProps,
        Header,
        HeaderProps,
        Heading,
        HeadingProps,
        PrevButton,
        PrevButtonProps,
        NextButton,
        NextButtonProps,
        Grid,
        GridProps,
        GridHead,
        GridHeadProps,
        GridBody,
        GridBodyProps,
        GridRow,
        GridRowProps,
        HeadCell,
        HeadCellProps,
        Cell,
        CellProps,
        Day,
        DayProps,
        MonthSelect,
        MonthSelectProps,
        YearSelect,
        YearSelectProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Card {
    pub use crate::ui::card::{
        Root,
        RootProps,
        Header,
        HeaderProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Action,
        ActionProps,
        Content,
        ContentProps,
        Footer,
        FooterProps,
    };
}

#[cfg(feature = "data")]
#[allow(non_snake_case)]
pub mod Carousel {
    pub use crate::ui::carousel::{
        Root,
        RootProps,
        Content,
        ContentProps,
        Item,
        ItemProps,
        Previous,
        PreviousProps,
        Next,
        NextProps,
    };
}

#[cfg(feature = "charts")]
#[allow(non_snake_case)]
pub mod Chart {
    pub use crate::ui::chart::{
        Container,
        ContainerProps,
        Style,
        StyleProps,
        Tooltip,
        TooltipProps,
        TooltipContent,
        TooltipContentProps,
        Legend,
        LegendProps,
        LegendContent,
        LegendContentProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Collapsible {
    pub use crate::ui::collapsible::{
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod Combobox {
    pub use crate::ui::combobox::{
        Root,
        RootProps,
        Value,
        ValueProps,
        Trigger,
        TriggerProps,
        Clear,
        ClearProps,
        Input,
        InputProps,
        Content,
        ContentProps,
        List,
        ListProps,
        Item,
        ItemProps,
        Group,
        GroupProps,
        Label,
        LabelProps,
        Collection,
        CollectionProps,
        Empty,
        EmptyProps,
        Separator,
        SeparatorProps,
        Chips,
        ChipsProps,
        Chip,
        ChipProps,
        ChipsInput,
        ChipsInputProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod Command {
    pub use crate::ui::command::{
        Root,
        RootProps,
        Dialog,
        DialogProps,
        Input,
        InputProps,
        List,
        ListProps,
        Empty,
        EmptyProps,
        Group,
        GroupProps,
        Separator,
        SeparatorProps,
        Item,
        ItemProps,
        Shortcut,
        ShortcutProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod ContextMenu {
    pub use crate::ui::context_menu::{
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Group,
        GroupProps,
        Portal,
        PortalProps,
        Sub,
        SubProps,
        RadioGroup,
        RadioGroupProps,
        Content,
        ContentProps,
        Item,
        ItemProps,
        SubTrigger,
        SubTriggerProps,
        SubContent,
        SubContentProps,
        CheckboxItem,
        CheckboxItemProps,
        RadioItem,
        RadioItemProps,
        Label,
        LabelProps,
        Separator,
        SeparatorProps,
        Shortcut,
        ShortcutProps,
    };
}

#[cfg(feature = "data")]
#[allow(non_snake_case)]
pub mod DataTable {
    pub use crate::ui::data_table::{
        ColumnHeader,
        ColumnHeaderProps,
        Toolbar,
        ToolbarProps,
        Pagination,
        PaginationProps,
        Root,
        RootProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod DateField {
    pub use crate::ui::date_field::{
        Root,
        RootProps,
        Label,
        LabelProps,
        Input,
        InputProps,
        Segment,
        SegmentProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod DatePicker {
    pub use crate::ui::date_picker::{
        Root,
        RootProps,
        Range,
        RangeProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod DateRangeField {
    pub use crate::ui::date_range_field::{
        Root,
        RootProps,
        Label,
        LabelProps,
        Input,
        InputProps,
        StartInput,
        StartInputProps,
        EndInput,
        EndInputProps,
        Segment,
        SegmentProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod Dialog {
    pub use crate::ui::dialog::{
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Portal,
        PortalProps,
        Close,
        CloseProps,
        Overlay,
        OverlayProps,
        Content,
        ContentProps,
        Header,
        HeaderProps,
        Footer,
        FooterProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod Drawer {
    pub use crate::ui::drawer::{
        Root,
        RootProps,
        NestedRoot,
        NestedRootProps,
        Outlet,
        OutletProps,
        Trigger,
        TriggerProps,
        Portal,
        PortalProps,
        Close,
        CloseProps,
        Overlay,
        OverlayProps,
        SwipeArea,
        SwipeAreaProps,
        SwipeHandle,
        SwipeHandleProps,
        Content,
        ContentProps,
        Header,
        HeaderProps,
        Footer,
        FooterProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod DropdownMenu {
    pub use crate::ui::dropdown_menu::{
        Root,
        RootProps,
        Portal,
        PortalProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
        Group,
        GroupProps,
        Item,
        ItemProps,
        CheckboxItem,
        CheckboxItemProps,
        RadioGroup,
        RadioGroupProps,
        RadioItem,
        RadioItemProps,
        Label,
        LabelProps,
        Separator,
        SeparatorProps,
        Shortcut,
        ShortcutProps,
        Sub,
        SubProps,
        SubTrigger,
        SubTriggerProps,
        SubContent,
        SubContentProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Empty {
    pub use crate::ui::empty::{
        Root,
        RootProps,
        Header,
        HeaderProps,
        Media,
        MediaProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Content,
        ContentProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod Field {
    pub use crate::ui::field::{
        Set,
        SetProps,
        Legend,
        LegendProps,
        Group,
        GroupProps,
        Root,
        RootProps,
        Content,
        ContentProps,
        Label,
        LabelProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Separator,
        SeparatorProps,
        Error,
        ErrorProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod HoverCard {
    pub use crate::ui::hover_card::{
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod InputGroup {
    pub use crate::ui::input_group::{
        Root,
        RootProps,
        Addon,
        AddonProps,
        Button,
        ButtonProps,
        Text,
        TextProps,
        Input,
        InputProps,
        Textarea,
        TextareaProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod InputOTP {
    pub use crate::ui::input_otp::{
        Root,
        RootProps,
        Group,
        GroupProps,
        Slot,
        SlotProps,
        Separator,
        SeparatorProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Item {
    pub use crate::ui::item::{
        Group,
        GroupProps,
        Separator,
        SeparatorProps,
        Root,
        RootProps,
        Media,
        MediaProps,
        Content,
        ContentProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Actions,
        ActionsProps,
        Header,
        HeaderProps,
        Footer,
        FooterProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Kbd {
    pub use crate::ui::kbd::{
        Root,
        RootProps,
        Group,
        GroupProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Marker {
    pub use crate::ui::marker::{
        Root,
        RootProps,
        Icon,
        IconProps,
        Content,
        ContentProps,
    };
}

#[cfg(feature = "navigation")]
#[allow(non_snake_case)]
pub mod Menubar {
    pub use crate::ui::menubar::{
        Root,
        RootProps,
        Menu,
        MenuProps,
        Group,
        GroupProps,
        Portal,
        PortalProps,
        RadioGroup,
        RadioGroupProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
        Item,
        ItemProps,
        CheckboxItem,
        CheckboxItemProps,
        RadioItem,
        RadioItemProps,
        Label,
        LabelProps,
        Separator,
        SeparatorProps,
        Shortcut,
        ShortcutProps,
        Sub,
        SubProps,
        SubTrigger,
        SubTriggerProps,
        SubContent,
        SubContentProps,
    };
}

#[cfg(feature = "data")]
#[allow(non_snake_case)]
pub mod Message {
    pub use crate::ui::message::{
        Group,
        GroupProps,
        Root,
        RootProps,
        Avatar,
        AvatarProps,
        Content,
        ContentProps,
        Header,
        HeaderProps,
        Footer,
        FooterProps,
    };
}

#[cfg(feature = "data")]
#[allow(non_snake_case)]
pub mod MessageScroller {
    pub use crate::ui::message_scroller::{
        Provider,
        ProviderProps,
        Root,
        RootProps,
        Viewport,
        ViewportProps,
        Content,
        ContentProps,
        Item,
        ItemProps,
        Button,
        ButtonProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Meter {
    pub use crate::ui::meter::{
        Root,
        RootProps,
        Indicator,
        IndicatorProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod NativeSelect {
    pub use crate::ui::native_select::{
        Root,
        RootProps,
        Option,
        OptionProps,
        OptGroup,
        OptGroupProps,
    };
}

#[cfg(feature = "navigation")]
#[allow(non_snake_case)]
pub mod NavigationMenu {
    pub use crate::ui::navigation_menu::{
        Root,
        RootProps,
        List,
        ListProps,
        Item,
        ItemProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
        Positioner,
        PositionerProps,
        Viewport,
        ViewportProps,
        Link,
        LinkProps,
        Indicator,
        IndicatorProps,
    };
}

#[cfg(feature = "navigation")]
#[allow(non_snake_case)]
pub mod Pagination {
    pub use crate::ui::pagination::{
        Root,
        RootProps,
        Content,
        ContentProps,
        Item,
        ItemProps,
        Link,
        LinkProps,
        Previous,
        PreviousProps,
        Next,
        NextProps,
        Ellipsis,
        EllipsisProps,
        StatefulRoot,
        StatefulRootProps,
        Page,
        PageProps,
        PrevButton,
        PrevButtonProps,
        NextButton,
        NextButtonProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod Popover {
    pub use crate::ui::popover::{
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
        Anchor,
        AnchorProps,
        Header,
        HeaderProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod Questionnaire {
    pub use crate::ui::questionnaire::{
        Root,
        RootProps,
        Progress,
        ProgressProps,
        Item,
        ItemProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Choices,
        ChoicesProps,
        Choice,
        ChoiceProps,
        ChoiceDescription,
        ChoiceDescriptionProps,
        Input,
        InputProps,
        Error,
        ErrorProps,
        Actions,
        ActionsProps,
        Previous,
        PreviousProps,
        Skip,
        SkipProps,
        Next,
        NextProps,
        Submit,
        SubmitProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod RadioGroup {
    pub use crate::ui::radio_group::{
        Root,
        RootProps,
        Item,
        ItemProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod RangeCalendar {
    pub use crate::ui::range_calendar::{
        Root,
        RootProps,
        Header,
        HeaderProps,
        Heading,
        HeadingProps,
        PrevButton,
        PrevButtonProps,
        NextButton,
        NextButtonProps,
        Grid,
        GridProps,
        GridHead,
        GridHeadProps,
        GridBody,
        GridBodyProps,
        GridRow,
        GridRowProps,
        HeadCell,
        HeadCellProps,
        Cell,
        CellProps,
        Day,
        DayProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod RatingGroup {
    pub use crate::ui::rating_group::{
        Root,
        RootProps,
        Item,
        ItemProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Resizable {
    pub use crate::ui::resizable::{
        PanelGroup,
        PanelGroupProps,
        Panel,
        PanelProps,
        Handle,
        HandleProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod ScrollArea {
    pub use crate::ui::scroll_area::{
        Root,
        RootProps,
        ScrollBar,
        ScrollBarProps,
        Scrollbar,
        ScrollbarProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod Select {
    pub use crate::ui::select::{
        Root,
        RootProps,
        Group,
        GroupProps,
        Value,
        ValueProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
        Label,
        LabelProps,
        Item,
        ItemProps,
        Separator,
        SeparatorProps,
        ScrollUpButton,
        ScrollUpButtonProps,
        ScrollDownButton,
        ScrollDownButtonProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod Sheet {
    pub use crate::ui::sheet::{
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Close,
        CloseProps,
        Portal,
        PortalProps,
        Overlay,
        OverlayProps,
        Content,
        ContentProps,
        Header,
        HeaderProps,
        Footer,
        FooterProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
    };
}

#[cfg(feature = "navigation")]
#[allow(non_snake_case)]
pub mod Sidebar {
    pub use crate::ui::sidebar::{
        Provider,
        ProviderProps,
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Rail,
        RailProps,
        Inset,
        InsetProps,
        Input,
        InputProps,
        Header,
        HeaderProps,
        Footer,
        FooterProps,
        Separator,
        SeparatorProps,
        Content,
        ContentProps,
        Group,
        GroupProps,
        GroupLabel,
        GroupLabelProps,
        GroupAction,
        GroupActionProps,
        GroupContent,
        GroupContentProps,
        Menu,
        MenuProps,
        MenuItem,
        MenuItemProps,
        MenuButton,
        MenuButtonProps,
        MenuAction,
        MenuActionProps,
        MenuBadge,
        MenuBadgeProps,
        MenuSkeleton,
        MenuSkeletonProps,
        MenuSub,
        MenuSubProps,
        MenuSubItem,
        MenuSubItemProps,
        MenuSubButton,
        MenuSubButtonProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod Table {
    pub use crate::ui::table::{
        Root,
        RootProps,
        Header,
        HeaderProps,
        Body,
        BodyProps,
        Footer,
        FooterProps,
        Row,
        RowProps,
        Head,
        HeadProps,
        Cell,
        CellProps,
        Caption,
        CaptionProps,
    };
}

#[cfg(feature = "navigation")]
#[allow(non_snake_case)]
pub mod Tabs {
    pub use crate::ui::tabs::{
        Root,
        RootProps,
        List,
        ListProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod TimeField {
    pub use crate::ui::time_field::{
        Root,
        RootProps,
        Label,
        LabelProps,
        Input,
        InputProps,
        Segment,
        SegmentProps,
    };
}

#[cfg(feature = "forms")]
#[allow(non_snake_case)]
pub mod TimeRangeField {
    pub use crate::ui::time_range_field::{
        Root,
        RootProps,
        Label,
        LabelProps,
        Input,
        InputProps,
        StartInput,
        StartInputProps,
        EndInput,
        EndInputProps,
        Segment,
        SegmentProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod Toast {
    pub use crate::ui::toast::{
        Provider,
        ProviderProps,
        Portal,
        PortalProps,
        Viewport,
        ViewportProps,
        Positioner,
        PositionerProps,
        Arrow,
        ArrowProps,
        Root,
        RootProps,
        Content,
        ContentProps,
        Title,
        TitleProps,
        Description,
        DescriptionProps,
        Action,
        ActionProps,
        Close,
        CloseProps,
        Toaster,
        ToasterProps,
    };
}

#[cfg(feature = "core")]
#[allow(non_snake_case)]
pub mod ToggleGroup {
    pub use crate::ui::toggle_group::{
        Root,
        RootProps,
        Item,
        ItemProps,
    };
}

#[cfg(feature = "navigation")]
#[allow(non_snake_case)]
pub mod Toolbar {
    pub use crate::ui::toolbar::{
        Root,
        RootProps,
        Button,
        ButtonProps,
        Link,
        LinkProps,
        Separator,
        SeparatorProps,
        ToggleGroup,
        ToggleGroupProps,
        ToggleItem,
        ToggleItemProps,
    };
}

#[cfg(feature = "overlays")]
#[allow(non_snake_case)]
pub mod Tooltip {
    pub use crate::ui::tooltip::{
        Provider,
        ProviderProps,
        Root,
        RootProps,
        Trigger,
        TriggerProps,
        Content,
        ContentProps,
    };
}
