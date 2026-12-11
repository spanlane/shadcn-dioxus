use dioxus::prelude::*;
use shadcn_dioxus::{
    CalendarCaptionLayout, CalendarDate, CalendarMonthSelect, CalendarYearSelect, Card,
    CardContent, DateRange, RangeCalendar, RangeCalendarCell, RangeCalendarCellSnapshot,
    RangeCalendarDay, RangeCalendarGrid, RangeCalendarGridBody, RangeCalendarGridHead,
    RangeCalendarGridRow, RangeCalendarHeadCell, RangeCalendarHeader, RangeCalendarNextButton,
    RangeCalendarPrevButton, RangeCalendarSnapshot, Weekday,
};

#[component]
pub fn CalendarCustomCellSize() -> Element {
    let start = CalendarDate::from_ymd_clamped(2026, 12, 8);
    let end = start.add_days(10);
    let mut range = use_signal(|| DateRange::new(Some(start), Some(end)));

    rsx! {
        Card { class: "mx-auto w-fit p-0",
            CardContent { class: "p-0",
                RangeCalendar {
                    default_placeholder: Some(start),
                    today: Some(CalendarDate::from_ymd_clamped(2026, 12, 5)),
                    value: Some(range()),
                    on_value_change: move |next: DateRange| range.set(next),
                    number_of_months: 1,
                    caption_layout: CalendarCaptionLayout::Dropdown,
                    class: "[--cell-size:--spacing(10)] md:[--cell-size:--spacing(12)]",
                    render_children: Some(Callback::new(|snapshot: RangeCalendarSnapshot| {
                        rsx! {
                            div { class: "flex flex-col gap-4",
                                RangeCalendarHeader {
                                    RangeCalendarPrevButton {}
                                    div { class: "flex h-(--cell-size) items-center justify-center gap-1.5 text-sm font-medium",
                                        CalendarMonthSelect {}
                                        CalendarYearSelect {}
                                    }
                                    RangeCalendarNextButton {}
                                }
                                for (month_idx, month) in snapshot.months.iter().enumerate() {
                                    RangeCalendarGrid {
                                        key: "{month.value}",
                                        month_idx: Some(month_idx),
                                        RangeCalendarGridHead {
                                            RangeCalendarGridRow {
                                                for (wd_idx, weekday) in snapshot.weekdays.iter().enumerate() {
                                                    RangeCalendarHeadCell { key: "{wd_idx}", "{weekday}" }
                                                }
                                            }
                                        }
                                        RangeCalendarGridBody {
                                            for (week_idx, week) in month.weeks.iter().enumerate() {
                                                RangeCalendarGridRow { key: "{week_idx}",
                                                    for date in week.iter().copied() {
                                                        RangeCalendarCell {
                                                            key: "{date}",
                                                            date: date,
                                                            month: month.value,
                                                            RangeCalendarDay {
                                                                class: "flex-col gap-0.5 py-1",
                                                                render_children: Some(Callback::new(|cell: RangeCalendarCellSnapshot| {
                                                                    let is_weekend = matches!(
                                                                        cell.date.weekday(),
                                                                        Weekday::Saturday | Weekday::Sunday
                                                                    );
                                                                    rsx! {
                                                                        span { "{cell.day_text}" }
                                                                        if !cell.is_outside_month {
                                                                            span { class: "text-[10px] opacity-70",
                                                                                if is_weekend { "$120" } else { "$100" }
                                                                            }
                                                                        }
                                                                    }
                                                                })),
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
                    })),
                }
            }
        }
    }
}
