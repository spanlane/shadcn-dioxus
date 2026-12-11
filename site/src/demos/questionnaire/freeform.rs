use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireShortcutMode, QuestionnaireSubmit,
    QuestionnaireSubmitData, QuestionnaireTitle, ToastOptions,
};

#[component]
pub fn QuestionnaireFreeform() -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("approach")
            .with_required(true)
            .with_has_input(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("incremental"),
                QuestionnaireChoiceDefinition::new("module"),
                QuestionnaireChoiceDefinition::new("rewrite"),
            ]),
    ];

    rsx! {
        Questionnaire {
            class: "mx-auto max-w-md",
            items: Some(items),
            shortcuts: Some(QuestionnaireShortcutMode::Letters),
            on_submit: move |data: QuestionnaireSubmitData| {
                let approach = data
                    .values
                    .get("approach")
                    .map(|a| {
                        if !a.choices.is_empty() {
                            a.choices.join(", ")
                        } else if !a.input.is_empty() {
                            a.input.clone()
                        } else {
                            "None".to_string()
                        }
                    })
                    .unwrap_or_else(|| "None".to_string());
                let _ = toast::show(
                    "Approach selected",
                    Some(ToastOptions {
                        description: Some(format!("Approach: {approach}")),
                        ..Default::default()
                    }),
                );
            },
            QuestionnaireItem { name: "approach", required: true,
                QuestionnaireTitle { "How should the agent approach this refactor?" }
                QuestionnaireDescription {
                    "Choose a strategy or write a more specific instruction."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "incremental", "Make the smallest safe change" }
                    QuestionnaireChoice { value: "module", "Refactor one module at a time" }
                    QuestionnaireChoice { value: "rewrite", "Replace the implementation completely" }
                    QuestionnaireInput {
                        "aria-label": "Another refactoring approach",
                        placeholder: "Describe another approach...",
                    }
                }
                QuestionnaireError {}
            }
            QuestionnaireActions {
                QuestionnaireSubmit { "Use this approach" }
            }
        }
    }
}
