//! Calendar date selection components wrapping `monoxus::calendar`.

use dioxus::prelude::*;
use monoxus::foundation::compose::{merge_props, push_event_handler};
use monoxus::foundation::shared::Direction;

pub use monoxus::calendar::{CalendarCellSnapshot, CalendarMode, CalendarSnapshot};
pub use monoxus::foundation::date_time::{
    CalendarDate, CalendarLocale, MonthFormat, Weekday, WeekdayFormat, YearFormat,
};

use crate::icons::{ChevronLeft, ChevronRight};
use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::ui::select::{
    Select, SelectContent, SelectItem, SelectItemData, SelectTrigger, SelectTriggerSize,
    SelectValue,
};

const CALENDAR_ROOT_CLASS: &str = "cn-calendar group/calendar bg-background w-fit in-data-[slot=card-content]:bg-transparent in-data-[slot=popover-content]:bg-transparent";
const CALENDAR_HEADER_CLASS: &str =
    "relative flex h-(--cell-size) w-full items-center justify-between gap-1";
const CALENDAR_HEADING_CLASS: &str = "cn-calendar-caption text-sm font-medium select-none";
const CALENDAR_NAV_BUTTON_EXTRA_CLASS: &str =
    "size-(--cell-size) p-0 select-none aria-disabled:opacity-50";
const CALENDAR_GRID_CLASS: &str = "flex w-full border-collapse flex-col";
const CALENDAR_GRID_HEAD_CLASS: &str = "block";
const CALENDAR_GRID_BODY_CLASS: &str = "block";
const CALENDAR_GRID_ROW_CLASS: &str = "mt-2 flex w-full first:mt-0";
const CALENDAR_HEAD_CELL_CLASS: &str =
    "flex-1 rounded-(--cell-radius) text-[0.8rem] font-normal text-muted-foreground select-none";
const CALENDAR_CELL_CLASS: &str = "group/day relative aspect-square h-full w-full flex-1 rounded-(--cell-radius) p-0 text-center select-none";
const CALENDAR_DAY_CLASS: &str = "relative isolate z-10 flex aspect-square size-auto w-full min-w-(--cell-size) cursor-pointer items-center justify-center rounded-(--cell-radius) border-0 text-sm leading-none font-normal transition-colors outline-none select-none hover:bg-accent hover:text-accent-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 data-[today]:not-data-[selected]:bg-accent data-[today]:not-data-[selected]:text-accent-foreground data-[selected]:bg-primary data-[selected]:text-primary-foreground data-[selected]:hover:bg-primary data-[selected]:hover:text-primary-foreground data-[outside-month]:text-muted-foreground data-[outside-month]:opacity-50 data-[disabled]:pointer-events-none data-[disabled]:text-muted-foreground data-[disabled]:opacity-50 data-[unavailable]:text-muted-foreground data-[unavailable]:line-through";
const CALENDAR_SELECT_TRIGGER_CLASS: &str = "cn-calendar-dropdown-root cn-calendar-caption-label h-(--cell-size) gap-1 rounded-(--cell-radius) py-0 ps-2 pe-1.5 text-sm font-medium [&>svg]:size-3.5";
const CALENDAR_SELECT_CONTENT_CLASS: &str = "max-h-60 min-w-24";

pub use shadcn_core::variants::CalendarCaptionLayout;

fn calendar_root_class(class: Option<&str>) -> String {
    crate::utils::cn2(CALENDAR_ROOT_CLASS, class)
}

fn calendar_day_class(class: Option<&str>) -> String {
    crate::utils::cn2(CALENDAR_DAY_CLASS, class)
}

fn calendar_nav_button_class(variant: ButtonVariant, class: Option<&str>) -> String {
    let base = button_variants(
        variant,
        ButtonSize::Icon,
        Some(CALENDAR_NAV_BUTTON_EXTRA_CLASS),
    );
    crate::utils::cn2(&base, class)
}

