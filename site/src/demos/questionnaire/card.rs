use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Card, Questionnaire, QuestionnaireChoiceDefinition, QuestionnaireItemDefinition,
    QuestionnaireShortcutMode, QuestionnaireSubmitData, ToastOptions,
};

fn first_choice(data: &QuestionnaireSubmitData, name: &str) -> String {
    data.values
        .get(name)
        .and_then(|a| a.choices.first().cloned())
        .unwrap_or_else(|| "None".to_string())
}

#[component]
pub fn QuestionnaireCard() -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("task")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("fix"),
                QuestionnaireChoiceDefinition::new("refactor"),
                QuestionnaireChoiceDefinition::new("docs"),
            ]),
        QuestionnaireItemDefinition::new("output")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("summary"),
                QuestionnaireChoiceDefinition::new("files"),
                QuestionnaireChoiceDefinition::new("review"),
            ]),
    ];

    rsx! {
        Questionnaire::Root {
            class: "mx-auto max-w-md",
            default_item: "task",
            items: Some(items),
            shortcuts: Some(QuestionnaireShortcutMode::Numbers),
            on_submit: move |data: QuestionnaireSubmitData| {
                let desc = format!(
                    "Task: {} · Handoff: {}",
                    first_choice(&data, "task"),
                    first_choice(&data, "output"),
                );
                let _ = toast::show(
                    "Agent task created",
                    Some(ToastOptions {
                        description: Some(desc),
                        ..Default::default()
                    }),
                );
            },
            Card::Root { has_footer: true,
                Questionnaire::Item {
                    name: "task",
                    required: true,
                    "aria-labelledby": "questionnaire-card-task-title",
                    Card::Header { has_action: true, has_description: true,
                        Questionnaire::Title {
                            id: "questionnaire-card-task-title",
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Card::Title { attributes: attrs,
                                        "What should the agent work on?"
                                    }
                                }
                            }),
                            ""
                        }
                        Questionnaire::Description {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Card::Description { attributes: attrs,
                                        "Choose the task that should be handled next."
                                    }
                                }
                            }),
                            ""
                        }
                        Card::Action { Questionnaire::Progress {} }
                    }
                    Card::Content {
                        Questionnaire::Choices {
                            Questionnaire::Choice { value: "fix", "Fix the failing tests" }
                            Questionnaire::Choice { value: "refactor", "Refactor the data layer" }
                            Questionnaire::Choice { value: "docs", "Update the integration guide" }
                        }
                        Questionnaire::Error {}
                    }
                }

                Questionnaire::Item {
                    name: "output",
                    required: true,
                    "aria-labelledby": "questionnaire-card-output-title",
                    Card::Header { has_action: true, has_description: true,
                        Questionnaire::Title {
                            id: "questionnaire-card-output-title",
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Card::Title { attributes: attrs,
                                        "What should the final handoff include?"
                                    }
                                }
                            }),
                            ""
                        }
                        Questionnaire::Description {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Card::Description { attributes: attrs,
                                        "Pick the level of detail needed for review."
                                    }
                                }
                            }),
                            ""
                        }
                        Card::Action { Questionnaire::Progress {} }
                    }
                    Card::Content {
                        Questionnaire::Choices {
                            Questionnaire::Choice { value: "summary", "Summary only" }
                            Questionnaire::Choice { value: "files", "Summary and changed files" }
                            Questionnaire::Choice { value: "review", "Full review handoff" }
                        }
                        Questionnaire::Error {}
                    }
                }

                Card::Footer {
                    Questionnaire::Actions { class: "w-full",
                        Questionnaire::Previous {}
                        Questionnaire::Next { "Next" }
                        Questionnaire::Submit { "Create task" }
                    }
                }
            }
        }
    }
}
