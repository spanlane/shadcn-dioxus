use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Card, CardAction, CardContent, CardFooter, CardHeader, Questionnaire, QuestionnaireActions,
    QuestionnaireChoice, QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireSubmit, QuestionnaireSubmitData, QuestionnaireTitle,
    ToastOptions, use_questionnaire,
};

#[component]
fn ValidationProgress() -> Element {
    let state = use_questionnaire().root_state();
    rsx! {
        QuestionnaireProgress { class: "min-w-0",
            "{state.current} / {state.total}"
        }
    }
}

#[component]
pub fn QuestionnaireValidation() -> Element {
    let mut item = use_signal(|| "detail".to_string());
    let mut detail_error = use_signal(|| None::<String>);

    let items = vec![
        QuestionnaireItemDefinition::new("detail").with_required(true),
        QuestionnaireItemDefinition::new("audience").with_required(true),
    ];

    rsx! {
        Questionnaire {
            class: "mx-auto max-w-md",
            item: item(),
            items: Some(items),
            on_item_change: move |next: String| item.set(next),
            on_submit: move |data: QuestionnaireSubmitData| {
                let detail = data
                    .values
                    .get("detail")
                    .and_then(|a| a.choices.first())
                    .map(String::as_str)
                    .unwrap_or("");
                let audience = data
                    .values
                    .get("audience")
                    .and_then(|a| a.choices.first())
                    .map(String::as_str)
                    .unwrap_or("");

                if audience == "public" && detail == "summary" {
                    detail_error.set(Some(
                        "Public answers need enough context. Choose a complete answer.".to_string(),
                    ));
                    item.set("detail".to_string());
                    return;
                }

                detail_error.set(None);
                let _ = toast::show(
                    "Agent response configured",
                    Some(ToastOptions {
                        description: Some(format!("Detail: {detail} · Audience: {audience}")),
                        ..Default::default()
                    }),
                );
            },
            Card { class: "w-full", has_footer: true,
                QuestionnaireItem {
                    name: "detail",
                    required: true,
                    invalid: detail_error().is_some(),
                    CardHeader { has_action: true, has_description: true,
                        QuestionnaireTitle { "How much detail should the answer include?" }
                        QuestionnaireDescription { "Choose the response depth." }
                        CardAction { ValidationProgress {} }
                    }
                    CardContent {
                        QuestionnaireChoices {
                            QuestionnaireChoice {
                                value: "summary",
                                on_change: move |_| detail_error.set(None),
                                "Concise summary"
                            }
                            QuestionnaireChoice {
                                value: "complete",
                                on_change: move |_| detail_error.set(None),
                                "Complete answer"
                            }
                        }
                        QuestionnaireError {
                            children: detail_error().map(|msg| rsx! { "{msg}" }),
                        }
                    }
                }

                QuestionnaireItem { name: "audience", required: true,
                    CardHeader { has_action: true, has_description: true,
                        QuestionnaireTitle { "Who will read the answer?" }
                        QuestionnaireDescription {
                            "Public answers require complete context."
                        }
                        CardAction { ValidationProgress {} }
                    }
                    CardContent {
                        QuestionnaireChoices {
                            QuestionnaireChoice { value: "team", "My team" }
                            QuestionnaireChoice { value: "public", "Public audience" }
                        }
                        QuestionnaireError {}
                    }
                }

                CardFooter {
                    QuestionnaireActions {
                        QuestionnairePrevious {}
                        QuestionnaireNext { "Next" }
                        QuestionnaireSubmit { "Validate answers" }
                    }
                }
            }
        }
    }
}
