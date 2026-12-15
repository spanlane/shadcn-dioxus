//! Segmented time range field components wrapping `monoxus::time_range_field`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::agent::AgentHints;
pub use monoxus::foundation::date_time::{
    CalendarLocale, CalendarTime, DayPeriod, EditableSegmentKind, FieldInvalidEvent,
    FieldInvalidReason, HourCycle, SegmentKind, TimeGranularity, TimeRange, TimeValue,
};
pub use monoxus::foundation::shared::Direction;
pub use monoxus::kernel::ChangeEvent;
pub use monoxus::time_field::TimeFieldSegmentItem;
pub use monoxus::time_range_field::{RangeFieldInputKind, TimeRangeFieldSnapshot};

const TIME_RANGE_FIELD_ROOT_CLASS: &str = "flex flex-col gap-1.5";
const TIME_RANGE_FIELD_LABEL_CLASS: &str = "text-sm leading-none font-medium select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-invalid:text-destructive";
const TIME_RANGE_FIELD_INPUT_CLASS: &str = "inline-flex h-9 w-fit min-w-0 items-center rounded-md border border-input bg-transparent px-3 py-1 text-base shadow-xs transition-[color,box-shadow] outline-none select-none dark:bg-input/30 md:text-sm focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-disabled:pointer-events-none data-disabled:cursor-not-allowed data-disabled:opacity-50";
const TIME_RANGE_FIELD_SEGMENT_CLASS: &str = "inline-flex items-center rounded-xs px-0.5 tabular-nums outline-none caret-transparent select-none focus:bg-accent focus:text-accent-foreground data-placeholder:text-muted-foreground data-[segment=literal]:px-0 data-[segment=literal]:text-muted-foreground data-[segment=literal]:select-none data-invalid:text-destructive data-disabled:pointer-events-none data-readonly:text-muted-foreground";

fn time_range_field_root_class(class: Option<&str>) -> String {
    crate::utils::cn2(TIME_RANGE_FIELD_ROOT_CLASS, class)
}

fn time_range_field_label_class(class: Option<&str>) -> String {
    crate::utils::cn2(TIME_RANGE_FIELD_LABEL_CLASS, class)
}

fn time_range_field_input_class(class: Option<&str>) -> String {
    crate::utils::cn2(TIME_RANGE_FIELD_INPUT_CLASS, class)
}

fn time_range_field_segment_class(class: Option<&str>) -> String {
    crate::utils::cn2(TIME_RANGE_FIELD_SEGMENT_CLASS, class)
}

fn render_default_time_range_field_segments(segments: Vec<TimeFieldSegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            TimeRangeFieldSegment {
                key: "{seg.index}",
                part: seg.kind(),
                index: Some(seg.index),
            }
        }
    }
}

/// Properties for [`TimeRangeField`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeRangeFieldProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub value: Option<TimeRange>,
    #[props(default)]
    pub default_value: Option<TimeRange>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<TimeRange>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<TimeRange>>>,
    #[props(default)]
    pub start_value: Option<Option<TimeValue>>,
    #[props(default)]
    pub on_start_value_change: Option<EventHandler<Option<TimeValue>>>,
    #[props(default)]
    pub on_start_value_change_details: Option<EventHandler<ChangeEvent<Option<TimeValue>>>>,
    #[props(default)]
    pub end_value: Option<Option<TimeValue>>,
    #[props(default)]
    pub on_end_value_change: Option<EventHandler<Option<TimeValue>>>,
    #[props(default)]
    pub on_end_value_change_details: Option<EventHandler<ChangeEvent<Option<TimeValue>>>>,
    #[props(default)]
    pub placeholder: Option<TimeValue>,
    #[props(default)]
    pub default_placeholder: Option<TimeValue>,
    #[props(default)]
    pub on_placeholder_change: Option<EventHandler<TimeValue>>,
    #[props(default)]
    pub on_placeholder_change_details: Option<EventHandler<ChangeEvent<TimeValue>>>,
    #[props(default)]
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub granularity: TimeGranularity,
    #[props(default)]
    pub hour_cycle: Option<HourCycle>,
    #[props(default)]
    pub locale: Option<CalendarLocale>,
    #[props(default)]
    pub min_value: Option<TimeValue>,
    #[props(default)]
    pub max_value: Option<TimeValue>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub read_only: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default)]
    pub read_only_segments: Vec<EditableSegmentKind>,
    #[props(default)]
    pub validate: Option<Callback<TimeRange, Option<Vec<String>>>>,
    #[props(default)]
    pub on_invalid: Option<EventHandler<FieldInvalidEvent>>,
    #[props(default, into)]
    pub error_message_id: Option<String>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Styled root group container (`<div role="group">`) wrapping `monoxus::time_range_field::TimeRangeFieldRoot`.
