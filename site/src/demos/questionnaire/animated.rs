use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireItemDefinition, QuestionnaireSubmitData, ToastOptions,
};

const ITEM_CLASS: &str = "data-active:animate-in data-active:fade-in-0 data-active:slide-in-from-bottom-2 data-active:duration-300 motion-reduce:animate-none";

fn first_choice(data: &QuestionnaireSubmitData, name: &str) -> String {
    data.values
        .get(name)
        .and_then(|a| a.choices.first().cloned())
        .unwrap_or_else(|| "None".to_string())
}

#[component]
pub fn QuestionnaireAnimated() -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("task").with_required(true),
        QuestionnaireItemDefinition::new("review").with_required(true),
        QuestionnaireItemDefinition::new("delivery").with_required(true),
    ];

    rsx! {
        Questionnaire::Root {
            class: "mx-auto max-w-md",
            default_item: "task",
            items: Some(items),
            on_submit: move |data: QuestionnaireSubmitData| {
                let desc = format!(
                    "Task: {} · Review: {} · Delivery: {}",
                    first_choice(&data, "task"),
                    first_choice(&data, "review"),
                    first_choice(&data, "delivery"),
                );
                let _ = toast::show(
                    "Agent workflow saved",
                    Some(ToastOptions {
                        description: Some(desc),
                        ..Default::default()
                    }),
                );
            },
            Questionnaire::Progress {}

            Questionnaire::Item { class: ITEM_CLASS, name: "task", required: true,
                Questionnaire::Title { "What should the agent do?" }
                Questionnaire::Description { "Choose the task for this run." }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "implement", "Implement the requested change" }
                    Questionnaire::Choice { value: "debug", "Debug the current behavior" }
                    Questionnaire::Choice { value: "review", "Review the implementation" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { class: ITEM_CLASS, name: "review", required: true,
                Questionnaire::Title { "How should the work be reviewed?" }
                Questionnaire::Description { "Select the verification depth." }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "targeted", "Targeted checks" }
                    Questionnaire::Choice { value: "complete", "Complete test suite" }
                    Questionnaire::Choice { value: "manual", "Tests and manual QA" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { class: ITEM_CLASS, name: "delivery", required: true,
                Questionnaire::Title { "How should the result be delivered?" }
                Questionnaire::Description { "Choose the final handoff format." }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "summary", "Concise summary" }
                    Questionnaire::Choice { value: "diff", "Summary and changed files" }
                    Questionnaire::Choice { value: "handoff", "Detailed review handoff" }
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
