use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Card, Questionnaire, QuestionnaireItemDefinition, QuestionnaireSubmitData, ToastOptions,
    use_questionnaire,
};

#[component]
fn ValidationProgress() -> Element {
    let state = use_questionnaire().root_state();
    rsx! {
        Questionnaire::Progress { class: "min-w-0",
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
        Questionnaire::Root {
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
            Card::Root { class: "w-full", has_footer: true,
                Questionnaire::Item {
                    name: "detail",
                    required: true,
                    invalid: detail_error().is_some(),
                    Card::Header { has_action: true, has_description: true,
                        Questionnaire::Title { "How much detail should the answer include?" }
                        Questionnaire::Description { "Choose the response depth." }
                        Card::Action { ValidationProgress {} }
                    }
                    Card::Content {
                        Questionnaire::Choices {
                            Questionnaire::Choice {
                                value: "summary",
                                on_change: move |_| detail_error.set(None),
                                "Concise summary"
                            }
                            Questionnaire::Choice {
                                value: "complete",
                                on_change: move |_| detail_error.set(None),
                                "Complete answer"
                            }
                        }
                        Questionnaire::Error {
                            children: detail_error().map(|msg| rsx! { "{msg}" }),
                        }
                    }
                }

                Questionnaire::Item { name: "audience", required: true,
                    Card::Header { has_action: true, has_description: true,
                        Questionnaire::Title { "Who will read the answer?" }
                        Questionnaire::Description {
                            "Public answers require complete context."
                        }
                        Card::Action { ValidationProgress {} }
                    }
                    Card::Content {
                        Questionnaire::Choices {
                            Questionnaire::Choice { value: "team", "My team" }
                            Questionnaire::Choice { value: "public", "Public audience" }
                        }
                        Questionnaire::Error {}
                    }
                }

                Card::Footer {
                    Questionnaire::Actions {
                        Questionnaire::Previous {}
                        Questionnaire::Next { "Next" }
                        Questionnaire::Submit { "Validate answers" }
                    }
                }
            }
        }
    }
}
