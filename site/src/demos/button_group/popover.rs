use dioxus::prelude::*;
use dioxus_icons::lucide::{Bot, ChevronDown};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, Field, Popover, PopoverAlign, Textarea,
};

#[component]
pub fn ButtonGroupPopover() -> Element {
    rsx! {
        ButtonGroup::Root {
            Button { variant: ButtonVariant::Outline,
                Bot { "data-icon": "inline-start", "aria-hidden": "true" }
                "Copilot"
            }
            Popover::Root {
                Popover::Trigger {
                    child: Callback::new(|attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Icon,
                                "aria-label": "Open Popover",
                                attributes: attrs,
                                ChevronDown { "aria-hidden": "true" }
                            }
                        }
                    }),
                }
                Popover::Content {
                    align: PopoverAlign::End,
                    class: "rounded-xl text-sm",
                    Popover::Header {
                        Popover::Title { "Start a new task with Copilot" }
                        Popover::Description { "Describe your task in natural language." }
                    }
                    Field::Root {
                        Field::Label {
                            r#for: "button-group-task",
                            class: "sr-only",
                            "Task Description"
                        }
                        Textarea {
                            id: "button-group-task",
                            placeholder: "I need to...",
                            class: "resize-none",
                            rows: 3,
                        }
                        Field::Description {
                            "Copilot will open a pull request for review."
                        }
                    }
                }
            }
        }
    }
}
