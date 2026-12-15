use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireItemDefinition, QuestionnaireSubmitData, ToastOptions,
};

fn checkpoint_label(name: &str) -> &'static str {
    match name {
        "scope" => "Change scope",
        "checks" => "Verification",
        "output" => "Final output",
        _ => "Checkpoint",
    }
}

fn first_choice(data: &QuestionnaireSubmitData, name: &str) -> String {
    data.values
        .get(name)
        .and_then(|a| a.choices.first().cloned())
        .unwrap_or_else(|| "None".to_string())
}

#[component]
pub fn QuestionnaireControlled() -> Element {
    let mut item = use_signal(|| "scope".to_string());

    let items = vec![
        QuestionnaireItemDefinition::new("scope").with_required(true),
        QuestionnaireItemDefinition::new("checks").with_required(true),
        QuestionnaireItemDefinition::new("output").with_required(true),
    ];

    let active_label = checkpoint_label(&item());

    rsx! {
        div { class: "relative mx-auto flex h-full w-full max-w-md flex-col",
            p {
                class: "absolute end-0 top-0 text-sm text-muted-foreground",
                role: "status",
                "Current checkpoint: {active_label}"
            }

            Questionnaire::Root {
                class: "mt-auto",
                item: item(),
                items: Some(items),
                on_item_change: move |next: String| item.set(next),
                on_submit: move |data: QuestionnaireSubmitData| {
                    let desc = format!(
                        "Scope: {} · Verification: {} · Output: {}",
                        first_choice(&data, "scope"),
                        first_choice(&data, "checks"),
                        first_choice(&data, "output"),
                    );
                    let _ = toast::show(
                        "Agent workflow configured",
                        Some(ToastOptions {
                            description: Some(desc),
                            ..Default::default()
                        }),
                    );
                },
                Questionnaire::Progress {}

                Questionnaire::Item { name: "scope", required: true,
                    Questionnaire::Title { "What may the agent change?" }
                    Questionnaire::Description {
                        "The host stores the active checkpoint while Questionnaire navigates."
                    }
                    Questionnaire::Choices {
                        Questionnaire::Choice { value: "component", "Only the target component" }
                        Questionnaire::Choice { value: "tests", "Component and related tests" }
                        Questionnaire::Choice { value: "feature", "The complete feature area" }
                    }
                    Questionnaire::Error {}
                }

                Questionnaire::Item { name: "checks", required: true,
                    Questionnaire::Title { "Which verification level should it use?" }
                    Questionnaire::Choices {
                        Questionnaire::Choice { value: "targeted", "Targeted tests" }
                        Questionnaire::Choice { value: "package", "Package tests and typecheck" }
                        Questionnaire::Choice { value: "full", "Full workspace verification" }
                    }
                    Questionnaire::Error {}
                }

                Questionnaire::Item { name: "output", required: true,
                    Questionnaire::Title { "What should the agent return when finished?" }
                    Questionnaire::Choices {
                        Questionnaire::Choice { value: "summary", "Concise summary" }
                        Questionnaire::Choice { value: "diff", "Summary with changed files" }
                        Questionnaire::Choice { value: "handoff", "Detailed implementation handoff" }
                    }
                    Questionnaire::Error {}
                }

                Questionnaire::Actions {
                    Questionnaire::Previous {}
                    Questionnaire::Next { "Next" }
                    Questionnaire::Submit { "Save workflow" }
                }
            }
        }
    }
}
