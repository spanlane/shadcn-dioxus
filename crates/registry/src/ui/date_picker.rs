//! Date picker and date range picker components composing [`Popover`], [`Button`],
//! [`Calendar`], and [`RangeCalendar`].

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

use crate::icons::Calendar as CalendarIcon;
use crate::ui::button::{Button, ButtonVariant};
use crate::ui::calendar::{Calendar, CalendarCaptionLayout, CalendarDate, CalendarLocale};
use crate::ui::popover::{Popover, PopoverAlign, PopoverContent, PopoverTrigger};
use crate::ui::range_calendar::{DateRange, RangeCalendar};

const DATE_PICKER_TRIGGER_CLASS: &str =
    "w-[280px] justify-start text-left font-normal data-empty:text-muted-foreground";
const DATE_RANGE_PICKER_TRIGGER_CLASS: &str =
    "w-[300px] justify-start text-left font-normal data-empty:text-muted-foreground";
const DATE_PICKER_CONTENT_CLASS: &str = "w-auto p-0";

fn date_picker_trigger_class(class: Option<&str>) -> String {
    crate::utils::cn2(DATE_PICKER_TRIGGER_CLASS, class)
}

fn date_range_picker_trigger_class(class: Option<&str>) -> String {
    crate::utils::cn2(DATE_RANGE_PICKER_TRIGGER_CLASS, class)
}

fn format_date_range(range: DateRange, locale: &CalendarLocale) -> Option<String> {
    match (range.start, range.end) {
        (Some(start), Some(end)) => Some(format!(
            "{} - {}",
            locale.long_date_label(start),
            locale.long_date_label(end)
        )),
        (Some(start), None) => Some(locale.long_date_label(start)),
        (None, Some(end)) => Some(locale.long_date_label(end)),
        (None, None) => None,
    }
}

/// Properties for [`DatePicker`].
#[derive(Clone, PartialEq, Props)]
pub struct DatePickerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub content_class: Option<String>,
    #[props(default)]
    pub value: Option<Option<CalendarDate>>,
    #[props(default)]
    pub default_value: Option<CalendarDate>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<Option<CalendarDate>>>,
    #[props(default)]
    pub placeholder: Option<CalendarDate>,
    #[props(default)]
    pub default_placeholder: Option<CalendarDate>,
    #[props(default)]
    pub on_placeholder_change: Option<EventHandler<CalendarDate>>,
    #[props(default = String::from("Pick a date"), into)]
    pub placeholder_text: String,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default = true)]
    pub close_on_select: bool,
    #[props(default)]
    pub caption_layout: CalendarCaptionLayout,
    #[props(default)]
    pub min_value: Option<CalendarDate>,
    #[props(default)]
    pub max_value: Option<CalendarDate>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub locale: Option<CalendarLocale>,
    #[props(default = PopoverAlign::Start)]
    pub align: PopoverAlign,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Single-date picker composing [`Popover`], [`Button`], and [`Calendar`].
