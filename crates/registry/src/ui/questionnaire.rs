//! Styled multi-step questionnaire components backed by `shadcn-dioxus-primitives::questionnaire`.

use dioxus::prelude::*;
use shadcn_dioxus_primitives::merge_props;

pub use shadcn_dioxus_primitives::questionnaire::{
    QuestionnaireChoiceDefinition, QuestionnaireInputType, QuestionnaireItemDefinition,
    QuestionnaireItemStatus, QuestionnaireItemValue, QuestionnaireRuntime,
    QuestionnaireShortcutMode, QuestionnaireSubmitData, QuestionnaireValueChange,
    use_questionnaire,
};

use crate::icons::Check;
use crate::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::utils::cn2;

const QUESTIONNAIRE_CLASS: &str = "cn-questionnaire flex w-full min-w-0 flex-col";
const QUESTIONNAIRE_PROGRESS_CLASS: &str = "cn-questionnaire-progress min-h-4 w-fit min-w-[14ch] font-medium text-muted-foreground tabular-nums";
const QUESTIONNAIRE_ITEM_CLASS: &str = "cn-questionnaire-item min-w-0 border-0 p-0 outline-none";
const QUESTIONNAIRE_TITLE_CLASS: &str = "cn-questionnaire-title cn-font-heading text-pretty";
const QUESTIONNAIRE_DESCRIPTION_CLASS: &str =
    "cn-questionnaire-description text-pretty text-muted-foreground";
const QUESTIONNAIRE_CHOICES_CLASS: &str =
    "cn-questionnaire-choices group/questionnaire-choices grid min-w-0";
const QUESTIONNAIRE_CHOICE_CLASS: &str = "cn-questionnaire-choice group/questionnaire-choice relative flex min-h-11 cursor-pointer items-start text-start transition-colors outline-none select-none data-disabled:pointer-events-none data-disabled:cursor-not-allowed data-disabled:opacity-50";
const QUESTIONNAIRE_CHOICE_INPUT_CLASS: &str =
    "cn-questionnaire-choice-input absolute inset-0 z-10 size-full cursor-pointer opacity-0";
const QUESTIONNAIRE_CHOICE_INDICATOR_CLASS: &str = "cn-questionnaire-choice-indicator pointer-events-none relative flex shrink-0 translate-y-0.5 items-center justify-center border group-data-[type=radio]/questionnaire-choice:rounded-full";
const QUESTIONNAIRE_CHOICE_INDICATOR_DOT_CLASS: &str = "cn-questionnaire-choice-indicator-dot hidden rounded-full group-data-[type=checkbox]/questionnaire-choice:hidden group-data-checked/questionnaire-choice:block";
const QUESTIONNAIRE_CHOICE_INDICATOR_CHECK_CLASS: &str = "cn-questionnaire-choice-indicator-check hidden group-data-[type=radio]/questionnaire-choice:hidden group-data-checked/questionnaire-choice:block";
const QUESTIONNAIRE_CHOICE_LABEL_CLASS: &str = "cn-questionnaire-choice-label cn-questionnaire-choice-content flex min-w-0 flex-1 flex-col leading-snug";
const QUESTIONNAIRE_CHOICE_SHORTCUT_CLASS: &str = "cn-questionnaire-choice-shortcut cn-questionnaire-shortcut pointer-events-none ms-auto hidden shrink-0 translate-y-0.5 group-data-[shortcut]/questionnaire-choice:inline-flex";
const QUESTIONNAIRE_CHOICE_DESCRIPTION_CLASS: &str = "cn-questionnaire-choice-description";
const QUESTIONNAIRE_INPUT_WRAPPER_CLASS: &str =
    "cn-questionnaire-input-wrapper group/questionnaire-input relative min-w-0";
