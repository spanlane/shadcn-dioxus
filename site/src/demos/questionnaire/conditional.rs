use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices,
    QuestionnaireDescription, QuestionnaireError, QuestionnaireItem, QuestionnaireItemDefinition,
    QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress, QuestionnaireSubmit,
    QuestionnaireSubmitData, QuestionnaireTitle, ToastOptions,
};

fn first_choice(data: &QuestionnaireSubmitData, name: &str, fallback: &str) -> String {
    data.values
        .get(name)
        .and_then(|a| a.choices.first().cloned())
        .unwrap_or_else(|| fallback.to_string())
}

#[component]
pub fn QuestionnaireConditional() -> Element {
    let mut runtime = use_signal(|| "local".to_string());
    let env_disabled = runtime() != "cloud";

    let items = vec![
        QuestionnaireItemDefinition::new("runtime").with_required(true),
        QuestionnaireItemDefinition::new("environment")
            .with_disabled(env_disabled)
            .with_required(true),
        QuestionnaireItemDefinition::new("approval").with_required(true),
    ];

    rsx! {
        Questionnaire {
            class: "mx-auto max-w-md",
            default_item: "runtime",
            items: Some(items),
            on_submit: move |data: QuestionnaireSubmitData| {
                let desc = format!(
                    "Runtime: {} · Environment: {} · Approval: {}",
                    first_choice(&data, "runtime", "None"),
                    first_choice(&data, "environment", "Not applicable"),
                    first_choice(&data, "approval", "None"),
                );
                let _ = toast::show(
                    "Execution plan saved",
                    Some(ToastOptions {
                        description: Some(desc),
                        ..Default::default()
                    }),
                );
            },
            QuestionnaireProgress {}

            QuestionnaireItem { name: "runtime", required: true,
                QuestionnaireTitle { "Where should the agent run?" }
                QuestionnaireDescription {
                    "Cloud runs add an environment question to this flow."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        value: "local",
                        checked: Some(runtime() == "local"),
                        on_change: move |checked| {
                            if checked {
                                runtime.set("local".to_string());
                            }
                        },
                        "Local workspace"
                    }
                    QuestionnaireChoice {
                        value: "cloud",
                        checked: Some(runtime() == "cloud"),
                        on_change: move |checked| {
                            if checked {
                                runtime.set("cloud".to_string());
                            }
                        },
                        "Cloud workspace"
                    }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem {
                name: "environment",
                disabled: env_disabled,
                required: true,
                QuestionnaireTitle { "Which cloud environment should it use?" }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "preview", "Preview" }
                    QuestionnaireChoice { value: "staging", "Staging" }
                    QuestionnaireChoice { value: "isolated", "Isolated sandbox" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { name: "approval", required: true,
                QuestionnaireTitle { "When should the agent request approval?" }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "writes", "Before writing files" }
                    QuestionnaireChoice { value: "commands", "Before running commands" }
                    QuestionnaireChoice { value: "sensitive", "Only for sensitive actions" }
                }
                QuestionnaireError {}
            }

            QuestionnaireActions {
                QuestionnairePrevious {}
                QuestionnaireNext { "Next" }
                QuestionnaireSubmit { "Save execution plan" }
            }
        }
    }
}
