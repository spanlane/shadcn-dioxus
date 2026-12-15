use dioxus::prelude::*;
use shadcn_dioxus::icons::Info;
use shadcn_dioxus::{
    Bubble, BubbleAlign, BubbleVariant, Button, ButtonSize, ButtonVariant, Popover,
};

#[component]
pub fn BubblePopoverDemo() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-4 py-12",
            Bubble::Root { align: BubbleAlign::End,
                Bubble::Content { "Run the build script." }
            }
            Bubble::Root { variant: BubbleVariant::Destructive,
                Bubble::Content { "Failed to run the command." }
                Bubble::Reactions { interactive: true,
                    Popover::Root {
                        Popover::Trigger {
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
                        Popover::Content {
                            Popover::Header {
                                Popover::Title { class: "text-sm", "Command failed with exit code 1" }
                                Popover::Description { class: "text-sm",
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
