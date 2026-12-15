use dioxus::prelude::*;
use dioxus_icons::lucide::FileText;
use shadcn_dioxus::{Attachment, AttachmentSize};

#[component]
pub fn AttachmentSizes() -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-sm flex-col gap-3 py-12",
            Attachment::Root {
                size: AttachmentSize::Default,
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    FileText { class: "size-4", "aria-hidden": "true" }
                }
                Attachment::Content {
                    Attachment::Title { "Default attachment" }
                    Attachment::Description { "PDF · 2.4 MB" }
                }
            }
            Attachment::Root {
                size: AttachmentSize::Sm,
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    FileText { class: "size-4", "aria-hidden": "true" }
                }
                Attachment::Content {
                    Attachment::Title { "Small attachment" }
                    Attachment::Description { "PDF · 2.4 MB" }
                }
            }
            Attachment::Root {
                size: AttachmentSize::Xs,
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    FileText { class: "size-3.5", "aria-hidden": "true" }
                }
                Attachment::Content {
                    Attachment::Title { "Extra small attachment" }
                }
            }
        }
    }
}
