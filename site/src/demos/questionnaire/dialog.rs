use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Button, ButtonType, ButtonVariant, Dialog, DialogClose, DialogContent, DialogDescription,
    DialogFooter, DialogHeader, DialogTitle, DialogTrigger, Questionnaire, QuestionnaireActions,
    QuestionnaireChoice, QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireSubmit, QuestionnaireSubmitData, QuestionnaireTitle,
    ToastOptions,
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
        Dialog {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            DialogTrigger {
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
            DialogContent {
                Questionnaire {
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
                    QuestionnaireItem { name: "scope", required: true,
                        DialogHeader {
                            QuestionnaireProgress {}
                            QuestionnaireTitle {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        DialogTitle { attributes: attrs,
                                            "Which files are in scope?"
                                        }
                                    }
                                }),
                                ""
                            }
                            QuestionnaireDescription {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        DialogDescription { attributes: attrs,
                                            "Choose how broadly the agent can update the workspace."
                                        }
                                    }
                                }),
                                ""
                            }
                        }
                        QuestionnaireChoices { class: "mt-4",
                            QuestionnaireChoice { value: "component", "Component only" }
                            QuestionnaireChoice { value: "feature", "Complete feature directory" }
                            QuestionnaireChoice {
                                value: "workspace",
                                "Any related workspace file"
                            }
                        }
                        QuestionnaireError {}
                    }

                    QuestionnaireItem { name: "tests", required: true,
                        DialogHeader {
                            QuestionnaireProgress {}
                            QuestionnaireTitle {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        DialogTitle { attributes: attrs,
                                            "How much verification is needed?"
                                        }
                                    }
                                }),
                                ""
                            }
                            QuestionnaireDescription {
                                child: Callback::new(move |attrs: Vec<Attribute>| {
                                    rsx! {
                                        DialogDescription { attributes: attrs,
                                            "Choose the checks the agent should run before handoff."
                                        }
                                    }
                                }),
                                ""
                            }
                        }
                        QuestionnaireChoices { class: "mt-4",
                            QuestionnaireChoice { value: "targeted", "Targeted tests" }
                            QuestionnaireChoice { value: "package", "Package tests" }
                            QuestionnaireChoice { value: "full", "Full workspace verification" }
                        }
                        QuestionnaireError {}
                    }

                    DialogFooter { class: "mt-4",
                        DialogClose {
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
                        QuestionnaireActions {
                            QuestionnairePrevious {}
                            QuestionnaireNext { "Next" }
                            QuestionnaireSubmit { "Send answer" }
                        }
                    }
                }
            }
        }
    }
}
