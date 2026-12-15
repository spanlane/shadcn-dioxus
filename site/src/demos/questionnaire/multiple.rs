use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireChoiceDefinition, QuestionnaireItemDefinition,
    QuestionnaireShortcutMode, QuestionnaireSubmitData, ToastOptions,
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
        Questionnaire::Root {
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
            Questionnaire::Item { name: "context", multiple: true, required: true,
                Questionnaire::Title { "What context should the agent inspect?" }
                Questionnaire::Description {
                    "Select every source that may affect the implementation."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "source", "Relevant source files" }
                    Questionnaire::Choice { value: "tests", "Existing tests" }
                    Questionnaire::Choice { value: "docs", "Architecture documentation" }
                    Questionnaire::Choice { value: "history", "Recent commit history" }
                }
                Questionnaire::Error {}
            }
            Questionnaire::Actions {
                Questionnaire::Submit { "Share context" }
            }
        }
    }
}