const QUESTIONNAIRE_INPUT_CLASS: &str = "cn-questionnaire-input min-h-11 w-full min-w-0 transition-[color,box-shadow,background-color] outline-none disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 sm:min-h-0 selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground";
const QUESTIONNAIRE_ERROR_CLASS: &str = "cn-questionnaire-error text-destructive";
const QUESTIONNAIRE_ACTIONS_CLASS: &str = "cn-questionnaire-actions grid min-h-11 w-full grid-cols-[minmax(0,1fr)_auto_auto] items-center";
const QUESTIONNAIRE_PREVIOUS_CLASS: &str =
    "cn-questionnaire-previous col-start-1 row-start-1 min-h-11 justify-self-start sm:min-h-0";
const QUESTIONNAIRE_SKIP_CLASS: &str =
    "cn-questionnaire-skip col-start-2 row-start-1 min-h-11 justify-self-end sm:min-h-0";
const QUESTIONNAIRE_NEXT_CLASS: &str =
    "cn-questionnaire-next col-start-3 row-start-1 min-h-11 justify-self-end sm:min-h-0";
const QUESTIONNAIRE_SUBMIT_CLASS: &str =
    "cn-questionnaire-submit col-start-3 row-start-1 min-h-11 justify-self-end sm:min-h-0";

fn questionnaire_class(class: Option<&str>) -> String {
    cn2(QUESTIONNAIRE_CLASS, class)
}

fn questionnaire_progress_class(class: Option<&str>) -> String {
    cn2(QUESTIONNAIRE_PROGRESS_CLASS, class)
}

fn questionnaire_item_class(class: Option<&str>) -> String {
    cn2(QUESTIONNAIRE_ITEM_CLASS, class)
}

fn questionnaire_action_button_class(
    variant: ButtonVariant,
    size: ButtonSize,
    slot_class: &str,
    class: Option<&str>,
) -> String {
    let extra = cn2(slot_class, class);
    button_variants(variant, size, Some(&extra))
}

/// Properties for [`Questionnaire`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub items: Option<Vec<QuestionnaireItemDefinition>>,
    #[props(default, into)]
    pub item: Option<String>,
    #[props(default, into)]
    pub default_item: Option<String>,
    #[props(default)]
    pub shortcuts: Option<QuestionnaireShortcutMode>,
    #[props(default = true)]
    pub no_validate: bool,
    #[props(default)]
    pub on_item_change: Option<EventHandler<String>>,
    #[props(default)]
    pub on_value_change: Option<EventHandler<QuestionnaireValueChange>>,
    #[props(default)]
    pub on_submit: Option<EventHandler<QuestionnaireSubmitData>>,
    #[props(default)]
    pub on_skip: Option<EventHandler<String>>,
    #[props(default)]
    pub on_reset: Option<EventHandler<()>>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Root form container managing multi-step questionnaire state and keyboard shortcuts.
