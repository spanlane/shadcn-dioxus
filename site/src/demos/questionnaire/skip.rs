use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices,
    QuestionnaireDescription, QuestionnaireError, QuestionnaireInput, QuestionnaireItem,
    QuestionnaireItemDefinition, QuestionnaireItemStatus, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireSkip, QuestionnaireSubmit, QuestionnaireSubmitData,
    QuestionnaireTitle, ToastOptions,
};

fn format_answer(data: &QuestionnaireSubmitData, name: &str) -> String {
    match data.values.get(name) {
        Some(ans) if ans.status == QuestionnaireItemStatus::Skipped => "Skipped".to_string(),
        Some(ans) if !ans.choices.is_empty() => ans.choices.join(", "),
        Some(ans) if !ans.input.is_empty() => ans.input.clone(),
        _ => "None".to_string(),
    }
}

#[component]
pub fn QuestionnaireSkipExample() -> Element {
    let mut constraint_status = use_signal(|| QuestionnaireItemStatus::Unanswered);

    let items = vec![
        QuestionnaireItemDefinition::new("task").with_required(true),
        QuestionnaireItemDefinition::new("constraints").with_has_input(true),
        QuestionnaireItemDefinition::new("review").with_required(true),
    ];

    rsx! {
        Questionnaire {
            class: "mx-auto max-w-md",
            default_item: "task",
            items: Some(items),
            on_submit: move |data: QuestionnaireSubmitData| {
                let constraints = if constraint_status() == QuestionnaireItemStatus::Skipped {
                    "Skipped".to_string()
                } else {
                    format_answer(&data, "constraints")
                };
                let desc = format!(
                    "Task: {} · Constraints: {} · Review: {}",
                    format_answer(&data, "task"),
                    constraints,
                    format_answer(&data, "review"),
                );
                let _ = toast::show(
                    "Agent brief submitted",
                    Some(ToastOptions {
                        description: Some(desc),
                        ..Default::default()
                    }),
                );
            },
            QuestionnaireProgress {}

            QuestionnaireItem { name: "task", required: true,
                QuestionnaireTitle { "What kind of change is this?" }
                QuestionnaireDescription {
                    "Choose the category that best describes the work."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "feature", "New feature" }
                    QuestionnaireChoice { value: "fix", "Bug fix" }
                    QuestionnaireChoice { value: "refactor", "Refactor" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem {
                name: "constraints",
                on_status_change: move |status| constraint_status.set(status),
                QuestionnaireTitle { "Are there any implementation constraints?" }
                QuestionnaireDescription {
                    "Answer if needed, or intentionally skip this question."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "no-dependencies", "Do not add dependencies" }
                    QuestionnaireChoice { value: "no-migrations", "Do not change the database" }
                    QuestionnaireChoice { value: "preserve-api", "Preserve the public API" }
                    QuestionnaireInput {
                        "aria-label": "Another implementation constraint",
                        placeholder: "Describe another constraint...",
                    }
                }
            }

            QuestionnaireItem { name: "review", required: true,
                QuestionnaireTitle { "How should the work be reviewed?" }
                QuestionnaireDescription {
                    "Choose the checks the agent should complete before handoff."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "tests", "Run the test suite" }
                    QuestionnaireChoice { value: "diff", "Review the final diff" }
                    QuestionnaireChoice { value: "both", "Tests and diff review" }
                }
                QuestionnaireError {}
            }

            QuestionnaireActions {
                QuestionnairePrevious {}
                QuestionnaireSkip {}
                QuestionnaireNext { "Next" }
                QuestionnaireSubmit { "Submit brief" }
            }
        }
    }
}
