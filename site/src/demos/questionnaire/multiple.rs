use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireItem,
    QuestionnaireItemDefinition, QuestionnaireShortcutMode, QuestionnaireSubmit,
    QuestionnaireSubmitData, QuestionnaireTitle, ToastOptions,
};

#[component]
pub fn QuestionnaireMultiple() -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("context")
            .with_multiple(true)
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("source"),
                QuestionnaireChoiceDefinition::new("tests"),
                QuestionnaireChoiceDefinition::new("docs"),
                QuestionnaireChoiceDefinition::new("history"),
            ]),
    ];

    rsx! {
        Questionnaire {
            class: "mx-auto max-w-md",
            items: Some(items),
            shortcuts: Some(QuestionnaireShortcutMode::Letters),
            on_submit: move |data: QuestionnaireSubmitData| {
                let selected = data
                    .values
                    .get("context")
                    .filter(|a| !a.choices.is_empty())
                    .map(|a| a.choices.join(", "))
                    .unwrap_or_else(|| "None".to_string());
                let _ = toast::show(
                    "Context selected",
                    Some(ToastOptions {
                        description: Some(format!("Context: {selected}")),
                        ..Default::default()
                    }),
                );
            },
            QuestionnaireItem { name: "context", multiple: true, required: true,
                QuestionnaireTitle { "What context should the agent inspect?" }
                QuestionnaireDescription {
                    "Select every source that may affect the implementation."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "source", "Relevant source files" }
                    QuestionnaireChoice { value: "tests", "Existing tests" }
                    QuestionnaireChoice { value: "docs", "Architecture documentation" }
                    QuestionnaireChoice { value: "history", "Recent commit history" }
                }
                QuestionnaireError {}
            }
            QuestionnaireActions {
                QuestionnaireSubmit { "Share context" }
            }
        }
    }
}
