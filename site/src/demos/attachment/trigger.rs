use dioxus::prelude::*;
use dioxus_icons::lucide::{Copy, FileSearch, X};
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentMedia, AttachmentTitle, AttachmentTrigger, Dialog, DialogContent, DialogDescription,
    DialogHeader, DialogTitle, DialogTrigger,
};

#[component]
pub fn AttachmentTriggerDemo() -> Element {
    rsx! {
        div { class: "mx-auto w-full max-w-sm py-12",
            Dialog {
                Attachment {
                    interactive: true,
                    has_media: true,
                    has_content: true,
                    class: "w-full",
                    AttachmentMedia {
                        FileSearch { class: "size-4", "aria-hidden": "true" }
                    }
                    AttachmentContent {
                        AttachmentTitle { "research-summary.pdf" }
                        AttachmentDescription { "Open preview dialog" }
                    }
                    AttachmentActions {
                        AttachmentAction { "aria-label": "Copy link",
                            Copy { class: "size-3.5", "aria-hidden": "true" }
                        }
                        AttachmentAction { "aria-label": "Remove research-summary.pdf",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                    DialogTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                AttachmentTrigger {
                                    "aria-label": "Preview research-summary.pdf",
                                    attributes: attrs,
                                }
                            }
                        }),
                    }
                }
                DialogContent { class: "sm:max-w-md",
                    DialogHeader {
                        DialogTitle { "research-summary.pdf" }
                        DialogDescription {
                            "The attachment trigger fills the card and opens the dialog, while the actions stay independently clickable above it."
                        }
                    }
                }
            }
        }
    }
}
