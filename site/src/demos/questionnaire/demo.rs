use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireChoiceDefinition, QuestionnaireItemDefinition,
    QuestionnaireShortcutMode, QuestionnaireSubmitData, ToastOptions,
};

fn format_answer(data: &QuestionnaireSubmitData, name: &str) -> String {
    match data.values.get(name) {
        Some(ans) if !ans.choices.is_empty() => ans.choices.join(", "),
        Some(ans) if !ans.input.is_empty() => ans.input.clone(),
        _ => "None".to_string(),
    }
}

#[component]
pub fn QuestionnaireDemo() -> Element {
    let items = vec![
        QuestionnaireItemDefinition::new("direction")
            .with_required(true)
            .with_has_input(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("tool-calls"),
                QuestionnaireChoiceDefinition::new("approvals"),
                QuestionnaireChoiceDefinition::new("handoffs"),
            ]),
        QuestionnaireItemDefinition::new("signals")
            .with_multiple(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("progress"),
                QuestionnaireChoiceDefinition::new("decisions"),
                QuestionnaireChoiceDefinition::new("risks"),
                QuestionnaireChoiceDefinition::new("next-step"),
            ]),
        QuestionnaireItemDefinition::new("timing")
            .with_required(true)
            .with_choices(vec![
                QuestionnaireChoiceDefinition::new("now"),
                QuestionnaireChoiceDefinition::new("next-cycle"),
                QuestionnaireChoiceDefinition::new("backlog"),
            ]),
    ];

    rsx! {
        Questionnaire::Root {
            class: "mx-auto max-w-md",
            default_item: "direction",
            items: Some(items),
            shortcuts: Some(QuestionnaireShortcutMode::Letters),
            on_submit: move |data: QuestionnaireSubmitData| {
                let desc = format!(
                    "Direction: {} · Progress signals: {} · Timing: {}",
                    format_answer(&data, "direction"),
                    format_answer(&data, "signals"),
                    format_answer(&data, "timing"),
                );
                let _ = toast::show(
                    "Agent plan saved",
                    Some(ToastOptions {
                        description: Some(desc),
                        ..Default::default()
                    }),
                );
            },
            Questionnaire::Progress {}

            Questionnaire::Item { name: "direction", required: true,
                Questionnaire::Title { "What should the agent build next?" }
                Questionnaire::Description {
                    "Choose a direction or describe another task."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "tool-calls",
                        span { class: "font-medium", "Tool call timeline" }
                        span { class: "text-muted-foreground",
                            "Show what the agent ran and what came back."
                        }
                    }
                    Questionnaire::Choice { value: "approvals",
                        span { class: "font-medium", "Approval checkpoints" }
                        span { class: "text-muted-foreground",
                            "Ask before sensitive or destructive actions."
                        }
                    }
                    Questionnaire::Choice { value: "handoffs",
                        span { class: "font-medium", "Sub-agent handoffs" }
                        span { class: "text-muted-foreground",
                            "Make delegated work and results easier to follow."
                        }
                    }
                    Questionnaire::Input {
                        "aria-label": "Another agent feature",
                        placeholder: "Describe another feature...",
                    }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { name: "signals", multiple: true,
                Questionnaire::Title { "What should every progress update include?" }
                Questionnaire::Description {
                    "Select all that apply, or skip this question."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "progress", "Progress" }
                    Questionnaire::Choice { value: "decisions", "Decisions" }
                    Questionnaire::Choice { value: "risks", "Risks" }
                    Questionnaire::Choice { value: "next-step", "Next step" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Item { name: "timing", required: true,
                Questionnaire::Title { "When should work begin?" }
                Questionnaire::Description {
                    "Choose when the agent should begin the work."
                }
                Questionnaire::Choices {
                    Questionnaire::Choice { value: "now", "Start now" }
                    Questionnaire::Choice { value: "next-cycle", "Next development cycle" }
                    Questionnaire::Choice { value: "backlog", "Add it to the backlog" }
                }
                Questionnaire::Error {}
            }

            Questionnaire::Actions {
                Questionnaire::Previous {}
                Questionnaire::Skip {}
                Questionnaire::Next { "Next" }
                Questionnaire::Submit { "Save plan" }
            }
        }
    }
}