#[component]
pub fn TimeRangeField(props: TimeRangeFieldProps) -> Element {
    let merged_class = time_range_field_root_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "time-range-field", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::time_range_field::TimeRangeFieldRoot {
            id: props.id,
            class: merged_class,
            style: props.style,
            value: props.value,
            default_value: props.default_value,
            on_value_change: props.on_value_change,
            on_value_change_details: props.on_value_change_details,
            start_value: props.start_value,
            on_start_value_change: props.on_start_value_change,
            on_start_value_change_details: props.on_start_value_change_details,
            end_value: props.end_value,
            on_end_value_change: props.on_end_value_change,
            on_end_value_change_details: props.on_end_value_change_details,
            placeholder: props.placeholder,
            default_placeholder: props.default_placeholder,
            on_placeholder_change: props.on_placeholder_change,
            on_placeholder_change_details: props.on_placeholder_change_details,
            on_focus_out: props.on_focus_out,
            granularity: props.granularity,
            hour_cycle: props.hour_cycle,
            locale: props.locale,
            min_value: props.min_value,
            max_value: props.max_value,
            disabled: props.disabled,
            read_only: props.read_only,
            required: props.required,
            read_only_segments: props.read_only_segments,
            validate: props.validate,
            on_invalid: props.on_invalid,
            error_message_id: props.error_message_id,
            dir: props.dir,
            child: props.child,
            on_mounted: props.on_mounted,
            agent: props.agent,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`TimeRangeFieldLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeRangeFieldLabelProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Accessible label for [`TimeRangeField`]; clicking focuses the first interactive segment.
#[component]
pub fn TimeRangeFieldLabel(props: TimeRangeFieldLabelProps) -> Element {
    let merged_class = time_range_field_label_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "time-range-field-label",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::time_range_field::TimeRangeFieldLabel {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_click: props.on_click,
            on_mounted: props.on_mounted,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`TimeRangeFieldInput`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeRangeFieldInputProps {
    pub kind: RangeFieldInputKind,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<Vec<TimeFieldSegmentItem>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Styled endpoint input (`Start` or `End`) inside a [`TimeRangeField`].
///
/// Automatically renders styled [`TimeRangeFieldSegment`]s via `render_children` when
/// neither `children` nor `render_children` is provided.
#[component]
pub fn TimeRangeFieldInput(props: TimeRangeFieldInputProps) -> Element {
    let merged_class = time_range_field_input_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "time-range-field-input",
            None,
            false,
        )],
        props.attributes,
    );

    let has_custom_children = props.children.is_some();
    let effective_render_children = match (props.render_children, has_custom_children) {
        (Some(cb), _) => Some(cb),
        (None, true) => None,
        (None, false) => Some(Callback::new(render_default_time_range_field_segments)),
    };

    rsx! {
        monoxus::time_range_field::TimeRangeFieldInput {
            kind: props.kind,
            id: props.id,
            class: merged_class,
            style: props.style,
            name: props.name,
            form: props.form,
            child: props.child,
            render_children: effective_render_children,
            on_mounted: props.on_mounted,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            }
        }
    }
}

/// Shared properties for [`TimeRangeFieldStartInput`] and [`TimeRangeFieldEndInput`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeRangeFieldEndpointInputProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default, into)]
    pub name: Option<String>,
    #[props(default, into)]
    pub form: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub render_children: Option<Callback<Vec<TimeFieldSegmentItem>, Element>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Convenience wrapper for [`TimeRangeFieldInput`] with `kind: RangeFieldInputKind::Start`.
#[component]
pub fn TimeRangeFieldStartInput(props: TimeRangeFieldEndpointInputProps) -> Element {
    rsx! {
        TimeRangeFieldInput {
            kind: RangeFieldInputKind::Start,
            id: props.id,
            class: props.class,
            style: props.style,
            name: props.name,
            form: props.form,
            child: props.child,
            render_children: props.render_children,
            on_mounted: props.on_mounted,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

/// Convenience wrapper for [`TimeRangeFieldInput`] with `kind: RangeFieldInputKind::End`.
#[component]
pub fn TimeRangeFieldEndInput(props: TimeRangeFieldEndpointInputProps) -> Element {
    rsx! {
        TimeRangeFieldInput {
            kind: RangeFieldInputKind::End,
            id: props.id,
            class: props.class,
            style: props.style,
            name: props.name,
            form: props.form,
            child: props.child,
            render_children: props.render_children,
            on_mounted: props.on_mounted,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

/// Properties for [`TimeRangeFieldSegment`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeRangeFieldSegmentProps {
    pub part: SegmentKind,
    #[props(default)]
    pub index: Option<usize>,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_blur: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_paste: Option<EventHandler<ClipboardEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Styled spinbutton or literal segment inside a [`TimeRangeFieldInput`].
#[component]
pub fn TimeRangeFieldSegment(props: TimeRangeFieldSegmentProps) -> Element {
    let merged_class = time_range_field_segment_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "time-range-field-segment",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::time_range_field::TimeRangeFieldSegment {
            part: props.part,
            index: props.index,
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            on_key_down: props.on_key_down,
            on_focus: props.on_focus,
            on_blur: props.on_blur,
            on_paste: props.on_paste,
            on_mounted: props.on_mounted,
            attributes: attributes,
            children: props.children,
        }
    }
}

pub use self::{
    TimeRangeField as Root,
    TimeRangeFieldProps as RootProps,
    TimeRangeFieldLabel as Label,
    TimeRangeFieldLabelProps as LabelProps,
    TimeRangeFieldInput as Input,
    TimeRangeFieldInputProps as InputProps,
    TimeRangeFieldStartInput as StartInput,
    TimeRangeFieldEndpointInputProps as StartInputProps,
    TimeRangeFieldEndInput as EndInput,
    TimeRangeFieldEndpointInputProps as EndInputProps,
    TimeRangeFieldSegment as Segment,
    TimeRangeFieldSegmentProps as SegmentProps,
};

#[cfg(test)]
mod tests {
    use super::*;
    use monoxus::foundation::date_time::CalendarTime;

    #[test]
    fn time_range_field_classes_use_semantic_tokens_without_cn_prefix() {
        let root = time_range_field_root_class(Some("w-fit"));
        let label = time_range_field_label_class(None);
        let input = time_range_field_input_class(None);
        let segment = time_range_field_segment_class(None);

        for class_str in [&root, &label, &input, &segment] {
            assert!(
                !class_str.contains("cn-"),
                "unexpected `.cn-*` class in: {class_str}"
            );
        }

        let input_tokens: Vec<&str> = input.split_whitespace().collect();
        for expected in [
            "border-input",
            "bg-transparent",
            "dark:bg-input/30",
            "shadow-xs",
            "focus-within:border-ring",
            "focus-within:ring-ring/50",
            "aria-invalid:border-destructive",
            "aria-invalid:ring-destructive/20",
            "dark:aria-invalid:ring-destructive/40",
        ] {
            assert!(
                input_tokens.contains(&expected),
                "missing token `{expected}` in: {input}"
            );
        }
        assert!(
            !input_tokens.contains(&"data-invalid:border-destructive"),
            "unexpected low-specificity `data-invalid:border-destructive` in: {input}"
        );
        let seg_tokens: Vec<&str> = segment.split_whitespace().collect();
        assert!(
            !seg_tokens.contains(&"data-disabled:opacity-50"),
            "segment must not compound disabled opacity over parent input: {segment}"
        );
    }

    #[test]
    fn time_range_field_mounts_start_and_end_inputs_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                let range = TimeRange::new(
                    Some(TimeValue::Time(CalendarTime::new(9, 30, 0, 0).unwrap())),
                    Some(TimeValue::Time(CalendarTime::new(17, 0, 0, 0).unwrap())),
                );
                rsx! {
                    TimeRangeField {
                        default_value: Some(range),
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            let mut out = captured.borrow_mut();
                            for attr in &attrs {
                                if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                    out.push((attr.name.to_string(), val.clone()));
                                }
                            }
                            rsx! {
                                div {
                                    ..attrs,
                                    TimeRangeFieldLabel { "Office hours" }
                                    div {
                                        class: "flex items-center gap-2",
                                        TimeRangeFieldStartInput {}
                                        span { "–" }
                                        TimeRangeFieldEndInput {}
                                    }
                                }
                            }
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
                .any(|(k, v)| k == "data-slot" && v == "time-range-field"),
            "expected data-slot=time-range-field, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "group"),
            "expected role=group, got: {attrs:?}"
        );
    }
}
