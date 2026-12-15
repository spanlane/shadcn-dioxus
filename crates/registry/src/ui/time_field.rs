//! Segmented wall-clock time field components wrapping `monoxus::time_field`.

use dioxus::prelude::*;
use monoxus::foundation::compose::merge_props;

pub use monoxus::agent::AgentHints;
pub use monoxus::foundation::date_time::{
    CalendarLocale, CalendarTime, DayPeriod, EditableSegmentKind, FieldInvalidEvent,
    FieldInvalidReason, HourCycle, SegmentKind, TimeGranularity, TimeValue,
};
pub use monoxus::foundation::shared::Direction;
pub use monoxus::kernel::ChangeEvent;
pub use monoxus::time_field::{TimeFieldSegmentItem, TimeFieldSnapshot};

const TIME_FIELD_ROOT_CLASS: &str = "flex flex-col gap-1.5";
const TIME_FIELD_LABEL_CLASS: &str = "text-sm leading-none font-medium select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-invalid:text-destructive";
const TIME_FIELD_INPUT_CLASS: &str = "inline-flex h-9 w-fit min-w-0 items-center rounded-md border border-input bg-transparent px-3 py-1 text-base shadow-xs transition-[color,box-shadow] outline-none select-none dark:bg-input/30 md:text-sm focus-within:border-ring focus-within:ring-[3px] focus-within:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 data-disabled:pointer-events-none data-disabled:cursor-not-allowed data-disabled:opacity-50";
const TIME_FIELD_SEGMENT_CLASS: &str = "inline-flex items-center rounded-xs px-0.5 tabular-nums outline-none caret-transparent select-none focus:bg-accent focus:text-accent-foreground data-placeholder:text-muted-foreground data-[segment=literal]:px-0 data-[segment=literal]:text-muted-foreground data-[segment=literal]:select-none data-invalid:text-destructive data-disabled:pointer-events-none data-readonly:text-muted-foreground";

fn time_field_root_class(class: Option<&str>) -> String {
    crate::utils::cn2(TIME_FIELD_ROOT_CLASS, class)
}

fn time_field_label_class(class: Option<&str>) -> String {
    crate::utils::cn2(TIME_FIELD_LABEL_CLASS, class)
}

fn time_field_input_class(class: Option<&str>) -> String {
    crate::utils::cn2(TIME_FIELD_INPUT_CLASS, class)
}

fn time_field_segment_class(class: Option<&str>) -> String {
    crate::utils::cn2(TIME_FIELD_SEGMENT_CLASS, class)
}

fn render_default_time_field_segments(segments: Vec<TimeFieldSegmentItem>) -> Element {
    rsx! {
        for seg in segments {
            TimeFieldSegment {
                key: "{seg.index}",
                part: seg.kind(),
                index: Some(seg.index),
            }
        }
    }
}

/// Properties for [`TimeField`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeFieldProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub value: Option<Option<TimeValue>>,
    #[props(default)]
    pub default_value: Option<TimeValue>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<Option<TimeValue>>>,
    #[props(default)]
    pub on_value_change_details: Option<EventHandler<ChangeEvent<Option<TimeValue>>>>,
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
    pub validate: Option<Callback<TimeValue, Option<Vec<String>>>>,
    #[props(default)]
    pub on_invalid: Option<EventHandler<FieldInvalidEvent>>,
    #[props(default, into)]
    pub error_message_id: Option<String>,
    #[props(default)]
    pub dir: Option<Direction>,
    #[props(default)]
    pub agent: Option<AgentHints>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Styled segmented wall-clock time field container wrapping `monoxus::time_field::TimeFieldRoot`.
#[component]
pub fn TimeField(props: TimeFieldProps) -> Element {
    let merged_class = time_field_root_class(props.class.as_deref());
    let mut base = vec![Attribute::new("data-slot", "time-field", None, false)];
    if !merged_class.is_empty() {
        base.push(Attribute::new("class", merged_class, None, false));
    }
    if let Some(style) = props.style {
        base.push(Attribute::new("style", style, None, false));
    }
    let wrapper_attrs = merge_props(base, props.attributes);

    rsx! {
        div {
            ..wrapper_attrs,
            monoxus::time_field::TimeFieldRoot {
                id: props.id,
                value: props.value,
                default_value: props.default_value,
                on_value_change: props.on_value_change,
                on_value_change_details: props.on_value_change_details,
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
                agent: props.agent,
                {props.children}
            }
        }
    }
}

