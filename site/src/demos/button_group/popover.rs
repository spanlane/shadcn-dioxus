use dioxus::prelude::*;
use dioxus_icons::lucide::{Bot, ChevronDown};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, Field, FieldDescription, FieldLabel, Popover,
    PopoverAlign, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger,
    Textarea,
};

#[component]
pub fn ButtonGroupPopover() -> Element {
    rsx! {
        ButtonGroup {
            Button { variant: ButtonVariant::Outline,
                Bot { "data-icon": "inline-start", "aria-hidden": "true" }
                "Copilot"
            }
            Popover {
                PopoverTrigger {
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
                PopoverContent {
                    align: PopoverAlign::End,
                    class: "rounded-xl text-sm",
                    PopoverHeader {
                        PopoverTitle { "Start a new task with Copilot" }
                        PopoverDescription { "Describe your task in natural language." }
                    }
                    Field {
                        FieldLabel {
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
                        FieldDescription {
                            "Copilot will open a pull request for review."
                        }
                    }
                }
            }
        }
    }
}
