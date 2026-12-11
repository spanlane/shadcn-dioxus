use dioxus::prelude::*;
use dioxus_icons::lucide::FileText;
use shadcn_dioxus::{
    Attachment, AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentSize,
    AttachmentTitle,
};

#[component]
pub fn AttachmentSizes() -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-sm flex-col gap-3 py-12",
            Attachment {
                size: AttachmentSize::Default,
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    FileText { class: "size-4", "aria-hidden": "true" }
                }
                AttachmentContent {
                    AttachmentTitle { "Default attachment" }
                    AttachmentDescription { "PDF · 2.4 MB" }
                }
            }
            Attachment {
                size: AttachmentSize::Sm,
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    FileText { class: "size-4", "aria-hidden": "true" }
                }
                AttachmentContent {
                    AttachmentTitle { "Small attachment" }
                    AttachmentDescription { "PDF · 2.4 MB" }
                }
            }
            Attachment {
                size: AttachmentSize::Xs,
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    FileText { class: "size-3.5", "aria-hidden": "true" }
                }
                AttachmentContent {
                    AttachmentTitle { "Extra small attachment" }
                }
            }
        }
    }
}
