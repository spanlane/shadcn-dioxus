use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle,
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireItem,
    QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
    QuestionnaireShortcutMode, QuestionnaireSubmit, QuestionnaireSubmitData, QuestionnaireTitle,
    ToastOptions,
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
        Questionnaire {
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
            Card { has_footer: true,
                QuestionnaireItem {
                    name: "task",
                    required: true,
                    "aria-labelledby": "questionnaire-card-task-title",
                    CardHeader { has_action: true, has_description: true,
                        QuestionnaireTitle {
                            id: "questionnaire-card-task-title",
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    CardTitle { attributes: attrs,
                                        "What should the agent work on?"
                                    }
                                }
                            }),
                            ""
                        }
                        QuestionnaireDescription {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    CardDescription { attributes: attrs,
                                        "Choose the task that should be handled next."
                                    }
                                }
                            }),
                            ""
                        }
                        CardAction { QuestionnaireProgress {} }
                    }
                    CardContent {
                        QuestionnaireChoices {
                            QuestionnaireChoice { value: "fix", "Fix the failing tests" }
                            QuestionnaireChoice { value: "refactor", "Refactor the data layer" }
                            QuestionnaireChoice { value: "docs", "Update the integration guide" }
                        }
                        QuestionnaireError {}
                    }
                }

                QuestionnaireItem {
                    name: "output",
                    required: true,
                    "aria-labelledby": "questionnaire-card-output-title",
                    CardHeader { has_action: true, has_description: true,
                        QuestionnaireTitle {
                            id: "questionnaire-card-output-title",
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    CardTitle { attributes: attrs,
                                        "What should the final handoff include?"
                                    }
                                }
                            }),
                            ""
                        }
                        QuestionnaireDescription {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    CardDescription { attributes: attrs,
                                        "Pick the level of detail needed for review."
                                    }
                                }
                            }),
                            ""
                        }
                        CardAction { QuestionnaireProgress {} }
                    }
                    CardContent {
                        QuestionnaireChoices {
                            QuestionnaireChoice { value: "summary", "Summary only" }
                            QuestionnaireChoice { value: "files", "Summary and changed files" }
                            QuestionnaireChoice { value: "review", "Full review handoff" }
                        }
                        QuestionnaireError {}
                    }
                }

                CardFooter {
                    QuestionnaireActions { class: "w-full",
                        QuestionnairePrevious {}
                        QuestionnaireNext { "Next" }
                        QuestionnaireSubmit { "Create task" }
                    }
                }
            }
        }
    }
}
