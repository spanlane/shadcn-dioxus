//! Range calendar components wrapping `monoxus::range_calendar`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;
use monoxus::foundation::date_time::{
    CalendarDate, CalendarLocale, MonthFormat, Weekday, WeekdayFormat, YearFormat,
};
use monoxus::foundation::shared::Direction;

pub use monoxus::foundation::date_time::DateRange;
pub use monoxus::range_calendar::{RangeCalendarCellSnapshot, RangeCalendarSnapshot};

use crate::icons::{ChevronLeft, ChevronRight};
use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::ui::calendar::{CalendarCaptionLayout, CalendarMonthSelect, CalendarYearSelect};

const RANGE_CALENDAR_ROOT_CLASS: &str = "cn-calendar group/calendar bg-background w-fit in-data-[slot=card-content]:bg-transparent in-data-[slot=popover-content]:bg-transparent";
const RANGE_CALENDAR_HEADER_CLASS: &str =
    "relative flex h-(--cell-size) w-full items-center justify-between gap-1";
const RANGE_CALENDAR_HEADING_CLASS: &str = "cn-calendar-caption text-sm font-medium select-none";
const RANGE_CALENDAR_NAV_BUTTON_EXTRA_CLASS: &str =
    "size-(--cell-size) p-0 select-none aria-disabled:opacity-50";
const RANGE_CALENDAR_GRID_CLASS: &str = "flex w-full border-collapse flex-col";
const RANGE_CALENDAR_GRID_HEAD_CLASS: &str = "block";
const RANGE_CALENDAR_GRID_BODY_CLASS: &str = "block";
const RANGE_CALENDAR_GRID_ROW_CLASS: &str = "mt-2 flex w-full first:mt-0";
const RANGE_CALENDAR_HEAD_CELL_CLASS: &str =
    "flex-1 rounded-(--cell-radius) text-[0.8rem] font-normal text-muted-foreground select-none";
const RANGE_CALENDAR_CELL_CLASS: &str = "group/day relative aspect-square h-full w-full flex-1 rounded-(--cell-radius) p-0 text-center select-none data-[range-start]:rounded-s-(--cell-radius) data-[range-start]:bg-muted data-[range-middle]:rounded-none data-[range-middle]:bg-muted data-[range-end]:rounded-e-(--cell-radius) data-[range-end]:bg-muted";
const RANGE_CALENDAR_DAY_CLASS: &str = "relative isolate z-10 flex aspect-square size-auto w-full min-w-(--cell-size) cursor-pointer items-center justify-center rounded-(--cell-radius) border-0 text-sm leading-none font-normal transition-colors outline-none select-none hover:bg-accent hover:text-accent-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 data-[today]:not-data-[selected]:bg-accent data-[today]:not-data-[selected]:text-accent-foreground data-[highlighted]:bg-accent data-[highlighted]:text-accent-foreground data-[range-middle]:rounded-none data-[range-middle]:bg-muted data-[range-middle]:text-foreground data-[selected]:not-data-[range-middle]:bg-primary data-[selected]:not-data-[range-middle]:text-primary-foreground data-[selected]:not-data-[range-middle]:hover:bg-primary data-[selected]:not-data-[range-middle]:hover:text-primary-foreground data-[selection-start]:rounded-s-(--cell-radius) data-[selection-start]:bg-primary data-[selection-start]:text-primary-foreground data-[selection-end]:rounded-e-(--cell-radius) data-[selection-end]:bg-primary data-[selection-end]:text-primary-foreground data-[range-start]:rounded-s-(--cell-radius) data-[range-start]:bg-primary data-[range-start]:text-primary-foreground data-[range-end]:rounded-e-(--cell-radius) data-[range-end]:bg-primary data-[range-end]:text-primary-foreground data-[outside-month]:text-muted-foreground data-[outside-month]:opacity-50 data-[disabled]:pointer-events-none data-[disabled]:text-muted-foreground data-[disabled]:opacity-50 data-[unavailable]:text-muted-foreground data-[unavailable]:line-through";

fn range_calendar_root_class(class: Option<&str>) -> String {
    crate::utils::cn2(RANGE_CALENDAR_ROOT_CLASS, class)
}

fn range_calendar_day_class(class: Option<&str>) -> String {
    crate::utils::cn2(RANGE_CALENDAR_DAY_CLASS, class)
}

