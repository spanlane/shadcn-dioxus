use dioxus::prelude::*;
use shadcn_dioxus::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceDescription,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
    QuestionnaireShortcutMode, QuestionnaireSkip, QuestionnaireSubmit, QuestionnaireSubmitData,
    QuestionnaireTitle,
};

#[component]
pub fn QuestionnaireDemo() -> Element {
    let mut submitted = use_signal(|| None::<QuestionnaireSubmitData>);

    rsx! {
        div {
            class: "flex w-full max-w-md flex-col gap-4",
            Questionnaire {
                class: "gap-4 rounded-lg border p-6",
                shortcuts: Some(QuestionnaireShortcutMode::Letters),
                on_submit: move |data: QuestionnaireSubmitData| submitted.set(Some(data)),
                QuestionnaireProgress {}
                QuestionnaireItem {
                    name: "target",
                    required: true,
                    QuestionnaireTitle { "Which Dioxus target are you shipping first?" }
                    QuestionnaireDescription {
                        "Pick an option below or press its letter shortcut."
                    }
                    QuestionnaireChoices {
                        class: "mt-3 gap-2",
                        QuestionnaireChoice {
                            value: "web",
                            "Web (WASM)"
                            QuestionnaireChoiceDescription {
                                "Static or interactive browser applications."
                            }
                        }
                        QuestionnaireChoice {
                            value: "desktop",
                            "Desktop (Native)"
                            QuestionnaireChoiceDescription {
                                "Cross-platform desktop shells with Blitz or WebView."
                            }
                        }
                        QuestionnaireChoice {
                            value: "mobile",
                            "Mobile"
                            QuestionnaireChoiceDescription {
                                "iOS and Android targets sharing Rust UI state."
                            }
                        }
                    }
                    QuestionnaireError {}
                }
                QuestionnaireItem {
                    name: "notes",
                    QuestionnaireTitle { "Any notes about your setup?" }
                    QuestionnaireDescription {
                        "Optional context about styling, routing, or deployment."
                    }
                    QuestionnaireInput {
                        class: "mt-3",
                        placeholder: "Optional notes...",
                    }
                    QuestionnaireError {}
                }
                QuestionnaireActions {
                    class: "mt-2 gap-2",
                    QuestionnairePrevious { "Back" }
                    QuestionnaireSkip { "Skip" }
                    QuestionnaireNext { "Next" }
                    QuestionnaireSubmit { "Submit" }
                }
            }
            if let Some(data) = submitted() {
                div {
                    class: "rounded-lg border bg-muted/40 p-4 text-sm",
                    div { class: "font-medium", "Submitted Answers" }
                    div {
                        class: "mt-2 flex flex-col gap-1 text-muted-foreground",
                        for (name, answer) in data.values.iter() {
                            div {
                                key: "{name}",
                                if !answer.choices.is_empty() {
                                    "{name}: {answer.choices.join(\", \")}"
                                } else if !answer.input.is_empty() {
                                    "{name}: {answer.input}"
                                } else {
                                    "{name}: ({answer.status.as_str()})"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
