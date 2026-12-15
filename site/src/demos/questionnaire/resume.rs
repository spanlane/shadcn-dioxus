use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Questionnaire, QuestionnaireItemDefinition,
    QuestionnaireSubmitData, ToastOptions,
};

fn format_answer(data: &QuestionnaireSubmitData, name: &str) -> String {
    match data.values.get(name) {
        Some(ans) if !ans.choices.is_empty() => ans.choices.join(", "),
        Some(ans) if !ans.input.is_empty() => ans.input.clone(),
        _ => "None".to_string(),
    }
}

#[component]
pub fn QuestionnaireResume() -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("change").with_required(true),
        QuestionnaireItemDefinition::new("verification")
            .with_multiple(true)
            .with_required(true),
        QuestionnaireItemDefinition::new("notes").with_has_input(true),
    ];

    rsx! {
        Questionnaire::Root {
            class: "mx-auto max-w-md",
            default_item: "verification",
            items: Some(items),
            on_reset: move |_| {
                let _ = toast::show("Saved answers restored", None);
            },
            on_submit: move |data: QuestionnaireSubmitData| {
                let desc = format!(
                    "Migration: {} · Verification: {} · Notes: {}",
                    format_answer(&data, "change"),
                    format_answer(&data, "verification"),
                    format_answer(&data, "notes"),
                );
                let _ = toast::show(
                    "Draft updated",
                    Some(ToastOptions {
                        description: Some(desc),
                        ..Default::default()
                    }),
                );
            },
            Questionnaire::Progress {}

            Questionnaire::Item { name: "change", required: true,
                Questionnaire::Title { "What kind of migration is this?" }
                Questionnaire::Description {
                    "This answer was saved during the previous session."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice {
                        value: "incremental",
                        default_checked: Some(true),
                        "Incremental migration"
                    }
                    Questionnaire::Choice { value: "cutover", "Single cutover" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { name: "verification", multiple: true, required: true,
                Questionnaire::Title { "How should the migration be verified?" }
                Questionnaire::Description {
                    "These checks were selected during the previous session."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice {
                        value: "tests",
                        default_checked: Some(true),
                        "Run migration tests"
                    }
                    Questionnaire::Choice {
                        value: "typecheck",
                        default_checked: Some(true),
                        "Run the typecheck"
                    }
                    Questionnaire::Choice { value: "manual", "Perform a manual smoke test" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { name: "notes",
                Questionnaire::Title { "Anything else the agent should remember?" }
                Questionnaire::Description { "This note was saved with the draft." }
                Questionnaire::Input {
                    "aria-label": "Saved migration note",
                    default_value: "Keep the existing public API stable.",
                }
            }

            Questionnaire::Actions {
                Button { r#type: ButtonType::Reset, variant: ButtonVariant::Outline,
                    "Reset changes"
                }
                Questionnaire::Previous {}
                Questionnaire::Next { "Next" }
                Questionnaire::Submit { "Update draft" }
            }
        }
    }
}
