use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices,
    QuestionnaireDescription, QuestionnaireError, QuestionnaireItem, QuestionnaireItemDefinition,
    QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress, QuestionnaireSubmit,
    QuestionnaireSubmitData, QuestionnaireTitle, ToastOptions,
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
        Questionnaire {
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
            QuestionnaireProgress {}

            QuestionnaireItem { class: ITEM_CLASS, name: "task", required: true,
                QuestionnaireTitle { "What should the agent do?" }
                QuestionnaireDescription { "Choose the task for this run." }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "implement", "Implement the requested change" }
                    QuestionnaireChoice { value: "debug", "Debug the current behavior" }
                    QuestionnaireChoice { value: "review", "Review the implementation" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { class: ITEM_CLASS, name: "review", required: true,
                QuestionnaireTitle { "How should the work be reviewed?" }
                QuestionnaireDescription { "Select the verification depth." }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "targeted", "Targeted checks" }
                    QuestionnaireChoice { value: "complete", "Complete test suite" }
                    QuestionnaireChoice { value: "manual", "Tests and manual QA" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { class: ITEM_CLASS, name: "delivery", required: true,
                QuestionnaireTitle { "How should the result be delivered?" }
                QuestionnaireDescription { "Choose the final handoff format." }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "summary", "Concise summary" }
                    QuestionnaireChoice { value: "diff", "Summary and changed files" }
                    QuestionnaireChoice { value: "handoff", "Detailed review handoff" }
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