/// Properties for [`TimeFieldLabel`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeFieldLabelProps {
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

/// Accessible label for [`TimeField`]; clicking focuses the first interactive segment.
#[component]
pub fn TimeFieldLabel(props: TimeFieldLabelProps) -> Element {
    let merged_class = time_field_label_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "time-field-label", None, false)],
        props.attributes,
    );

    rsx! {
        monoxus::time_field::TimeFieldLabel {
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

/// Properties for [`TimeFieldInput`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeFieldInputProps {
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
    pub on_focus_out: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub on_mounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Styled segment container for [`TimeField`].
///
/// Automatically renders styled [`TimeFieldSegment`]s via `render_children` when
/// neither `children` nor `render_children` is provided.
#[component]
pub fn TimeFieldInput(props: TimeFieldInputProps) -> Element {
    let merged_class = time_field_input_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "time-field-input", None, false)],
        props.attributes,
    );

    let has_custom_children = props.children.is_some();
    let effective_render_children = match (props.render_children, has_custom_children) {
        (Some(cb), _) => Some(cb),
        (None, true) => None,
        (None, false) => Some(Callback::new(render_default_time_field_segments)),
    };

    rsx! {
        monoxus::time_field::TimeFieldInput {
            id: props.id,
            class: merged_class,
            style: props.style,
            name: props.name,
            form: props.form,
            child: props.child,
            render_children: effective_render_children,
            on_focus_out: props.on_focus_out,
            on_mounted: props.on_mounted,
            attributes: attributes,
            if let Some(children) = props.children {
                {children}
            }
        }
    }
}

/// Properties for [`TimeFieldSegment`].
#[derive(Clone, PartialEq, Props)]
pub struct TimeFieldSegmentProps {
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

/// Styled spinbutton or literal segment inside a [`TimeFieldInput`].
#[component]
pub fn TimeFieldSegment(props: TimeFieldSegmentProps) -> Element {
    let merged_class = time_field_segment_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "time-field-segment",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        monoxus::time_field::TimeFieldSegment {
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
    TimeField as Root,
    TimeFieldProps as RootProps,
    TimeFieldLabel as Label,
    TimeFieldLabelProps as LabelProps,
    TimeFieldInput as Input,
    TimeFieldInputProps as InputProps,
    TimeFieldSegment as Segment,
    TimeFieldSegmentProps as SegmentProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_field_classes_use_semantic_tokens_without_cn_prefix() {
        let root = time_field_root_class(None);
        let label = time_field_label_class(None);
        let input = time_field_input_class(Some("w-40"));
        let segment = time_field_segment_class(None);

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
            "w-40",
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
    fn time_field_mounts_default_segments_and_emits_slots_in_virtual_dom() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let captured: Rc<RefCell<Vec<(String, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let captured_in_child = captured.clone();

        let mut dom = VirtualDom::new_with_props(
            |captured: Rc<RefCell<Vec<(String, String)>>>| {
                let time = TimeValue::Time(CalendarTime::new(9, 30, 0, 0).unwrap());
                rsx! {
                    TimeField {
                        default_value: Some(time),
                        TimeFieldLabel { "Start time" }
                        TimeFieldInput {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                let mut out = captured.borrow_mut();
                                for attr in &attrs {
                                    if let dioxus::core::AttributeValue::Text(val) = &attr.value {
                                        out.push((attr.name.to_string(), val.clone()));
                                    }
                                }
                                rsx! { div { ..attrs } }
                            }),
                        }
                    }
                    TimeField {
                        default_value: Some(time),
                        TimeFieldLabel { "Auto segments" }
                        TimeFieldInput {}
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
                .any(|(k, v)| k == "data-slot" && v == "time-field-input"),
            "expected data-slot=time-field-input, got: {attrs:?}"
        );
        assert!(
            attrs.iter().any(|(k, v)| k == "role" && v == "group"),
            "expected role=group, got: {attrs:?}"
        );
    }
}