#[component]
pub fn DatePicker(props: DatePickerProps) -> Element {
    let mut selected_sig = use_signal(|| props.default_value);
    let mut open_sig = use_signal(|| props.default_open);

    let is_value_controlled = props.value.is_some();
    let is_open_controlled = props.open.is_some();

    let current_value = props.value.unwrap_or_else(|| *selected_sig.read());
    let current_open = props.open.unwrap_or_else(|| *open_sig.read());
    let is_empty = current_value.is_none();

    let effective_locale = props.locale.clone().unwrap_or(CalendarLocale::EnUs);
    let formatted_label = current_value.map(|date| effective_locale.long_date_label(date));

    let trigger_class = date_picker_trigger_class(props.class.as_deref());
    let content_class =
        crate::utils::cn2(DATE_PICKER_CONTENT_CLASS, props.content_class.as_deref());
    let placeholder_text = props.placeholder_text;
    let disabled = props.disabled;
    let trigger_user_attrs = props.attributes;

    let on_open_change = props.on_open_change;
    let on_value_change = props.on_value_change;
    let close_on_select = props.close_on_select;

    rsx! {
        Popover {
            id: props.id,
            open: Some(current_open),
            on_open_change: move |next_open| {
                if !is_open_controlled {
                    open_sig.set(next_open);
                }
                if let Some(handler) = on_open_change {
                    handler.call(next_open);
                }
            },
            PopoverTrigger {
                disabled: disabled,
                child: Some(Callback::new(move |trigger_attrs: Vec<Attribute>| {
                    let mut base_attrs = Vec::with_capacity(2);
                    base_attrs.push(Attribute::new(
                        "data-slot",
                        "date-picker-trigger",
                        None,
                        false,
                    ));
                    base_attrs.push(Attribute::new(
                        "data-empty",
                        if is_empty { "true" } else { "false" },
                        None,
                        false,
                    ));
                    let with_trigger = merge_props(base_attrs, trigger_attrs);
                    let merged_attrs = merge_props(with_trigger, trigger_user_attrs.clone());

                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            disabled: disabled,
                            class: trigger_class.clone(),
                            attributes: merged_attrs,
                            CalendarIcon {}
                            if let Some(ref label) = formatted_label {
                                span { "{label}" }
                            } else {
                                span { "{placeholder_text}" }
                            }
                        }
                    }
                })),
            }
            PopoverContent {
                align: props.align,
                class: content_class,
                Calendar {
                    value: Some(current_value),
                    on_value_change: move |next_date| {
                        if !is_value_controlled {
                            selected_sig.set(next_date);
                        }
                        if let Some(handler) = on_value_change {
                            handler.call(next_date);
                        }
                        if close_on_select && next_date.is_some() {
                            if !is_open_controlled {
                                open_sig.set(false);
                            }
                            if let Some(handler) = on_open_change {
                                handler.call(false);
                            }
                        }
                    },
                    placeholder: props.placeholder,
                    default_placeholder: props.default_placeholder,
                    on_placeholder_change: props.on_placeholder_change,
                    caption_layout: props.caption_layout,
                    min_value: props.min_value,
                    max_value: props.max_value,
                    disabled: disabled,
                    locale: props.locale,
                }
            }
        }
    }
}

/// Properties for [`DateRangePicker`].
#[derive(Clone, PartialEq, Props)]
pub struct DateRangePickerProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub content_class: Option<String>,
    #[props(default)]
    pub value: Option<DateRange>,
    #[props(default)]
    pub default_value: Option<DateRange>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<DateRange>>,
    #[props(default)]
    pub placeholder: Option<CalendarDate>,
    #[props(default)]
    pub default_placeholder: Option<CalendarDate>,
    #[props(default)]
    pub on_placeholder_change: Option<EventHandler<CalendarDate>>,
    #[props(default = String::from("Pick a date range"), into)]
    pub placeholder_text: String,
    #[props(default)]
    pub open: Option<bool>,
    #[props(default = false)]
    pub default_open: bool,
    #[props(default)]
    pub on_open_change: Option<EventHandler<bool>>,
    #[props(default = false)]
    pub close_on_select: bool,
    #[props(default = 2)]
    pub number_of_months: usize,
    #[props(default)]
    pub caption_layout: CalendarCaptionLayout,
    #[props(default)]
    pub min_value: Option<CalendarDate>,
    #[props(default)]
    pub max_value: Option<CalendarDate>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub locale: Option<CalendarLocale>,
    #[props(default = PopoverAlign::Start)]
    pub align: PopoverAlign,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Date range picker composing [`Popover`], [`Button`], and [`RangeCalendar`].
