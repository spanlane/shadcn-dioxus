use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireItemDefinition, QuestionnaireItemStatus, QuestionnaireSubmitData,
    ToastOptions,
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
        Questionnaire::Root {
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
            Questionnaire::Progress {}

            Questionnaire::Item { name: "task", required: true,
                Questionnaire::Title { "What kind of change is this?" }
                Questionnaire::Description {
                    "Choose the category that best describes the work."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "feature", "New feature" }
                    Questionnaire::Choice { value: "fix", "Bug fix" }
                    Questionnaire::Choice { value: "refactor", "Refactor" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item {
                name: "constraints",
                on_status_change: move |status| constraint_status.set(status),
                Questionnaire::Title { "Are there any implementation constraints?" }
                Questionnaire::Description {
                    "Answer if needed, or intentionally skip this question."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "no-dependencies", "Do not add dependencies" }
                    Questionnaire::Choice { value: "no-migrations", "Do not change the database" }
                    Questionnaire::Choice { value: "preserve-api", "Preserve the public API" }
                    Questionnaire::Input {
                        "aria-label": "Another implementation constraint",
                        placeholder: "Describe another constraint...",
                    }
                }
            }

            Questionnaire::Item { name: "review", required: true,
                Questionnaire::Title { "How should the work be reviewed?" }
                Questionnaire::Description {
                    "Choose the checks the agent should complete before handoff."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "tests", "Run the test suite" }
                    Questionnaire::Choice { value: "diff", "Review the final diff" }
                    Questionnaire::Choice { value: "both", "Tests and diff review" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Actions {
                Questionnaire::Previous {}
                Questionnaire::Skip {}
                Questionnaire::Next { "Next" }
                Questionnaire::Submit { "Submit brief" }
            }
        }
    }
}
