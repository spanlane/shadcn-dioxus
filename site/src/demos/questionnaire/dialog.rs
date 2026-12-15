use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Dialog, Questionnaire, QuestionnaireItemDefinition,
    QuestionnaireSubmitData, ToastOptions,
};

fn first_choice(data: &QuestionnaireSubmitData, name: &str) -> String {
    data.values
        .get(name)
        .and_then(|a| a.choices.first().cloned())
        .unwrap_or_else(|| "None".to_string())
}

#[component]
pub fn QuestionnaireDialog() -> Element {
    let mut open = use_signal(|| false);

    let items = vec![
        QuestionnaireItemDefinition::new("scope").with_required(true),
        QuestionnaireItemDefinition::new("tests").with_required(true),
    ];

    rsx! {
        Dialog::Root {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            Dialog::Trigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open clarification"
                        }
                    }
                }),
            }
            Dialog::Content {
                Questionnaire::Root {
                    default_item: "scope",
                    items: Some(items),
                    on_submit: move |data: QuestionnaireSubmitData| {
                        open.set(false);
                        let desc = format!(
                            "Scope: {} · Verification: {}",
                            first_choice(&data, "scope"),
                            first_choice(&data, "tests"),
                        );
                        let _ = toast::show(
                            "Clarification sent",
                            Some(ToastOptions {
                                description: Some(desc),
                                ..Default::default()
                            }),
                        );
                    },
                    Questionnaire::Item { name: "scope", required: true,
                        Dialog::Header {
                            Questionnaire::Progress {}
                            Questionnaire::Title {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        Dialog::Title { attributes: attrs,
                                            "Which files are in scope?"
                                        }
                                    }
                                }),
                                ""
                            }
                            Questionnaire::Description {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        Dialog::Description { attributes: attrs,
                                            "Choose how broadly the agent can update the workspace."
                                        }
                                    }
                                }),
                                ""
                            }
                        }
                        Questionnaire::Choices { class: "mt-4",
                            Questionnaire::Choice { value: "component", "Component only" }
                            Questionnaire::Choice { value: "feature", "Complete feature directory" }
                            Questionnaire::Choice {
                                value: "workspace",
                                "Any related workspace file"
                            }
                        }
                        Questionnaire::Error {}
                    }

                    Questionnaire::Item { name: "tests", required: true,
                        Dialog::Header {
                            Questionnaire::Progress {}
                            Questionnaire::Title {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        Dialog::Title { attributes: attrs,
                                            "How much verification is needed?"
                                        }
                                    }
                                }),
                                ""
                            }
                            Questionnaire::Description {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        Dialog::Description { attributes: attrs,
                                            "Choose the checks the agent should run before handoff."
                                        }
                                    }
                                }),
                                ""
                            }
                        }
                        Questionnaire::Choices { class: "mt-4",
                            Questionnaire::Choice { value: "targeted", "Targeted tests" }
                            Questionnaire::Choice { value: "package", "Package tests" }
                            Questionnaire::Choice { value: "full", "Full workspace verification" }
                        }
                        Questionnaire::Error {}
                    }

                    Dialog::Footer { class: "mt-4",
                        Dialog::Close {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        r#type: ButtonType::Button,
                                        variant: ButtonVariant::Outline,
                                        attributes: attrs,
                                        "Cancel"
                                    }
                                }
                            }),
                        }
                        Questionnaire::Actions {
                            Questionnaire::Previous {}
                            Questionnaire::Next { "Next" }
                            Questionnaire::Submit { "Send answer" }
                        }
                    }
                }
            }
        }
    }
}