#[component]
pub fn DateRangePicker(props: DateRangePickerProps) -> Element {
    let mut range_sig = use_signal(|| props.default_value.unwrap_or_default());
    let mut open_sig = use_signal(|| props.default_open);

    let is_value_controlled = props.value.is_some();
    let is_open_controlled = props.open.is_some();

    let current_range = props.value.unwrap_or_else(|| *range_sig.read());
    let current_open = props.open.unwrap_or_else(|| *open_sig.read());
    let is_empty = current_range.is_empty();

    let effective_locale = props.locale.clone().unwrap_or(CalendarLocale::EnUs);
    let formatted_label = format_date_range(current_range, &effective_locale);

    let trigger_class = date_range_picker_trigger_class(props.class.as_deref());
    let content_class =
        crate::utils::cn2(DATE_PICKER_CONTENT_CLASS, props.content_class.as_deref());
    let placeholder_text = props.placeholder_text;
    let disabled = props.disabled;
    let trigger_user_attrs = props.attributes;

    let on_open_change = props.on_open_change;
    let on_value_change = props.on_value_change;
    let close_on_select = props.close_on_select;

    rsx! {
        Popover {
            id: props.id,
            open: Some(current_open),
            on_open_change: move |next_open| {
                if !is_open_controlled {
                    open_sig.set(next_open);
                }
                if let Some(handler) = on_open_change {
                    handler.call(next_open);
                }
            },
            PopoverTrigger {
                disabled: disabled,
                child: Some(Callback::new(move |trigger_attrs: Vec<Attribute>| {
                    let mut base_attrs = Vec::with_capacity(2);
                    base_attrs.push(Attribute::new(
                        "data-slot",
                        "date-range-picker-trigger",
                        None,
                        false,
                    ));
                    base_attrs.push(Attribute::new(
                        "data-empty",
                        if is_empty { "true" } else { "false" },
                        None,
                        false,
                    ));
                    let with_trigger = merge_props(base_attrs, trigger_attrs);
                    let merged_attrs = merge_props(with_trigger, trigger_user_attrs.clone());

                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            disabled: disabled,
                            class: trigger_class.clone(),
                            attributes: merged_attrs,
                            CalendarIcon {}
                            if let Some(ref label) = formatted_label {
                                span { "{label}" }
                            } else {
                                span { "{placeholder_text}" }
                            }
                        }
                    }
                })),
            }
            PopoverContent {
                align: props.align,
                class: content_class,
                RangeCalendar {
                    value: Some(current_range),
                    on_value_change: move |next_range: DateRange| {
                        if !is_value_controlled {
                            range_sig.set(next_range);
                        }
                        if let Some(handler) = on_value_change {
                            handler.call(next_range);
                        }
                        if close_on_select && next_range.is_complete() {
                            if !is_open_controlled {
                                open_sig.set(false);
                            }
                            if let Some(handler) = on_open_change {
                                handler.call(false);
                            }
                        }
                    },
                    placeholder: props.placeholder,
                    default_placeholder: props.default_placeholder,
                    on_placeholder_change: props.on_placeholder_change,
                    number_of_months: props.number_of_months,
                    caption_layout: props.caption_layout,
                    min_value: props.min_value,
                    max_value: props.max_value,
                    disabled: disabled,
                    locale: props.locale,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_picker_trigger_class_includes_data_empty_variant() {
        let merged = date_picker_trigger_class(Some("w-64"));
        let tokens: Vec<&str> = merged.split_whitespace().collect();
        assert!(
            tokens.contains(&"data-empty:text-muted-foreground"),
            "missing `data-empty:text-muted-foreground` in: {merged}"
        );
        assert!(tokens.contains(&"w-64"), "missing `w-64` in: {merged}");
    }

    #[test]
    fn date_range_formatting_handles_empty_partial_and_complete() {
        let locale = CalendarLocale::EnUs;
        let start = CalendarDate::new(2026, 4, 10).unwrap();
        let end = CalendarDate::new(2026, 4, 18).unwrap();

        assert_eq!(format_date_range(DateRange::default(), &locale), None);
        assert_eq!(
            format_date_range(DateRange::new(Some(start), None), &locale).as_deref(),
            Some("April 10, 2026")
        );
        assert_eq!(
            format_date_range(DateRange::new(Some(start), Some(end)), &locale).as_deref(),
            Some("April 10, 2026 - April 18, 2026")
        );
    }

    #[test]
    fn date_picker_and_range_picker_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            let placeholder = CalendarDate::new(2026, 4, 15).unwrap();
            let end = CalendarDate::new(2026, 4, 20).unwrap();
            rsx! {
                div {
                    DatePicker {
                        default_placeholder: Some(placeholder),
                        default_open: true,
                    }
                    DateRangePicker {
                        default_placeholder: Some(placeholder),
                        default_value: Some(DateRange::new(Some(placeholder), Some(end))),
                        default_open: true,
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }
}
