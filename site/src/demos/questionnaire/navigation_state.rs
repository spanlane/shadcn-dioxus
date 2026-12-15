use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    ButtonVariant, Questionnaire, QuestionnaireItemDefinition, QuestionnaireItemStatus,
    QuestionnaireSubmitData, ToastOptions,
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
        Questionnaire::Root {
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
            Questionnaire::Progress {}

            Questionnaire::Item {
                name: "permission",
                required: true,
                on_status_change: move |status| permission_status.set(status),
                Questionnaire::Title { "What may the agent modify?" }
                Questionnaire::Description {
                    "Next is intentionally disabled until an answer is selected."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "files", "Project files" }
                    Questionnaire::Choice { value: "tests", "Project files and tests" }
                    Questionnaire::Choice {
                        value: "config",
                        "Files, tests, and configuration"
                    }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item {
                name: "verification",
                required: true,
                on_status_change: move |status| verification_status.set(status),
                Questionnaire::Title { "What must pass before completion?" }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "tests", "Tests" }
                    Questionnaire::Choice { value: "types", "Tests and types" }
                    Questionnaire::Choice { value: "all", "Tests, types, and visual QA" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Actions {
                Questionnaire::Previous {}
                Questionnaire::Next {
                    class: "data-[status=unanswered]:opacity-50",
                    disabled: unanswered,
                    variant: ButtonVariant::Secondary,
                    "Next"
                }
                Questionnaire::Submit { disabled: unanswered, "Save permissions" }
            }
        }
    }
}
