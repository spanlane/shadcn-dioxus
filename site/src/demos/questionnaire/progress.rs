use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireItemDefinition, QuestionnaireSubmitData, ToastOptions,
    use_questionnaire,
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
        Questionnaire::Progress { class: "w-full",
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
        Questionnaire::Root {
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

            Questionnaire::Item { name: "scope", required: true,
                Questionnaire::Title { "How large is the change?" }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "small", "Small patch" }
                    Questionnaire::Choice { value: "medium", "Feature-sized change" }
                    Questionnaire::Choice { value: "large", "Cross-package change" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { name: "strategy", required: true,
                Questionnaire::Title { "How should commits be organized?" }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "single", "Single commit" }
                    Questionnaire::Choice { value: "logical", "Logical commits" }
                    Questionnaire::Choice { value: "squash", "Squash before review" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { name: "tests", required: true,
                Questionnaire::Title { "Which tests should run?" }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "targeted", "Targeted tests" }
                    Questionnaire::Choice { value: "package", "Package suite" }
                    Questionnaire::Choice { value: "workspace", "Full workspace" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { name: "delivery", required: true,
                Questionnaire::Title { "How should the work be delivered?" }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "patch", "Patch only" }
                    Questionnaire::Choice { value: "commit", "Committed locally" }
                    Questionnaire::Choice { value: "branch", "Push a review branch" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Actions {
                Questionnaire::Previous {}
                Questionnaire::Next { "Next" }
                Questionnaire::Submit { "Finish plan" }
            }
        }
    }
}
