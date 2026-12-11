use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    ButtonVariant, Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices,
    QuestionnaireDescription, QuestionnaireError, QuestionnaireItem, QuestionnaireItemDefinition,
    QuestionnaireItemStatus, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
    QuestionnaireSubmit, QuestionnaireSubmitData, QuestionnaireTitle, ToastOptions,
};

fn first_choice(data: &QuestionnaireSubmitData, name: &str) -> String {
    data.values
        .get(name)
        .and_then(|a| a.choices.first().cloned())
        .unwrap_or_else(|| "None".to_string())
}

#[component]
pub fn QuestionnaireNavigationState() -> Element {
    let mut item = use_signal(|| "permission".to_string());
    let mut permission_status = use_signal(|| QuestionnaireItemStatus::Unanswered);
    let mut verification_status = use_signal(|| QuestionnaireItemStatus::Unanswered);

    let items = vec![
        QuestionnaireItemDefinition::new("permission").with_required(true),
        QuestionnaireItemDefinition::new("verification").with_required(true),
    ];

    let active_status = if item() == "permission" {
        permission_status()
    } else {
        verification_status()
    };
    let unanswered = active_status == QuestionnaireItemStatus::Unanswered;

    rsx! {
        Questionnaire {
            class: "mx-auto max-w-md",
            item: item(),
            items: Some(items),
            on_item_change: move |next: String| item.set(next),
            on_submit: move |data: QuestionnaireSubmitData| {
                let desc = format!(
                    "Permission: {} · Verification: {}",
                    first_choice(&data, "permission"),
                    first_choice(&data, "verification"),
                );
                let _ = toast::show(
                    "Permissions saved",
                    Some(ToastOptions {
                        description: Some(desc),
                        ..Default::default()
                    }),
                );
            },
            QuestionnaireProgress {}

            QuestionnaireItem {
                name: "permission",
                required: true,
                on_status_change: move |status| permission_status.set(status),
                QuestionnaireTitle { "What may the agent modify?" }
                QuestionnaireDescription {
                    "Next is intentionally disabled until an answer is selected."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "files", "Project files" }
                    QuestionnaireChoice { value: "tests", "Project files and tests" }
                    QuestionnaireChoice {
                        value: "config",
                        "Files, tests, and configuration"
                    }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem {
                name: "verification",
                required: true,
                on_status_change: move |status| verification_status.set(status),
                QuestionnaireTitle { "What must pass before completion?" }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "tests", "Tests" }
                    QuestionnaireChoice { value: "types", "Tests and types" }
                    QuestionnaireChoice { value: "all", "Tests, types, and visual QA" }
                }
                QuestionnaireError {}
            }

            QuestionnaireActions {
                QuestionnairePrevious {}
                QuestionnaireNext {
                    class: "data-[status=unanswered]:opacity-50",
                    disabled: unanswered,
                    variant: ButtonVariant::Secondary,
                    "Next"
                }
                QuestionnaireSubmit { disabled: unanswered, "Save permissions" }
            }
        }
    }
}