fn range_calendar_nav_button_class(variant: ButtonVariant, class: Option<&str>) -> String {
    let base = button_variants(
        variant,
        ButtonSize::Icon,
        Some(RANGE_CALENDAR_NAV_BUTTON_EXTRA_CLASS),
    );
    crate::utils::cn2(&base, class)
}

fn render_default_range_calendar_body(
    snapshot: RangeCalendarSnapshot,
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
                RangeCalendarPrevButton {
                    variant: button_variant,
                    class: "pointer-events-auto",
                }
                RangeCalendarNextButton {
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
                                RangeCalendarHeading {}
                            },
                            (CalendarCaptionLayout::Label, 0) => rsx! {
                                RangeCalendarHeading {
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
                                    class: RANGE_CALENDAR_HEADING_CLASS,
                                    "data-slot": "range-calendar-heading",
                                    "aria-hidden": "true",
                                    "{month_heading}"
                                }
                            },
                        };

                        if month_idx == 0 {
                            rsx! {
                                RangeCalendarHeader {
                                    class: "justify-center px-(--cell-size)",
                                    {caption}
                                }
                            }
                        } else {
                            rsx! {
                                header {
                                    "data-slot": "range-calendar-header",
                                    class: "relative flex h-(--cell-size) w-full items-center justify-center gap-1 px-(--cell-size)",
                                    {caption}
                                }
                            }
                        }
                    }
                    RangeCalendarGrid {
                        month_idx: Some(month_idx),
                        RangeCalendarGridHead {
                            RangeCalendarGridRow {
                                for (wd_idx, weekday) in snapshot.weekdays.iter().enumerate() {
                                    RangeCalendarHeadCell {
                                        key: "{wd_idx}",
                                        "{weekday}"
                                    }
                                }
                            }
                        }
                        RangeCalendarGridBody {
                            for (week_idx, week) in month.weeks.iter().enumerate() {
                                RangeCalendarGridRow {
                                    key: "{week_idx}",
                                    for date in week.iter().copied() {
                                        RangeCalendarCell {
                                            key: "{date}",
                                            date: date,
                                            month: month.value,
                                            RangeCalendarDay {}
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

/// Properties for [`RangeCalendar`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub caption_layout: CalendarCaptionLayout,
    #[props(default = ButtonVariant::Ghost)]
    pub button_variant: ButtonVariant,
    #[props(default)]
    pub value: Option<DateRange>,
    #[props(default)]
    pub default_value: Option<DateRange>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<DateRange>>,
    #[props(default)]
    pub start_value: Option<Option<CalendarDate>>,
    #[props(default)]
    pub on_start_value_change: Option<EventHandler<Option<CalendarDate>>>,
    #[props(default)]
    pub end_value: Option<Option<CalendarDate>>,
    #[props(default)]
    pub on_end_value_change: Option<EventHandler<Option<CalendarDate>>>,
    #[props(default)]
    pub on_range_select: Option<EventHandler<DateRange>>,
    #[props(default)]
    pub min_days: Option<usize>,
    #[props(default)]
    pub max_days: Option<usize>,
    #[props(default = false)]
    pub exclude_disabled: bool,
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
    pub render_children: Option<Callback<RangeCalendarSnapshot, Element>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Styled range calendar root wrapping `monoxus::range_calendar::RangeCalendarRoot`.
///
/// Renders a complete shadcn range calendar layout automatically when neither
/// `children` nor `render_children` is provided.
#[component]
pub fn RangeCalendar(props: RangeCalendarProps) -> Element {
    let merged_class = range_calendar_root_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "range-calendar", None, false)],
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
        (None, false) => Some(Callback::new(move |snapshot: RangeCalendarSnapshot| {
            render_default_range_calendar_body(
                snapshot,
                caption_layout,
                button_variant,
                month_format,
                year_format,
            )
        })),
    };

    rsx! {
        monoxus::range_calendar::RangeCalendarRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            start_value: props.start_value,
            on_start_value_change: props.on_start_value_change,
            end_value: props.end_value,
            on_end_value_change: props.on_end_value_change,
            on_range_select: props.on_range_select,
            min_days: props.min_days,
            max_days: props.max_days,
            exclude_disabled: props.exclude_disabled,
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

/// Properties for [`RangeCalendarHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarHeaderProps {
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

/// Header container for [`RangeCalendar`].
#[component]
pub fn RangeCalendarHeader(props: RangeCalendarHeaderProps) -> Element {
    let merged_class = crate::utils::cn2(RANGE_CALENDAR_HEADER_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-header",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarHeader {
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

/// Properties for [`RangeCalendarHeading`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarHeadingProps {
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

/// Visible month/year heading inside [`RangeCalendarHeader`].
#[component]
pub fn RangeCalendarHeading(props: RangeCalendarHeadingProps) -> Element {
    let merged_class = crate::utils::cn2(RANGE_CALENDAR_HEADING_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-heading",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarHeading {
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

/// Properties for [`RangeCalendarPrevButton`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarPrevButtonProps {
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

/// Previous-month navigation button for [`RangeCalendar`].
#[component]
pub fn RangeCalendarPrevButton(props: RangeCalendarPrevButtonProps) -> Element {
    let merged_class = range_calendar_nav_button_class(props.variant, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-prev-button",
            None,
            false,
        )],
        props.attributes,
    );
    let content = props
        .children
        .unwrap_or_else(|| rsx! { ChevronLeft { class: "cn-rtl-flip size-4" } });

    rsx! {
        monoxus::range_calendar::RangeCalendarPrevButton {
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

/// Properties for [`RangeCalendarNextButton`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarNextButtonProps {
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

/// Next-month navigation button for [`RangeCalendar`].
#[component]
pub fn RangeCalendarNextButton(props: RangeCalendarNextButtonProps) -> Element {
    let merged_class = range_calendar_nav_button_class(props.variant, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-next-button",
            None,
            false,
        )],
        props.attributes,
    );
    let content = props
        .children
        .unwrap_or_else(|| rsx! { ChevronRight { class: "cn-rtl-flip size-4" } });

    rsx! {
        monoxus::range_calendar::RangeCalendarNextButton {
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

/// Properties for [`RangeCalendarGrid`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarGridProps {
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

/// Month grid table wrapper for [`RangeCalendar`].
#[component]
pub fn RangeCalendarGrid(props: RangeCalendarGridProps) -> Element {
    let merged_class = crate::utils::cn2(RANGE_CALENDAR_GRID_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-grid",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarGrid {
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

/// Properties for [`RangeCalendarGridHead`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarGridHeadProps {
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

/// Table header (`<thead>`) for [`RangeCalendarGrid`].
#[component]
pub fn RangeCalendarGridHead(props: RangeCalendarGridHeadProps) -> Element {
    let merged_class = crate::utils::cn2(RANGE_CALENDAR_GRID_HEAD_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-grid-head",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarGridHead {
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

/// Properties for [`RangeCalendarGridBody`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarGridBodyProps {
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

/// Table body (`<tbody>`) for [`RangeCalendarGrid`].
#[component]
pub fn RangeCalendarGridBody(props: RangeCalendarGridBodyProps) -> Element {
    let merged_class = crate::utils::cn2(RANGE_CALENDAR_GRID_BODY_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-grid-body",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarGridBody {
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

/// Properties for [`RangeCalendarGridRow`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarGridRowProps {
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

/// Week row (`<tr>`) for [`RangeCalendarGridHead`] and [`RangeCalendarGridBody`].
#[component]
pub fn RangeCalendarGridRow(props: RangeCalendarGridRowProps) -> Element {
    let merged_class = crate::utils::cn2(RANGE_CALENDAR_GRID_ROW_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-grid-row",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarGridRow {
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

/// Properties for [`RangeCalendarHeadCell`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarHeadCellProps {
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

/// Weekday column header cell (`<th>`) for [`RangeCalendarGridHead`].
#[component]
pub fn RangeCalendarHeadCell(props: RangeCalendarHeadCellProps) -> Element {
    let merged_class = crate::utils::cn2(RANGE_CALENDAR_HEAD_CELL_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-head-cell",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarHeadCell {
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

/// Properties for [`RangeCalendarCell`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarCellProps {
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

/// Day table cell (`<td>`) inside [`RangeCalendarGridBody`].
#[component]
pub fn RangeCalendarCell(props: RangeCalendarCellProps) -> Element {
    let merged_class = crate::utils::cn2(RANGE_CALENDAR_CELL_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-cell",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarCell {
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

/// Properties for [`RangeCalendarDay`].
#[derive(Clone, PartialEq, Props)]
pub struct RangeCalendarDayProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<RangeCalendarCellSnapshot, Element>>,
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

/// Interactive day button inside [`RangeCalendarCell`].
#[component]
pub fn RangeCalendarDay(props: RangeCalendarDayProps) -> Element {
    let merged_class = range_calendar_day_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "range-calendar-day",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::range_calendar::RangeCalendarDay {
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

pub use self::{
    RangeCalendar as Root,
    RangeCalendarProps as RootProps,
    RangeCalendarHeader as Header,
    RangeCalendarHeaderProps as HeaderProps,
    RangeCalendarHeading as Heading,
    RangeCalendarHeadingProps as HeadingProps,
    RangeCalendarPrevButton as PrevButton,
    RangeCalendarPrevButtonProps as PrevButtonProps,
    RangeCalendarNextButton as NextButton,
    RangeCalendarNextButtonProps as NextButtonProps,
    RangeCalendarGrid as Grid,
    RangeCalendarGridProps as GridProps,
    RangeCalendarGridHead as GridHead,
    RangeCalendarGridHeadProps as GridHeadProps,
    RangeCalendarGridBody as GridBody,
    RangeCalendarGridBodyProps as GridBodyProps,
    RangeCalendarGridRow as GridRow,
    RangeCalendarGridRowProps as GridRowProps,
    RangeCalendarHeadCell as HeadCell,
    RangeCalendarHeadCellProps as HeadCellProps,
    RangeCalendarCell as Cell,
    RangeCalendarCellProps as CellProps,
    RangeCalendarDay as Day,
    RangeCalendarDayProps as DayProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_calendar_grid_class_uses_flex_col_table_layout() {
        let tokens: Vec<&str> = RANGE_CALENDAR_GRID_CLASS.split_whitespace().collect();
        for expected in ["flex", "w-full", "border-collapse", "flex-col"] {
            assert!(
                tokens.contains(&expected),
                "missing token `{expected}` in: {RANGE_CALENDAR_GRID_CLASS}"
            );
        }
    }

    #[test]
    fn range_calendar_day_class_includes_range_presence_selectors() {
        let merged = range_calendar_day_class(Some("font-medium"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        for expected in [
            "data-[range-start]:bg-primary",
            "data-[range-end]:bg-primary",
            "data-[range-middle]:bg-muted",
            "data-[selected]:not-data-[range-middle]:bg-primary",
            "data-[selected]:not-data-[range-middle]:text-primary-foreground",
            "data-[today]:not-data-[selected]:bg-accent",
            "data-[today]:not-data-[selected]:text-accent-foreground",
            "data-[selection-start]:bg-primary",
            "data-[selection-end]:bg-primary",
            "data-[highlighted]:bg-accent",
            "data-[unavailable]:text-muted-foreground",
            "data-[unavailable]:line-through",
            "focus-visible:border-ring",
            "focus-visible:ring-3",
            "focus-visible:ring-ring/50",
            "font-medium",
        ] {
            assert!(
                tokens.contains(&expected),
                "missing token `{expected}` in: {merged}"
            );
        }
        for forbidden in [
            "data-[selected]:bg-primary",
            "data-[selected]:text-primary-foreground",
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
    fn range_calendar_multi_month_dropdown_labels_every_month() {
        let mut dom = VirtualDom::new(|| {
            let start = CalendarDate::new(2026, 4, 24).unwrap();
            let end = CalendarDate::new(2026, 5, 6).unwrap();
            rsx! {
                RangeCalendar {
                    default_placeholder: Some(start),
                    default_value: Some(DateRange::new(Some(start), Some(end))),
                    today: Some(start),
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
            "expected first month dropdown to render short month `Apr`, got: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t == "May 2026"),
            "expected second month heading `May 2026`, got: {texts:?}"
        );
    }

    #[test]
    fn range_calendar_mounts_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            let start = CalendarDate::new(2026, 4, 10).unwrap();
            let end = CalendarDate::new(2026, 4, 18).unwrap();
            rsx! {
                RangeCalendar {
                    default_placeholder: Some(start),
                    default_value: Some(DateRange::new(Some(start), Some(end))),
                    today: Some(start),
                    number_of_months: 2,
                }
            }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn range_calendar_dropdown_years_uses_resolved_snapshot_locale_and_forwards_today() {
        let expected_month = CalendarLocale::KoKr.month_label(4, MonthFormat::Long);
        let mut dom = VirtualDom::new(|| {
            let date = CalendarDate::new(2026, 4, 15).unwrap();
            rsx! {
                RangeCalendar {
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
            "expected RangeCalendar DropdownYears caption to render localized month `{expected_month}`, got: {texts:?}"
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
