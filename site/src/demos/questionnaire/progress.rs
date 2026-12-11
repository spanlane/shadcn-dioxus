use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices,
    QuestionnaireError, QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext,
    QuestionnairePrevious, QuestionnaireProgress, QuestionnaireSubmit, QuestionnaireSubmitData,
    QuestionnaireTitle, ToastOptions, use_questionnaire,
};

fn first_choice(data: &QuestionnaireSubmitData, name: &str) -> String {
    data.values
        .get(name)
        .and_then(|a| a.choices.first().cloned())
        .unwrap_or_else(|| "None".to_string())
}

#[component]
fn SegmentedProgress() -> Element {
    let state = use_questionnaire().root_state();

    rsx! {
        QuestionnaireProgress { class: "w-full",
            div { class: "mb-2 flex gap-1.5", "aria-hidden": "true",
                for index in 0..state.total {
                    span {
                        key: "{index}",
                        class: if index < state.current {
                            "h-1.5 flex-1 rounded-full bg-primary"
                        } else {
                            "h-1.5 flex-1 rounded-full bg-muted"
                        },
                    }
                }
            }
            span { "Checkpoint {state.current} of {state.total}" }
        }
    }
}

#[component]
pub fn QuestionnaireProgressExample() -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("scope").with_required(true),
        QuestionnaireItemDefinition::new("strategy").with_required(true),
        QuestionnaireItemDefinition::new("tests").with_required(true),
        QuestionnaireItemDefinition::new("delivery").with_required(true),
    ];

    rsx! {
        Questionnaire {
            class: "mx-auto max-w-md",
            default_item: "scope",
            items: Some(items),
            on_submit: move |data: QuestionnaireSubmitData| {
                let desc = format!(
                    "Scope: {} · Commits: {} · Tests: {} · Delivery: {}",
                    first_choice(&data, "scope"),
                    first_choice(&data, "strategy"),
                    first_choice(&data, "tests"),
                    first_choice(&data, "delivery"),
                );
                let _ = toast::show(
                    "Pull request plan ready",
                    Some(ToastOptions {
                        description: Some(desc),
                        ..Default::default()
                    }),
                );
            },
            SegmentedProgress {}

            QuestionnaireItem { name: "scope", required: true,
                QuestionnaireTitle { "How large is the change?" }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "small", "Small patch" }
                    QuestionnaireChoice { value: "medium", "Feature-sized change" }
                    QuestionnaireChoice { value: "large", "Cross-package change" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { name: "strategy", required: true,
                QuestionnaireTitle { "How should commits be organized?" }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "single", "Single commit" }
                    QuestionnaireChoice { value: "logical", "Logical commits" }
                    QuestionnaireChoice { value: "squash", "Squash before review" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { name: "tests", required: true,
                QuestionnaireTitle { "Which tests should run?" }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "targeted", "Targeted tests" }
                    QuestionnaireChoice { value: "package", "Package suite" }
                    QuestionnaireChoice { value: "workspace", "Full workspace" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { name: "delivery", required: true,
                QuestionnaireTitle { "How should the work be delivered?" }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "patch", "Patch only" }
                    QuestionnaireChoice { value: "commit", "Committed locally" }
                    QuestionnaireChoice { value: "branch", "Push a review branch" }
                }
                QuestionnaireError {}
            }

            QuestionnaireActions {
                QuestionnairePrevious {}
                QuestionnaireNext { "Next" }
                QuestionnaireSubmit { "Finish plan" }
            }
        }
    }
}