fn render_default_calendar_body(
    snapshot: CalendarSnapshot,
    caption_layout: CalendarCaptionLayout,
    button_variant: ButtonVariant,
    month_format: MonthFormat,
    year_format: YearFormat,
) -> Element {
    let month_count = snapshot.months.len();
    let dropdown_month_format = if month_format == MonthFormat::Long {
        MonthFormat::Short
    } else {
        month_format
    };

    rsx! {
        div {
            class: "relative flex flex-col gap-4 md:flex-row",
            nav {
                class: "pointer-events-none absolute inset-x-0 top-0 z-10 flex h-(--cell-size) w-full items-center justify-between gap-1",
                CalendarPrevButton {
                    variant: button_variant,
                    class: "pointer-events-auto",
                }
                CalendarNextButton {
                    variant: button_variant,
                    class: "pointer-events-auto",
                }
            }
            for (month_idx, month) in snapshot.months.iter().enumerate() {
                div {
                    key: "{month.value}",
                    class: "flex w-full flex-col gap-4",
                    {
                        let month_heading = snapshot.locale.heading_label(
                            &[month.value],
                            month_format,
                            year_format,
                        );
                        let month_label =
                            snapshot.locale.month_label(month.value.month, month_format);
                        let year_label =
                            snapshot.locale.year_label(month.value.year, year_format);
                        let caption = match (caption_layout, month_idx) {
                            (CalendarCaptionLayout::Label, 0) if month_count == 1 => rsx! {
                                CalendarHeading {}
                            },
                            (CalendarCaptionLayout::Label, 0) => rsx! {
                                CalendarHeading {
                                    children: Some(rsx! { "{month_heading}" }),
                                }
                            },
                            (CalendarCaptionLayout::Dropdown, 0) => rsx! {
                                div {
                                    class: "flex h-(--cell-size) items-center justify-center gap-1.5 text-sm font-medium",
                                    CalendarMonthSelect { month_format: dropdown_month_format }
                                    CalendarYearSelect { year_format: year_format }
                                }
                            },
                            (CalendarCaptionLayout::DropdownMonths, 0) => rsx! {
                                div {
                                    class: "flex h-(--cell-size) items-center justify-center gap-1.5 text-sm font-medium",
                                    CalendarMonthSelect { month_format: dropdown_month_format }
                                    span {
                                        class: "cn-calendar-caption text-sm font-medium select-none",
                                        "{year_label}"
                                    }
                                }
                            },
                            (CalendarCaptionLayout::DropdownYears, 0) => rsx! {
                                div {
                                    class: "flex h-(--cell-size) items-center justify-center gap-1.5 text-sm font-medium",
                                    span {
                                        class: "cn-calendar-caption text-sm font-medium select-none",
                                        "{month_label}"
                                    }
                                    CalendarYearSelect { year_format: year_format }
                                }
                            },
                            (_, _) => rsx! {
                                div {
                                    class: CALENDAR_HEADING_CLASS,
                                    "data-slot": "calendar-heading",
                                    "aria-hidden": "true",
                                    "{month_heading}"
                                }
                            },
                        };

                        if month_idx == 0 {
                            rsx! {
                                CalendarHeader {
                                    class: "justify-center px-(--cell-size)",
                                    {caption}
                                }
                            }
                        } else {
                            rsx! {
                                header {
                                    "data-slot": "calendar-header",
                                    class: "relative flex h-(--cell-size) w-full items-center justify-center gap-1 px-(--cell-size)",
                                    {caption}
                                }
                            }
                        }
                    }
                    CalendarGrid {
                        month_idx: Some(month_idx),
                        CalendarGridHead {
                            CalendarGridRow {
                                for (wd_idx, weekday) in snapshot.weekdays.iter().enumerate() {
                                    CalendarHeadCell {
                                        key: "{wd_idx}",
                                        "{weekday}"
                                    }
                                }
                            }
                        }
                        CalendarGridBody {
                            for (week_idx, week) in month.weeks.iter().enumerate() {
                                CalendarGridRow {
                                    key: "{week_idx}",
                                    for date in week.iter().copied() {
                                        CalendarCell {
                                            key: "{date}",
                                            date: date,
                                            month: month.value,
                                            CalendarDay {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Properties for [`Calendar`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub mode: CalendarMode,
    #[props(default)]
    pub caption_layout: CalendarCaptionLayout,
    #[props(default = ButtonVariant::Ghost)]
    pub button_variant: ButtonVariant,
    #[props(default)]
    pub value: Option<Option<CalendarDate>>,
    #[props(default)]
    pub default_value: Option<CalendarDate>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<Option<CalendarDate>>>,
    #[props(default)]
    pub values: Option<Vec<CalendarDate>>,
    #[props(default)]
    pub default_values: Option<Vec<CalendarDate>>,
    #[props(default)]
    pub on_values_change: Option<EventHandler<Vec<CalendarDate>>>,
    #[props(default)]
    pub on_date_select: Option<EventHandler<CalendarDate>>,
    #[props(default)]
    pub max_days: Option<usize>,
    #[props(default)]
    pub placeholder: Option<CalendarDate>,
    #[props(default)]
    pub default_placeholder: Option<CalendarDate>,
    #[props(default)]
    pub today: Option<CalendarDate>,
    #[props(default)]
    pub on_placeholder_change: Option<EventHandler<CalendarDate>>,
    #[props(default)]
    pub min_value: Option<CalendarDate>,
    #[props(default)]
    pub max_value: Option<CalendarDate>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = false)]
    pub prevent_deselect: bool,
    #[props(default = false)]
    pub paged_navigation: bool,
    #[props(default = false)]
    pub fixed_weeks: bool,
    #[props(default = 1)]
    pub number_of_months: usize,
    #[props(default)]
    pub week_starts_on: Option<Weekday>,
    #[props(default = WeekdayFormat::Short)]
    pub weekday_format: WeekdayFormat,
    #[props(default)]
    pub month_format: MonthFormat,
    #[props(default)]
    pub year_format: YearFormat,
    #[props(default)]
    pub locale: Option<CalendarLocale>,
    #[props(default = String::from("Event"), into)]
    pub calendar_label: String,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default = false)]
    pub disable_days_outside_month: bool,
    #[props(default = false)]
    pub initial_focus: bool,
    #[props(default)]
    pub is_date_disabled: Option<Callback<CalendarDate, bool>>,
    #[props(default)]
    pub is_date_unavailable: Option<Callback<CalendarDate, bool>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<CalendarSnapshot, Element>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Styled calendar root wrapping `monoxus::calendar::CalendarRoot`.
///
/// Renders a complete shadcn calendar layout automatically when neither
/// `children` nor `render_children` is provided.
#[component]
pub fn Calendar(props: CalendarProps) -> Element {
    let merged_class = calendar_root_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "calendar", None, false)],
        props.attributes,
    );

    let caption_layout = props.caption_layout;
    let button_variant = props.button_variant;
    let month_format = props.month_format;
    let year_format = props.year_format;
    let has_custom_children = props.children.is_some();
    let effective_render_children = match (props.render_children, has_custom_children) {
        (Some(cb), _) => Some(cb),
        (None, true) => None,
        (None, false) => Some(Callback::new(move |snapshot: CalendarSnapshot| {
            render_default_calendar_body(
                snapshot,
                caption_layout,
                button_variant,
                month_format,
                year_format,
            )
        })),
    };

    rsx! {
        monoxus::calendar::CalendarRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            mode: props.mode,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            values: props.values,
            default_values: props.default_values,
            on_values_change: props.on_values_change,
            on_date_select: props.on_date_select,
            max_days: props.max_days,
            placeholder: props.placeholder,
            default_placeholder: props.default_placeholder,
            today: props.today,
            on_placeholder_change: props.on_placeholder_change,
            min_value: props.min_value,
            max_value: props.max_value,
            disabled: props.disabled,
            read_only: props.read_only,
            prevent_deselect: props.prevent_deselect,
            paged_navigation: props.paged_navigation,
            fixed_weeks: props.fixed_weeks,
            number_of_months: props.number_of_months,
            week_starts_on: props.week_starts_on,
            weekday_format: props.weekday_format,
            month_format: props.month_format,
            year_format: props.year_format,
            locale: props.locale,
            calendar_label: props.calendar_label,
            dir: props.dir,
            disable_days_outside_month: props.disable_days_outside_month,
            initial_focus: props.initial_focus,
            is_date_disabled: props.is_date_disabled,
            is_date_unavailable: props.is_date_unavailable,
            child: props.child,
            render_children: effective_render_children,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            }
        }
    }
}

/// Properties for [`CalendarHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarHeaderProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Header container for [`Calendar`] navigation and caption controls.
#[component]
pub fn CalendarHeader(props: CalendarHeaderProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_HEADER_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "calendar-header", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarHeader {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CalendarHeading`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarHeadingProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Visible month/year heading inside [`CalendarHeader`].
#[component]
pub fn CalendarHeading(props: CalendarHeadingProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_HEADING_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "calendar-heading", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarHeading {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`CalendarPrevButton`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarPrevButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ButtonVariant::Ghost)]
    pub variant: ButtonVariant,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Previous-month navigation button for [`Calendar`].
#[component]
pub fn CalendarPrevButton(props: CalendarPrevButtonProps) -> Element {
    let merged_class = calendar_nav_button_class(props.variant, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "calendar-prev-button",
            None,
            false,
        )],
        props.attributes,
    );
    let content = props
        .children
        .unwrap_or_else(|| rsx! { ChevronLeft { class: "cn-rtl-flip size-4" } });

    rsx! {
        monoxus::calendar::CalendarPrevButton {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_click: props.on_click,
            on_mounted: props.on_mounted,
            attributes: attributes,
            children: Some(content),
        }
    }
}

/// Properties for [`CalendarNextButton`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarNextButtonProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default = ButtonVariant::Ghost)]
    pub variant: ButtonVariant,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Next-month navigation button for [`Calendar`].
#[component]
pub fn CalendarNextButton(props: CalendarNextButtonProps) -> Element {
    let merged_class = calendar_nav_button_class(props.variant, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "calendar-next-button",
            None,
            false,
        )],
        props.attributes,
    );
    let content = props
        .children
        .unwrap_or_else(|| rsx! { ChevronRight { class: "cn-rtl-flip size-4" } });

    rsx! {
        monoxus::calendar::CalendarNextButton {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_click: props.on_click,
            on_mounted: props.on_mounted,
            attributes: attributes,
            children: Some(content),
        }
    }
}

/// Properties for [`CalendarGrid`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarGridProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default)]
    pub month_idx: Option<usize>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Month grid table wrapper for [`Calendar`].
#[component]
pub fn CalendarGrid(props: CalendarGridProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_GRID_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "calendar-grid", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarGrid {
            id: props.id,
            month_idx: props.month_idx,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CalendarGridHead`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarGridHeadProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Table header (`<thead>`) for [`CalendarGrid`].
#[component]
pub fn CalendarGridHead(props: CalendarGridHeadProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_GRID_HEAD_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "calendar-grid-head",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarGridHead {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CalendarGridBody`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarGridBodyProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Table body (`<tbody>`) for [`CalendarGrid`].
#[component]
pub fn CalendarGridBody(props: CalendarGridBodyProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_GRID_BODY_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "calendar-grid-body",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarGridBody {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CalendarGridRow`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarGridRowProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Week row (`<tr>`) for [`CalendarGridHead`] and [`CalendarGridBody`].
#[component]
pub fn CalendarGridRow(props: CalendarGridRowProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_GRID_ROW_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "calendar-grid-row",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarGridRow {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CalendarHeadCell`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarHeadCellProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Weekday column header cell (`<th>`) for [`CalendarGridHead`].
#[component]
pub fn CalendarHeadCell(props: CalendarHeadCellProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_HEAD_CELL_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "calendar-head-cell",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarHeadCell {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CalendarCell`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarCellProps {
    #[props(default, into)]
    pub id: Option<String>,
    pub date: CalendarDate,
    pub month: CalendarDate,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Day table cell (`<td>`) inside [`CalendarGridBody`].
#[component]
pub fn CalendarCell(props: CalendarCellProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_CELL_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "calendar-cell", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarCell {
            id: props.id,
            date: props.date,
            month: props.month,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`CalendarDay`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarDayProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<CalendarCellSnapshot, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Interactive day button inside [`CalendarCell`].
#[component]
pub fn CalendarDay(props: CalendarDayProps) -> Element {
    let merged_class = calendar_day_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "calendar-day", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::calendar::CalendarDay {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            render_children: props.render_children,
            on_click: props.on_click,
            on_key_down: props.on_key_down,
            on_mounted: props.on_mounted,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`CalendarMonthSelect`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarMonthSelectProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub months: Option<Vec<u8>>,
    #[props(default = MonthFormat::Short)]
    pub month_format: MonthFormat,
    #[props(default)]
    pub month_formatter: Option<Callback<u8, String>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub aria_label: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_change: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Month dropdown select for [`Calendar`] and [`crate::ui::range_calendar::RangeCalendar`].
///
/// Renders a styled [`Select`] dropdown by default (consistent and interactive on both Web
/// and Blitz Native), preserving fallback to `monoxus::calendar::CalendarMonthSelect` when
/// low-level `<select>` customization props (`child`, `children`, `on_change`) are supplied.
#[component]
pub fn CalendarMonthSelect(props: CalendarMonthSelectProps) -> Element {
    let ctx = monoxus::calendar::use_calendar_shared_context();

    if props.child.is_some() || props.children.is_some() || props.on_change.is_some() {
        let merged_class =
            crate::utils::cn2(CALENDAR_SELECT_TRIGGER_CLASS, props.class.as_deref());
        let attributes = merge_props(
            vec![Attribute::new(
                "data-slot",
                "calendar-month-select",
                None,
                false,
            )],
            props.attributes,
        );

        return rsx! {
            monoxus::calendar::CalendarMonthSelect {
                id: props.id,
                class: merged_class,
                style: props.style,
                months: props.months,
                month_format: props.month_format,
                month_formatter: props.month_formatter,
                disabled: props.disabled,
                aria_label: props.aria_label,
                child: props.child,
                on_change: props.on_change,
                on_mounted: props.on_mounted,
                attributes: attributes,
                children: props.children,
            }
        };
    }

    let attrs =
        ctx.runtime
            .month_select_attrs(props.id.clone(), props.aria_label.clone(), props.disabled);
    let current_month = ctx.runtime.current_month();
    let locale = ctx.runtime.locale();
    let dir = ctx.runtime.config.read().dir;
    let is_disabled = attrs.disabled;

    let options = if let Some(ref fmt_cb) = props.month_formatter {
        let month_numbers: Vec<u8> = props.months.clone().unwrap_or_else(|| (1..=12).collect());
        month_numbers
            .into_iter()
            .map(|month| monoxus::calendar::CalendarSelectOption {
                value: month as i32,
                label: fmt_cb.call(month),
            })
            .collect()
    } else {
        monoxus::calendar::build_calendar_month_options(
            props.months.as_deref(),
            &locale,
            props.month_format,
        )
    };

    let selected_label = monoxus::calendar::resolve_selected_calendar_option(
        &options,
        current_month as i32,
    )
    .map(|opt| opt.label)
    .unwrap_or_else(|| {
        props
            .month_formatter
            .as_ref()
            .map(|cb| cb.call(current_month))
            .unwrap_or_else(|| locale.month_label(current_month, props.month_format))
    });
    let select_items: Vec<SelectItemData> = options
        .iter()
        .map(|item| SelectItemData::new(item.value_string(), item.label.clone(), false))
        .collect();
    let current_value = current_month.to_string();
    let mut runtime = ctx.runtime.clone();

    let mut base_attrs = Vec::with_capacity(6);
    base_attrs.push(Attribute::new(
        "data-slot",
        "calendar-month-select",
        None,
        false,
    ));
    base_attrs.push(Attribute::new("aria-label", attrs.aria_label, None, false));
    if let Some(val) = attrs.data_calendar_month_select {
        base_attrs.push(Attribute::new(
            "data-calendar-month-select",
            val,
            None,
            false,
        ));
    }
    if let Some(val) = attrs.data_range_calendar_month_select {
        base_attrs.push(Attribute::new(
            "data-range-calendar-month-select",
            val,
            None,
            false,
        ));
    }
    push_event_handler(&mut base_attrs, "onmounted", props.on_mounted);
    let trigger_attrs = merge_props(base_attrs, props.attributes);
    let merged_class = crate::utils::cn2(CALENDAR_SELECT_TRIGGER_CLASS, props.class.as_deref());

    rsx! {
        Select {
            value: current_value,
            items: Some(select_items),
            disabled: is_disabled,
            dir: Some(dir),
            on_value_change: move |next: Option<String>| {
                if is_disabled {
                    return;
                }
                if let Some(raw) = next
                    && let Ok(month) = raw.trim().parse::<u8>()
                    && (1..=12).contains(&month)
                {
                    runtime.set_month(month);
                }
            },
            SelectTrigger {
                id: attrs.id,
                size: SelectTriggerSize::Sm,
                disabled: is_disabled,
                class: merged_class,
                style: props.style,
                attributes: trigger_attrs,
                SelectValue { "{selected_label}" }
            }
            SelectContent {
                class: CALENDAR_SELECT_CONTENT_CLASS,
                for item in options {
                    SelectItem {
                        key: "{item.value}",
                        value: item.value_string(),
                        text: item.label.clone(),
                        "{item.label}"
                    }
                }
            }
        }
    }
}

/// Properties for [`CalendarYearSelect`].
#[derive(Clone, PartialEq, Props)]
pub struct CalendarYearSelectProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub years: Option<Vec<i32>>,
    #[props(default)]
    pub year_format: YearFormat,
    #[props(default)]
    pub year_formatter: Option<Callback<i32, String>>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub aria_label: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_change: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Year dropdown select for [`Calendar`] and [`crate::ui::range_calendar::RangeCalendar`].
///
/// Renders a styled [`Select`] dropdown by default (consistent and interactive on both Web
/// and Blitz Native), preserving fallback to `monoxus::calendar::CalendarYearSelect` when
/// low-level `<select>` customization props (`child`, `children`, `on_change`) are supplied.
#[component]
pub fn CalendarYearSelect(props: CalendarYearSelectProps) -> Element {
    let ctx = monoxus::calendar::use_calendar_shared_context();

    if props.child.is_some() || props.children.is_some() || props.on_change.is_some() {
        let merged_class =
            crate::utils::cn2(CALENDAR_SELECT_TRIGGER_CLASS, props.class.as_deref());
        let attributes = merge_props(
            vec![Attribute::new(
                "data-slot",
                "calendar-year-select",
                None,
                false,
            )],
            props.attributes,
        );

        return rsx! {
            monoxus::calendar::CalendarYearSelect {
                id: props.id,
                class: merged_class,
                style: props.style,
                years: props.years,
                year_format: props.year_format,
                year_formatter: props.year_formatter,
                disabled: props.disabled,
                aria_label: props.aria_label,
                child: props.child,
                on_change: props.on_change,
                on_mounted: props.on_mounted,
                attributes: attributes,
                children: props.children,
            }
        };
    }

    let attrs =
        ctx.runtime
            .year_select_attrs(props.id.clone(), props.aria_label.clone(), props.disabled);
    let current_year = ctx.runtime.current_year();
    let locale = ctx.runtime.locale();
    let dir = ctx.runtime.config.read().dir;
    let is_disabled = attrs.disabled;

    let year_numbers: Vec<i32> = props
        .years
        .clone()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| ctx.runtime.default_years());
    let options = if let Some(ref fmt_cb) = props.year_formatter {
        year_numbers
            .into_iter()
            .map(|year| monoxus::calendar::CalendarSelectOption {
                value: year,
                label: fmt_cb.call(year),
            })
            .collect()
    } else {
        monoxus::calendar::build_calendar_year_options(&year_numbers, &locale, props.year_format)
    };

    let selected_label = monoxus::calendar::resolve_selected_calendar_option(&options, current_year)
        .map(|opt| opt.label)
        .unwrap_or_else(|| {
            props
                .year_formatter
                .as_ref()
                .map(|cb| cb.call(current_year))
                .unwrap_or_else(|| locale.year_label(current_year, props.year_format))
        });
    let select_items: Vec<SelectItemData> = options
        .iter()
        .map(|item| SelectItemData::new(item.value_string(), item.label.clone(), false))
        .collect();
    let current_value = current_year.to_string();
    let mut runtime = ctx.runtime.clone();

    let mut base_attrs = Vec::with_capacity(6);
    base_attrs.push(Attribute::new(
        "data-slot",
        "calendar-year-select",
        None,
        false,
    ));
    base_attrs.push(Attribute::new("aria-label", attrs.aria_label, None, false));
    if let Some(val) = attrs.data_calendar_year_select {
        base_attrs.push(Attribute::new(
            "data-calendar-year-select",
            val,
            None,
            false,
        ));
    }
    if let Some(val) = attrs.data_range_calendar_year_select {
        base_attrs.push(Attribute::new(
            "data-range-calendar-year-select",
            val,
            None,
            false,
        ));
    }
    push_event_handler(&mut base_attrs, "onmounted", props.on_mounted);
    let trigger_attrs = merge_props(base_attrs, props.attributes);
    let merged_class = crate::utils::cn2(CALENDAR_SELECT_TRIGGER_CLASS, props.class.as_deref());

    rsx! {
        Select {
            value: current_value,
            items: Some(select_items),
            disabled: is_disabled,
            dir: Some(dir),
            on_value_change: move |next: Option<String>| {
                if is_disabled {
                    return;
                }
                if let Some(raw) = next
                    && let Ok(year) = raw.trim().parse::<i32>()
                {
                    runtime.set_year(year);
                }
            },
            SelectTrigger {
                id: attrs.id,
                size: SelectTriggerSize::Sm,
                disabled: is_disabled,
                class: merged_class,
                style: props.style,
                attributes: trigger_attrs,
                SelectValue { "{selected_label}" }
            }
            SelectContent {
                class: CALENDAR_SELECT_CONTENT_CLASS,
                for item in options {
                    SelectItem {
                        key: "{item.value}",
                        value: item.value_string(),
                        text: item.label.clone(),
                        "{item.label}"
                    }
                }
            }
        }
    }
}

pub use self::{
    Calendar as Root,
    CalendarProps as RootProps,
    CalendarHeader as Header,
    CalendarHeaderProps as HeaderProps,
    CalendarHeading as Heading,
    CalendarHeadingProps as HeadingProps,
    CalendarPrevButton as PrevButton,
    CalendarPrevButtonProps as PrevButtonProps,
    CalendarNextButton as NextButton,
    CalendarNextButtonProps as NextButtonProps,
    CalendarGrid as Grid,
    CalendarGridProps as GridProps,
    CalendarGridHead as GridHead,
    CalendarGridHeadProps as GridHeadProps,
    CalendarGridBody as GridBody,
    CalendarGridBodyProps as GridBodyProps,
    CalendarGridRow as GridRow,
    CalendarGridRowProps as GridRowProps,
    CalendarHeadCell as HeadCell,
    CalendarHeadCellProps as HeadCellProps,
    CalendarCell as Cell,
    CalendarCellProps as CellProps,
    CalendarDay as Day,
    CalendarDayProps as DayProps,
    CalendarMonthSelect as MonthSelect,
    CalendarMonthSelectProps as MonthSelectProps,
    CalendarYearSelect as YearSelect,
    CalendarYearSelectProps as YearSelectProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_grid_class_uses_flex_col_table_layout() {
        let tokens: Vec<&str> = CALENDAR_GRID_CLASS.split_whitespace().collect();
        for expected in ["flex", "w-full", "border-collapse", "flex-col"] {
            assert!(
                tokens.contains(&expected),
                "missing token `{expected}` in: {CALENDAR_GRID_CLASS}"
            );
        }
    }

    #[test]
    fn calendar_day_class_includes_presence_state_selectors() {
        let merged = calendar_day_class(Some("font-semibold"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        for expected in [
            "data-[selected]:bg-primary",
            "data-[today]:not-data-[selected]:bg-accent",
            "data-[today]:not-data-[selected]:text-accent-foreground",
            "data-[outside-month]:text-muted-foreground",
            "data-[disabled]:opacity-50",
            "data-[unavailable]:text-muted-foreground",
            "data-[unavailable]:line-through",
            "focus-visible:border-ring",
            "focus-visible:ring-3",
            "focus-visible:ring-ring/50",
            "font-semibold",
        ] {
            assert!(
                tokens.contains(&expected),
                "missing token `{expected}` in: {merged}"
            );
        }
        for forbidden in [
            "data-[today]:bg-accent",
            "data-[today]:text-accent-foreground",
            "data-[unavailable]:text-destructive-foreground",
            "data-[focused]:ring-[3px]",
            "data-[focused]:border-ring",
        ] {
            assert!(
                !tokens.contains(&forbidden),
                "unexpected token `{forbidden}` in: {merged}"
            );
        }
    }

    #[test]
    fn calendar_dropdown_renders_custom_select_with_short_month_and_per_month_captions() {
        let mut dom = VirtualDom::new(|| {
            let date = CalendarDate::new(2026, 4, 15).unwrap();
            rsx! {
                Calendar {
                    default_placeholder: Some(date),
                    today: Some(date),
                    number_of_months: 2,
                    caption_layout: CalendarCaptionLayout::Dropdown,
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let texts: Vec<String> = mutations
            .edits
            .iter()
            .filter_map(|edit| match edit {
                dioxus::core::Mutation::CreateText { value }
                | dioxus::core::Mutation::SetText { value } => Some(value.clone()),
                _ => None,
            })
            .collect();
        assert!(
            texts.iter().any(|t| t == "Apr"),
            "expected dropdown month select to default to short month label `Apr`, got: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t == "2026"),
            "expected dropdown year select to render `2026`, got: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t == "May 2026"),
            "expected second month caption `May 2026` when number_of_months=2, got: {texts:?}"
        );

        let has_select_combobox = mutations.edits.iter().any(|edit| {
            matches!(
                edit,
                dioxus::core::Mutation::SetAttribute {
                    name,
                    value: dioxus::core::AttributeValue::Text(val),
                    ..
                } if name == "role" && val == "combobox"
            )
        });
        assert!(
            has_select_combobox,
            "expected Calendar dropdown to render custom Select combobox triggers"
        );
    }

    #[test]
    fn calendar_mounts_default_and_dropdown_layouts_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            let placeholder = CalendarDate::new(2026, 4, 15).unwrap();
            rsx! {
                div {
                    Calendar {
                        default_placeholder: Some(placeholder),
                        default_value: Some(placeholder),
                        today: Some(placeholder),
                    }
                    Calendar {
                        default_placeholder: Some(placeholder),
                        caption_layout: CalendarCaptionLayout::Dropdown,
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn calendar_dropdown_years_uses_resolved_snapshot_locale_and_forwards_today() {
        let expected_month = CalendarLocale::KoKr.month_label(4, MonthFormat::Long);
        assert_ne!(
            expected_month,
            CalendarLocale::EnUs.month_label(4, MonthFormat::Long),
            "test requires a locale whose month label differs from EnUs"
        );

        let mut dom = VirtualDom::new(|| {
            let date = CalendarDate::new(2026, 4, 15).unwrap();
            rsx! {
                Calendar {
                    default_placeholder: Some(date),
                    today: Some(date),
                    locale: Some(CalendarLocale::KoKr),
                    caption_layout: CalendarCaptionLayout::DropdownYears,
                }
            }
        });
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        let texts: Vec<String> = mutations
            .edits
            .iter()
            .filter_map(|edit| match edit {
                dioxus::core::Mutation::CreateText { value }
                | dioxus::core::Mutation::SetText { value } => Some(value.clone()),
                _ => None,
            })
            .collect();
        assert!(
            texts.iter().any(|t| t == &expected_month),
            "expected DropdownYears caption to render localized month `{expected_month}`, got: {texts:?}"
        );
        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::SetAttribute { name, .. } if name == "data-today"
            )),
            "expected forwarded `today` prop to mark data-today cell"
        );
    }
}
