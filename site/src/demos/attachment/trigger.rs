use dioxus::prelude::*;
use dioxus_icons::lucide::{Copy, FileSearch, X};
use shadcn_dioxus::{Attachment, Dialog};

#[component]
pub fn AttachmentTriggerDemo() -> Element {
    rsx! {
        div { class: "mx-auto w-full max-w-sm py-12",
            Dialog::Root {
                Attachment::Root {
                    interactive: true,
                    has_media: true,
                    has_content: true,
                    class: "w-full",
                    Attachment::Media {
                        FileSearch { class: "size-4", "aria-hidden": "true" }
                    }
                    Attachment::Content {
                        Attachment::Title { "research-summary.pdf" }
                        Attachment::Description { "Open preview dialog" }
                    }
                    Attachment::Actions {
                        Attachment::Action { "aria-label": "Copy link",
                            Copy { class: "size-3.5", "aria-hidden": "true" }
                        }
                        Attachment::Action { "aria-label": "Remove research-summary.pdf",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                    Dialog::Trigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Attachment::Trigger {
                                    "aria-label": "Preview research-summary.pdf",
                                    attributes: attrs,
                                }
                            }
                        }),
                    }
                }
                Dialog::Content { class: "sm:max-w-md",
                    Dialog::Header {
                        Dialog::Title { "research-summary.pdf" }
                        Dialog::Description {
                            "The attachment trigger fills the card and opens the dialog, while the actions stay independently clickable above it."
                        }
                    }
                }
            }
        }
    }
}
