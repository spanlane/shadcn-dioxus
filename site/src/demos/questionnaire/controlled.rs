use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices,
    QuestionnaireDescription, QuestionnaireError, QuestionnaireItem, QuestionnaireItemDefinition,
    QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress, QuestionnaireSubmit,
    QuestionnaireSubmitData, QuestionnaireTitle, ToastOptions,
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

            Questionnaire {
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
                QuestionnaireProgress {}

                QuestionnaireItem { name: "scope", required: true,
                    QuestionnaireTitle { "What may the agent change?" }
                    QuestionnaireDescription {
                        "The host stores the active checkpoint while Questionnaire navigates."
                    }
                    QuestionnaireChoices {
                        QuestionnaireChoice { value: "component", "Only the target component" }
                        QuestionnaireChoice { value: "tests", "Component and related tests" }
                        QuestionnaireChoice { value: "feature", "The complete feature area" }
                    }
                    QuestionnaireError {}
                }

                QuestionnaireItem { name: "checks", required: true,
                    QuestionnaireTitle { "Which verification level should it use?" }
                    QuestionnaireChoices {
                        QuestionnaireChoice { value: "targeted", "Targeted tests" }
                        QuestionnaireChoice { value: "package", "Package tests and typecheck" }
                        QuestionnaireChoice { value: "full", "Full workspace verification" }
                    }
                    QuestionnaireError {}
                }

                QuestionnaireItem { name: "output", required: true,
                    QuestionnaireTitle { "What should the agent return when finished?" }
                    QuestionnaireChoices {
                        QuestionnaireChoice { value: "summary", "Concise summary" }
                        QuestionnaireChoice { value: "diff", "Summary with changed files" }
                        QuestionnaireChoice { value: "handoff", "Detailed implementation handoff" }
                    }
                    QuestionnaireError {}
                }

                QuestionnaireActions {
                    QuestionnairePrevious {}
                    QuestionnaireNext { "Next" }
                    QuestionnaireSubmit { "Save workflow" }
                }
            }
        }
    }
}
