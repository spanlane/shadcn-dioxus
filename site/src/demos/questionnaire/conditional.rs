use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireItemDefinition, QuestionnaireSubmitData, ToastOptions,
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
        Questionnaire::Root {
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
            Questionnaire::Progress {}

            Questionnaire::Item { name: "runtime", required: true,
                Questionnaire::Title { "Where should the agent run?" }
                Questionnaire::Description {
                    "Cloud runs add an environment question to this flow."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice {
                        value: "local",
                        checked: Some(runtime() == "local"),
                        on_change: move |checked| {
                            if checked {
                                runtime.set("local".to_string());
                            }
                        },
                        "Local workspace"
                    }
                    Questionnaire::Choice {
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
                Questionnaire::Error {}
            }

            Questionnaire::Item {
                name: "environment",
                disabled: env_disabled,
                required: true,
                Questionnaire::Title { "Which cloud environment should it use?" }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "preview", "Preview" }
                    Questionnaire::Choice { value: "staging", "Staging" }
                    Questionnaire::Choice { value: "isolated", "Isolated sandbox" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { name: "approval", required: true,
                Questionnaire::Title { "When should the agent request approval?" }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "writes", "Before writing files" }
                    Questionnaire::Choice { value: "commands", "Before running commands" }
                    Questionnaire::Choice { value: "sensitive", "Only for sensitive actions" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Actions {
                Questionnaire::Previous {}
                Questionnaire::Next { "Next" }
                Questionnaire::Submit { "Save execution plan" }
            }
        }
    }
}
