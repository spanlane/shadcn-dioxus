use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    NativeSelect, Questionnaire, QuestionnaireChoiceDefinition, QuestionnaireItemDefinition,
    QuestionnaireShortcutMode, QuestionnaireSubmitData, ToastOptions,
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
            NativeSelect::Root {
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
                NativeSelect::Option { value: "none", "No shortcuts" }
                NativeSelect::Option { value: "letters", "Letters" }
                NativeSelect::Option { value: "numbers", "Numbers" }
            }

            Questionnaire::Root {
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
                Questionnaire::Item { name: "action", required: true,
                    Questionnaire::Title { "What should the agent do next?" }
                    Questionnaire::Description {
                        "Use the displayed shortcut or navigate with the keyboard."
                    }
                    Questionnaire::Choices {
                        Questionnaire::Choice { value: "inspect", "Inspect the implementation" }
                        Questionnaire::Choice { value: "tests", "Run the relevant tests" }
                        Questionnaire::Choice { value: "patch", "Prepare the patch" }
                    }
                    Questionnaire::Error {}
                }
                Questionnaire::Actions {
                    Questionnaire::Submit { "Confirm action" }
                }
            }
        }
    }
}
