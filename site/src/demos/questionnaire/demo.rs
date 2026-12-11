use dioxus::prelude::*;
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDefinition,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireItemDefinition, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireShortcutMode, QuestionnaireSkip, QuestionnaireSubmit,
    QuestionnaireSubmitData, QuestionnaireTitle, ToastOptions,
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
        Questionnaire {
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
            QuestionnaireProgress {}

            QuestionnaireItem { name: "direction", required: true,
                QuestionnaireTitle { "What should the agent build next?" }
                QuestionnaireDescription {
                    "Choose a direction or describe another task."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "tool-calls",
                        span { class: "font-medium", "Tool call timeline" }
                        span { class: "text-muted-foreground",
                            "Show what the agent ran and what came back."
                        }
                    }
                    QuestionnaireChoice { value: "approvals",
                        span { class: "font-medium", "Approval checkpoints" }
                        span { class: "text-muted-foreground",
                            "Ask before sensitive or destructive actions."
                        }
                    }
                    QuestionnaireChoice { value: "handoffs",
                        span { class: "font-medium", "Sub-agent handoffs" }
                        span { class: "text-muted-foreground",
                            "Make delegated work and results easier to follow."
                        }
                    }
                    QuestionnaireInput {
                        "aria-label": "Another agent feature",
                        placeholder: "Describe another feature...",
                    }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { name: "signals", multiple: true,
                QuestionnaireTitle { "What should every progress update include?" }
                QuestionnaireDescription {
                    "Select all that apply, or skip this question."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "progress", "Progress" }
                    QuestionnaireChoice { value: "decisions", "Decisions" }
                    QuestionnaireChoice { value: "risks", "Risks" }
                    QuestionnaireChoice { value: "next-step", "Next step" }
                }
                QuestionnaireError {}
            }

            QuestionnaireItem { name: "timing", required: true,
                QuestionnaireTitle { "When should work begin?" }
                QuestionnaireDescription {
                    "Choose when the agent should begin the work."
                }
                QuestionnaireChoices {
                    QuestionnaireChoice { value: "now", "Start now" }
                    QuestionnaireChoice { value: "next-cycle", "Next development cycle" }
                    QuestionnaireChoice { value: "backlog", "Add it to the backlog" }
                }
                QuestionnaireError {}
            }

            QuestionnaireActions {
                QuestionnairePrevious {}
                QuestionnaireSkip {}
                QuestionnaireNext { "Next" }
                QuestionnaireSubmit { "Save plan" }
            }
        }
    }
}
