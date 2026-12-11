use dioxus::prelude::*;
use shadcn_dioxus::icons::Info;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleContent, BubbleReactions, BubbleVariant, Button, ButtonSize,
    ButtonVariant, Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle,
    PopoverTrigger,
};

#[component]
pub fn BubblePopoverDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4 py-12",
            Bubble { align: BubbleAlign::End,
                BubbleContent { "Run the build script." }
            }
            Bubble { variant: BubbleVariant::Destructive,
                BubbleContent { "Failed to run the command." }
                BubbleReactions { interactive: true,
                    Popover {
                        PopoverTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::IconXs,
                                        "aria-label": "Show error details",
                                        class: "aria-expanded:text-destructive",
                                        attributes: attrs,
                                        Info { class: "size-3.5" }
                                    }
                                }
                            }),
                        }
                        PopoverContent {
                            PopoverHeader {
                                PopoverTitle { class: "text-sm", "Command failed with exit code 1" }
                                PopoverDescription { class: "text-sm",
                                    "ENOENT: no such file or directory, open Cargo.lock"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