#[component]
pub fn Questionnaire(props: QuestionnaireProps) -> Element {
    let merged_class = questionnaire_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new("data-slot", "questionnaire", None, false)],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Root {
            id: props.id,
            class: merged_class,
            style: props.style,
            items: props.items,
            item: props.item,
            default_item: props.default_item,
            shortcuts: props.shortcuts,
            no_validate: props.no_validate,
            on_item_change: props.on_item_change,
            on_value_change: props.on_value_change,
            on_submit: props.on_submit,
            on_skip: props.on_skip,
            on_reset: props.on_reset,
            on_key_down: props.on_key_down,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`QuestionnaireProgress`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireProgressProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Step progress indicator for [`Questionnaire`].
#[component]
pub fn QuestionnaireProgress(props: QuestionnaireProgressProps) -> Element {
    let merged_class = questionnaire_progress_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "questionnaire-progress",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Progress {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`QuestionnaireItem`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireItemProps {
    #[props(into)]
    pub name: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = false)]
    pub required: bool,
    #[props(default = false)]
    pub multiple: bool,
    #[props(default = false)]
    pub invalid: bool,
    #[props(default)]
    pub default_choices: Option<Vec<String>>,
    #[props(default, into)]
    pub default_input: Option<String>,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(default)]
    pub on_status_change: Option<EventHandler<QuestionnaireItemStatus>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Individual step fieldset inside [`Questionnaire`].
#[component]
pub fn QuestionnaireItem(props: QuestionnaireItemProps) -> Element {
    let merged_class = questionnaire_item_class(props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "questionnaire-item",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Item {
            name: props.name,
            disabled: props.disabled,
            required: props.required,
            multiple: props.multiple,
            invalid: props.invalid,
            default_choices: props.default_choices,
            default_input: props.default_input,
            id: props.id,
            class: merged_class,
            style: props.style,
            on_key_down: props.on_key_down,
            on_status_change: props.on_status_change,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`QuestionnaireTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireTitleProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Legend title for a [`QuestionnaireItem`].
#[component]
pub fn QuestionnaireTitle(props: QuestionnaireTitleProps) -> Element {
    let merged_class = cn2(QUESTIONNAIRE_TITLE_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "questionnaire-title",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Title {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`QuestionnaireDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireDescriptionProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Helper description associated with a [`QuestionnaireItem`].
#[component]
pub fn QuestionnaireDescription(props: QuestionnaireDescriptionProps) -> Element {
    let merged_class = cn2(QUESTIONNAIRE_DESCRIPTION_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "questionnaire-description",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Description {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`QuestionnaireChoices`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireChoicesProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Grid container for [`QuestionnaireChoice`] options.
#[component]
pub fn QuestionnaireChoices(props: QuestionnaireChoicesProps) -> Element {
    let merged_class = cn2(QUESTIONNAIRE_CHOICES_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "questionnaire-choices",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Choices {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            {props.children}
        }
    }
}

/// Properties for [`QuestionnaireChoice`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireChoiceProps {
    #[props(into)]
    pub value: String,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default)]
    pub checked: Option<bool>,
    #[props(default)]
    pub default_checked: Option<bool>,
    #[props(default)]
    pub on_change: Option<EventHandler<bool>>,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    pub children: Element,
}

/// Selectable radio or checkbox choice card with indicator and shortcut badge.
#[component]
pub fn QuestionnaireChoice(props: QuestionnaireChoiceProps) -> Element {
    let merged_class = cn2(QUESTIONNAIRE_CHOICE_CLASS, props.class.as_deref());
    let merged_style = match props.style {
        Some(extra) if !extra.trim().is_empty() => format!("position: relative; {extra}"),
        _ => "position: relative;".to_string(),
    };
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "questionnaire-choice",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Choice {
            value: props.value,
            disabled: props.disabled,
            checked: props.checked,
            default_checked: props.default_checked,
            on_change: props.on_change,
            id: props.id,
            class: merged_class,
            style: Some(merged_style),
            child: props.child,
            attributes: attributes,
            shadcn_dioxus_primitives::questionnaire::ChoiceInput {
                class: QUESTIONNAIRE_CHOICE_INPUT_CLASS,
                "data-slot": "questionnaire-choice-input",
            }
            span {
                "aria-hidden": "true",
                "data-slot": "questionnaire-choice-indicator",
                class: QUESTIONNAIRE_CHOICE_INDICATOR_CLASS,
                span {
                    "data-slot": "questionnaire-choice-indicator-dot",
                    class: QUESTIONNAIRE_CHOICE_INDICATOR_DOT_CLASS,
                }
                Check {
                    class: QUESTIONNAIRE_CHOICE_INDICATOR_CHECK_CLASS,
                    "data-slot": "questionnaire-choice-indicator-check",
                }
            }
            shadcn_dioxus_primitives::questionnaire::ChoiceLabel {
                class: QUESTIONNAIRE_CHOICE_LABEL_CLASS,
                "data-slot": "questionnaire-choice-label",
                {props.children}
            }
            shadcn_dioxus_primitives::questionnaire::ChoiceShortcut {
                class: QUESTIONNAIRE_CHOICE_SHORTCUT_CLASS,
                "data-slot": "questionnaire-choice-shortcut",
            }
        }
    }
}

/// Properties for [`QuestionnaireChoiceDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireChoiceDescriptionProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Secondary description text inside a [`QuestionnaireChoice`].
#[component]
pub fn QuestionnaireChoiceDescription(props: QuestionnaireChoiceDescriptionProps) -> Element {
    let merged_class = cn2(
        QUESTIONNAIRE_CHOICE_DESCRIPTION_CLASS,
        props.class.as_deref(),
    );
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "questionnaire-choice-description", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        span {
            ..attributes,
            {props.children}
        }
    }
}

/// Properties for [`QuestionnaireInput`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireInputProps {
    #[props(default = QuestionnaireInputType::Text)]
    pub r#type: QuestionnaireInputType,
    #[props(default, into)]
    pub value: Option<String>,
    #[props(default, into)]
    pub default_value: Option<String>,
    #[props(default = false)]
    pub disabled: bool,
    #[props(default, into)]
    pub placeholder: Option<String>,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_input: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_change: Option<EventHandler<FormEvent>>,
    #[props(default)]
    pub on_focus: Option<EventHandler<FocusEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Free-text answer input wrapped in `.cn-questionnaire-input-wrapper`.
#[component]
pub fn QuestionnaireInput(props: QuestionnaireInputProps) -> Element {
    let merged_class = cn2(QUESTIONNAIRE_INPUT_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "questionnaire-input",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        div {
            "data-slot": "questionnaire-input-wrapper",
            class: QUESTIONNAIRE_INPUT_WRAPPER_CLASS,
            shadcn_dioxus_primitives::questionnaire::Input {
                r#type: props.r#type,
                value: props.value,
                default_value: props.default_value,
                disabled: props.disabled,
                placeholder: props.placeholder,
                id: props.id,
                class: merged_class,
                style: props.style,
                on_input: props.on_input,
                on_change: props.on_change,
                on_focus: props.on_focus,
                child: props.child,
                attributes: attributes,
            }
        }
    }
}

/// Properties for [`QuestionnaireError`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireErrorProps {
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Validation error message associated with a [`QuestionnaireItem`].
#[component]
pub fn QuestionnaireError(props: QuestionnaireErrorProps) -> Element {
    let merged_class = cn2(QUESTIONNAIRE_ERROR_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![Attribute::new(
            "data-slot",
            "questionnaire-error",
            None,
            false,
        )],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Error {
            id: props.id,
            class: merged_class,
            style: props.style,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`QuestionnaireActions`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireActionsProps {
    #[props(default, into)]
    pub class: Option<String>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Element,
}

/// Footer grid holding [`QuestionnairePrevious`], [`QuestionnaireSkip`], [`QuestionnaireNext`], and [`QuestionnaireSubmit`].
#[component]
pub fn QuestionnaireActions(props: QuestionnaireActionsProps) -> Element {
    let merged_class = cn2(QUESTIONNAIRE_ACTIONS_CLASS, props.class.as_deref());
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "questionnaire-actions", None, false),
            Attribute::new("class", merged_class, None, false),
        ],
        props.attributes,
    );

    rsx! {
        div {
            ..attributes,
            {props.children}
        }
    }
}

/// Properties for [`QuestionnairePrevious`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnairePreviousProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = ButtonVariant::Outline)]
    pub variant: ButtonVariant,
    #[props(default = ButtonSize::Default)]
    pub size: ButtonSize,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Navigation button returning to the previous questionnaire item.
#[component]
pub fn QuestionnairePrevious(props: QuestionnairePreviousProps) -> Element {
    let merged_class = questionnaire_action_button_class(
        props.variant,
        props.size,
        QUESTIONNAIRE_PREVIOUS_CLASS,
        props.class.as_deref(),
    );
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "questionnaire-previous", None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
            Attribute::new("data-variant", props.variant.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Previous {
            disabled: props.disabled,
            id: props.id,
            class: merged_class,
            style: props.style,
            on_click: props.on_click,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`QuestionnaireSkip`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireSkipProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = ButtonVariant::Outline)]
    pub variant: ButtonVariant,
    #[props(default = ButtonSize::Default)]
    pub size: ButtonSize,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Navigation button skipping the current optional questionnaire item.
#[component]
pub fn QuestionnaireSkip(props: QuestionnaireSkipProps) -> Element {
    let merged_class = questionnaire_action_button_class(
        props.variant,
        props.size,
        QUESTIONNAIRE_SKIP_CLASS,
        props.class.as_deref(),
    );
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "questionnaire-skip", None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
            Attribute::new("data-variant", props.variant.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Skip {
            disabled: props.disabled,
            id: props.id,
            class: merged_class,
            style: props.style,
            on_click: props.on_click,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`QuestionnaireNext`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireNextProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = ButtonVariant::Default)]
    pub variant: ButtonVariant,
    #[props(default = ButtonSize::Default)]
    pub size: ButtonSize,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Navigation button advancing to the next questionnaire item.
#[component]
pub fn QuestionnaireNext(props: QuestionnaireNextProps) -> Element {
    let merged_class = questionnaire_action_button_class(
        props.variant,
        props.size,
        QUESTIONNAIRE_NEXT_CLASS,
        props.class.as_deref(),
    );
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "questionnaire-next", None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
            Attribute::new("data-variant", props.variant.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Next {
            disabled: props.disabled,
            id: props.id,
            class: merged_class,
            style: props.style,
            on_click: props.on_click,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

/// Properties for [`QuestionnaireSubmit`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionnaireSubmitProps {
    #[props(default = false)]
    pub disabled: bool,
    #[props(default = ButtonVariant::Default)]
    pub variant: ButtonVariant,
    #[props(default = ButtonSize::Default)]
    pub size: ButtonSize,
    #[props(default, into)]
    pub id: Option<String>,
    #[props(default, into)]
    pub class: Option<String>,
    #[props(default, into)]
    pub style: Option<String>,
    #[props(default)]
    pub on_click: Option<EventHandler<MouseEvent>>,
    #[props(default)]
    pub child: Option<Callback<Vec<Attribute>, Element>>,
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    #[props(default)]
    pub children: Option<Element>,
}

/// Submission button displayed on the final questionnaire item.
#[component]
pub fn QuestionnaireSubmit(props: QuestionnaireSubmitProps) -> Element {
    let merged_class = questionnaire_action_button_class(
        props.variant,
        props.size,
        QUESTIONNAIRE_SUBMIT_CLASS,
        props.class.as_deref(),
    );
    let attributes = merge_props(
        vec![
            Attribute::new("data-slot", "questionnaire-submit", None, false),
            Attribute::new("data-size", props.size.as_str(), None, false),
            Attribute::new("data-variant", props.variant.as_str(), None, false),
        ],
        props.attributes,
    );

    rsx! {
        shadcn_dioxus_primitives::questionnaire::Submit {
            disabled: props.disabled,
            id: props.id,
            class: merged_class,
            style: props.style,
            on_click: props.on_click,
            child: props.child,
            attributes: attributes,
            children: props.children,
        }
    }
}

pub use self::{
    Questionnaire as Root,
    QuestionnaireProps as RootProps,
    QuestionnaireProgress as Progress,
    QuestionnaireProgressProps as ProgressProps,
    QuestionnaireItem as Item,
    QuestionnaireItemProps as ItemProps,
    QuestionnaireTitle as Title,
    QuestionnaireTitleProps as TitleProps,
    QuestionnaireDescription as Description,
    QuestionnaireDescriptionProps as DescriptionProps,
    QuestionnaireChoices as Choices,
    QuestionnaireChoicesProps as ChoicesProps,
    QuestionnaireChoice as Choice,
    QuestionnaireChoiceProps as ChoiceProps,
    QuestionnaireChoiceDescription as ChoiceDescription,
    QuestionnaireChoiceDescriptionProps as ChoiceDescriptionProps,
    QuestionnaireInput as Input,
    QuestionnaireInputProps as InputProps,
    QuestionnaireError as Error,
    QuestionnaireErrorProps as ErrorProps,
    QuestionnaireActions as Actions,
    QuestionnaireActionsProps as ActionsProps,
    QuestionnairePrevious as Previous,
    QuestionnairePreviousProps as PreviousProps,
    QuestionnaireSkip as Skip,
    QuestionnaireSkipProps as SkipProps,
    QuestionnaireNext as Next,
    QuestionnaireNextProps as NextProps,
    QuestionnaireSubmit as Submit,
    QuestionnaireSubmitProps as SubmitProps,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questionnaire_layout_and_blitz_fallback_classes_compose() {
        let root = questionnaire_class(Some("tracking-wide"));
        let root_tokens: Vec<&str> = root.split_whitespace().collect();
        assert!(root_tokens.contains(&"flex"));
        assert!(root_tokens.contains(&"w-full"));
        assert!(root_tokens.contains(&"tracking-wide"));

        let progress = questionnaire_progress_class(Some("tracking-wide"));
        let progress_tokens: Vec<&str> = progress.split_whitespace().collect();
        assert!(progress_tokens.contains(&"min-h-4"));
        assert!(progress_tokens.contains(&"tabular-nums"));
        assert!(progress_tokens.contains(&"tracking-wide"));

        let item = questionnaire_item_class(Some("tracking-wide"));
        let item_tokens: Vec<&str> = item.split_whitespace().collect();
        assert!(item_tokens.contains(&"min-w-0"));
        assert!(item_tokens.contains(&"outline-none"));
        assert!(item_tokens.contains(&"tracking-wide"));

        let shortcut_tokens: Vec<&str> = QUESTIONNAIRE_CHOICE_SHORTCUT_CLASS
            .split_whitespace()
            .collect();
        assert!(shortcut_tokens.contains(&"ms-auto"));
        assert!(shortcut_tokens.contains(&"translate-y-0.5"));

        let indicator_tokens: Vec<&str> = QUESTIONNAIRE_CHOICE_INDICATOR_CLASS
            .split_whitespace()
            .collect();
        assert!(indicator_tokens.contains(&"translate-y-0.5"));
    }

    #[test]
    fn questionnaire_action_buttons_compose_button_variants() {
        let prev = questionnaire_action_button_class(
            ButtonVariant::Outline,
            ButtonSize::Default,
            QUESTIONNAIRE_PREVIOUS_CLASS,
            Some("tracking-wide"),
        );
        let prev_tokens: Vec<&str> = prev.split_whitespace().collect();
        assert!(prev_tokens.contains(&"inline-flex"));
        assert!(prev_tokens.contains(&"col-start-1"));
        assert!(prev_tokens.contains(&"justify-self-start"));
        assert!(prev_tokens.contains(&"tracking-wide"));

        let submit = questionnaire_action_button_class(
            ButtonVariant::Default,
            ButtonSize::Default,
            QUESTIONNAIRE_SUBMIT_CLASS,
            Some("tracking-wide"),
        );
        let submit_tokens: Vec<&str> = submit.split_whitespace().collect();
        assert!(submit_tokens.contains(&"inline-flex"));
        assert!(submit_tokens.contains(&"col-start-3"));
        assert!(submit_tokens.contains(&"justify-self-end"));
        assert!(submit_tokens.contains(&"tracking-wide"));
    }
}
