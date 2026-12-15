use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireChoiceDefinition, QuestionnaireItemDefinition,
    QuestionnaireShortcutMode, QuestionnaireSubmitData, ToastOptions,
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
        Questionnaire::Root {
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
            Questionnaire::Item { name: "approach", required: true,
                Questionnaire::Title { "How should the agent approach this refactor?" }
                Questionnaire::Description {
                    "Choose a strategy or write a more specific instruction."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "incremental", "Make the smallest safe change" }
                    Questionnaire::Choice { value: "module", "Refactor one module at a time" }
                    Questionnaire::Choice { value: "rewrite", "Replace the implementation completely" }
                    Questionnaire::Input {
                        "aria-label": "Another refactoring approach",
                        placeholder: "Describe another approach...",
                    }
                }
                Questionnaire::Error {}
            }
            Questionnaire::Actions {
                Questionnaire::Submit { "Use this approach" }
            }
        }
    }
}
