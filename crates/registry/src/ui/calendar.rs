//! Calendar date selection components wrapping `monoxus::calendar`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::shared::Direction;

pub use monoxus::calendar::{CalendarCellSnapshot, CalendarMode, CalendarSnapshot};
pub use monoxus::foundation::date_time::{
    CalendarDate, CalendarLocale, MonthFormat, Weekday, WeekdayFormat, YearFormat,
};

use crate::icons::{ChevronLeft, ChevronRight};
use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};

const CALENDAR_ROOT_CLASS: &str = "cn-calendar group/calendar bg-background w-fit in-data-[slot=card-content]:bg-transparent in-data-[slot=popover-content]:bg-transparent";
const CALENDAR_HEADER_CLASS: &str =
    "relative flex h-(--cell-size) w-full items-center justify-between gap-1";
const CALENDAR_HEADING_CLASS: &str = "cn-calendar-caption text-sm font-medium select-none";
const CALENDAR_NAV_BUTTON_EXTRA_CLASS: &str =
    "size-(--cell-size) p-0 select-none aria-disabled:opacity-50";
const CALENDAR_GRID_CLASS: &str = "w-full border-collapse";
const CALENDAR_GRID_HEAD_CLASS: &str = "block";
const CALENDAR_GRID_BODY_CLASS: &str = "block";
const CALENDAR_GRID_ROW_CLASS: &str = "mt-2 flex w-full first:mt-0";
const CALENDAR_HEAD_CELL_CLASS: &str =
    "flex-1 rounded-(--cell-radius) text-[0.8rem] font-normal text-muted-foreground select-none";
const CALENDAR_CELL_CLASS: &str =
    "group/day relative aspect-square h-full w-full flex-1 rounded-(--cell-radius) p-0 text-center select-none";
const CALENDAR_DAY_CLASS: &str = "relative isolate z-10 flex aspect-square size-auto w-full min-w-(--cell-size) cursor-pointer items-center justify-center rounded-(--cell-radius) border-0 text-sm leading-none font-normal transition-colors outline-none select-none hover:bg-accent hover:text-accent-foreground focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] data-[focused]:relative data-[focused]:z-10 data-[focused]:border-ring data-[focused]:ring-ring/50 data-[focused]:ring-[3px] data-[today]:bg-accent data-[today]:text-accent-foreground data-[selected]:bg-primary data-[selected]:text-primary-foreground data-[selected]:hover:bg-primary data-[selected]:hover:text-primary-foreground data-[outside-month]:text-muted-foreground data-[outside-month]:opacity-50 data-[disabled]:pointer-events-none data-[disabled]:text-muted-foreground data-[disabled]:opacity-50 data-[unavailable]:text-destructive-foreground data-[unavailable]:line-through";
const CALENDAR_SELECT_CLASS: &str = "cn-calendar-dropdown-root cn-calendar-caption-label relative inline-flex items-center rounded-(--cell-radius) bg-background text-sm font-medium outline-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-3 disabled:pointer-events-none disabled:opacity-50";

/// Caption layout mode for [`Calendar`] and [`crate::ui::range_calendar::RangeCalendar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarCaptionLayout {
    #[default]
    Label,
    Dropdown,
    DropdownMonths,
    DropdownYears,
}

fn calendar_root_class(class: Option<&str>) -> String {
    crate::utils::cn2(CALENDAR_ROOT_CLASS, class)
}

fn calendar_day_class(class: Option<&str>) -> String {
    crate::utils::cn2(CALENDAR_DAY_CLASS, class)
}

fn calendar_nav_button_class(variant: ButtonVariant, class: Option<&str>) -> String {
    let base = button_variants(variant, ButtonSize::Icon, Some(CALENDAR_NAV_BUTTON_EXTRA_CLASS));
    crate::utils::cn2(&base, class)
}

fn render_default_calendar_body(
    snapshot: CalendarSnapshot,
    caption_layout: CalendarCaptionLayout,
    button_variant: ButtonVariant,
) -> Element {
    let placeholder_year = snapshot.placeholder.year;
    let placeholder_month = snapshot.placeholder.month;

    rsx! {
        div {
            class: "flex flex-col gap-4",
            CalendarHeader {
                CalendarPrevButton { variant: button_variant }
                match caption_layout {
                    CalendarCaptionLayout::Label => rsx! {
                        CalendarHeading {}
                    },
                    CalendarCaptionLayout::Dropdown => rsx! {
                        div {
                            class: "flex h-(--cell-size) items-center justify-center gap-1.5 text-sm font-medium",
                            CalendarMonthSelect {}
                            CalendarYearSelect {}
                        }
                    },
                    CalendarCaptionLayout::DropdownMonths => rsx! {
                        div {
                            class: "flex h-(--cell-size) items-center justify-center gap-1.5 text-sm font-medium",
                            CalendarMonthSelect {}
                            span {
                                class: "cn-calendar-caption text-sm font-medium select-none",
                                "{placeholder_year}"
                            }
                        }
                    },
                    CalendarCaptionLayout::DropdownYears => rsx! {
                        div {
                            class: "flex h-(--cell-size) items-center justify-center gap-1.5 text-sm font-medium",
                            span {
                                class: "cn-calendar-caption text-sm font-medium select-none",
                                "{CalendarLocale::EnUs.month_label(placeholder_month, MonthFormat::Long)}"
                            }
                            CalendarYearSelect {}
                        }
                    },
                }
                CalendarNextButton { variant: button_variant }
            }
            div {
                class: "flex flex-col gap-4 md:flex-row",
                for (month_idx, month) in snapshot.months.iter().enumerate() {
                    div {
                        key: "{month.value}",
                        class: "flex w-full flex-col gap-4",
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
    let has_custom_children = props.children.is_some();
    let effective_render_children = match (props.render_children, has_custom_children) {
        (Some(cb), _) => Some(cb),
        (None, true) => None,
        (None, false) => Some(Callback::new(move |snapshot: CalendarSnapshot| {
            render_default_calendar_body(snapshot, caption_layout, button_variant)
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
    #[props(default)]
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

/// Native month dropdown select for [`Calendar`] and [`crate::ui::range_calendar::RangeCalendar`].
#[component]
pub fn CalendarMonthSelect(props: CalendarMonthSelectProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_SELECT_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "calendar-month-select",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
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

/// Native year dropdown select for [`Calendar`] and [`crate::ui::range_calendar::RangeCalendar`].
#[component]
pub fn CalendarYearSelect(props: CalendarYearSelectProps) -> Element {
    let merged_class = crate::utils::cn2(CALENDAR_SELECT_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "calendar-year-select",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_day_class_includes_presence_state_selectors() {
        let merged = calendar_day_class(Some("font-semibold"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        for expected in [
            "data-[selected]:bg-primary",
            "data-[today]:bg-accent",
            "data-[outside-month]:text-muted-foreground",
            "data-[disabled]:opacity-50",
            "data-[unavailable]:line-through",
            "font-semibold",
        ] {
            assert!(
                tokens.contains(&expected),
                "missing token `{expected}` in: {merged}"
            );
        }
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
}
