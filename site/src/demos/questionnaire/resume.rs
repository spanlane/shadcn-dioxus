use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Questionnaire, QuestionnaireActions, QuestionnaireChoice,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireSubmit, QuestionnaireSubmitData, QuestionnaireTitle,
    ToastOptions,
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
        Questionnaire {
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
            QuestionnaireProgress {}

            QuestionnaireItem { name: "change", required: true,
                QuestionnaireTitle { "What kind of migration is this?" }
                QuestionnaireDescription {
                    "This answer was saved during the previous session."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        value: "incremental",
                        default_checked: Some(true),
                        "Incremental migration"
                    }
                    QuestionnaireChoice { value: "cutover", "Single cutover" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { name: "verification", multiple: true, required: true,
                QuestionnaireTitle { "How should the migration be verified?" }
                QuestionnaireDescription {
                    "These checks were selected during the previous session."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice {
                        value: "tests",
                        default_checked: Some(true),
                        "Run migration tests"
                    }
                    QuestionnaireChoice {
                        value: "typecheck",
                        default_checked: Some(true),
                        "Run the typecheck"
                    }
                    QuestionnaireChoice { value: "manual", "Perform a manual smoke test" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { name: "notes",
                QuestionnaireTitle { "Anything else the agent should remember?" }
                QuestionnaireDescription { "This note was saved with the draft." }
                QuestionnaireInput {
                    "aria-label": "Saved migration note",
                    default_value: "Keep the existing public API stable.",
                }
            }

            QuestionnaireActions {
                Button { r#type: ButtonType::Reset, variant: ButtonVariant::Outline,
                    "Reset changes"
                }
                QuestionnairePrevious {}
                QuestionnaireNext { "Next" }
                QuestionnaireSubmit { "Update draft" }
            }
        }
    }
}
