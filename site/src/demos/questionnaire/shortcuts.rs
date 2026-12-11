use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    NativeSelect, NativeSelectOption, Questionnaire, QuestionnaireActions, QuestionnaireChoice,
    QuestionnaireChoiceDefinition, QuestionnaireChoices, QuestionnaireDescription,
    QuestionnaireError, QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireShortcutMode,
    QuestionnaireSubmit, QuestionnaireSubmitData, QuestionnaireTitle, ToastOptions,
};

#[component]
pub fn QuestionnaireShortcuts() -> Element {
    let mut shortcuts = use_signal(|| Some(QuestionnaireShortcutMode::Letters));

    let items = vec![
        QuestionnaireItemDefinition::new("action")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("inspect"),
                QuestionnaireChoiceDefinition::new("tests"),
                QuestionnaireChoiceDefinition::new("patch"),
            ]),
    ];

    let mode_value = match shortcuts() {
        Some(QuestionnaireShortcutMode::Letters) => "letters",
        Some(QuestionnaireShortcutMode::Numbers) => "numbers",
        None => "none",
    };

    rsx! {
        div { class: "relative mx-auto flex h-full w-full max-w-md flex-col",
            NativeSelect {
                "aria-label": "Shortcut style",
                class: "absolute end-0 top-0",
                value: mode_value,
                onchange: move |evt: FormEvent| {
                    let next = match evt.value().as_str() {
                        "letters" => Some(QuestionnaireShortcutMode::Letters),
                        "numbers" => Some(QuestionnaireShortcutMode::Numbers),
                        _ => None,
                    };
                    shortcuts.set(next);
                },
                NativeSelectOption { value: "none", "No shortcuts" }
                NativeSelectOption { value: "letters", "Letters" }
                NativeSelectOption { value: "numbers", "Numbers" }
            }

            Questionnaire {
                class: "mt-auto",
                items: Some(items),
                shortcuts: shortcuts(),
                on_submit: move |data: QuestionnaireSubmitData| {
                    let action = data
                        .values
                        .get("action")
                        .and_then(|a| a.choices.first().cloned())
                        .unwrap_or_else(|| "None".to_string());
                    let mode_label = shortcuts().map(|m| m.as_str()).unwrap_or("none");
                    let _ = toast::show(
                        "Next action selected",
                        Some(ToastOptions {
                            description: Some(format!(
                                "Action: {action} · Shortcuts: {mode_label}"
                            )),
                            ..Default::default()
                        }),
                    );
                },
                QuestionnaireItem { name: "action", required: true,
                    QuestionnaireTitle { "What should the agent do next?" }
                    QuestionnaireDescription {
                        "Use the displayed shortcut or navigate with the keyboard."
                    }
                    QuestionnaireChoices {
                        QuestionnaireChoice { value: "inspect", "Inspect the implementation" }
                        QuestionnaireChoice { value: "tests", "Run the relevant tests" }
                        QuestionnaireChoice { value: "patch", "Prepare the patch" }
                    }
                    QuestionnaireError {}
                }
                QuestionnaireActions {
                    QuestionnaireSubmit { "Confirm action" }
                }
            }
        }
    }
}
