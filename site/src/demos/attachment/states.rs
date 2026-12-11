use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Clock, FileExclamationPoint, FileText, RefreshCw, X};
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentMedia, AttachmentState, AttachmentTitle, Spinner,
};

#[component]
pub fn AttachmentStates() -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-sm flex-col gap-2 py-12",
            Attachment {
                state: AttachmentState::Idle,
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    Clock { class: "size-4", "aria-hidden": "true" }
                }
                AttachmentContent {
                    AttachmentTitle { "selected-file.pdf" }
                    AttachmentDescription { "Ready to upload" }
                }
                AttachmentActions {
                    AttachmentAction { "aria-label": "Remove selected-file.pdf",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment {
                state: AttachmentState::Uploading,
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    Spinner {}
                }
                AttachmentContent {
                    AttachmentTitle { "design-system.zip" }
                    AttachmentDescription { "Uploading · 64%" }
                }
                AttachmentActions {
                    AttachmentAction { "aria-label": "Cancel upload",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment {
                state: AttachmentState::Processing,
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    FileText { class: "size-4", "aria-hidden": "true" }
                }
                AttachmentContent {
                    AttachmentTitle { "market-research.pdf" }
                    AttachmentDescription { "Processing document" }
                }
                AttachmentActions {
                    AttachmentAction { "aria-label": "Remove market-research.pdf",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment {
                state: AttachmentState::Error,
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    FileExclamationPoint { class: "size-4", "aria-hidden": "true" }
                }
                AttachmentContent {
                    AttachmentTitle { "financial-model.xlsx" }
                    AttachmentDescription { "Upload failed. Try again." }
                }
                AttachmentActions {
                    AttachmentAction { "aria-label": "Retry upload",
                        RefreshCw { class: "size-3.5", "aria-hidden": "true" }
                    }
                    AttachmentAction { "aria-label": "Remove financial-model.xlsx",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment {
                state: AttachmentState::Done,
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    Check { class: "size-4", "aria-hidden": "true" }
                }
                AttachmentContent {
                    AttachmentTitle { "uploaded-report.pdf" }
                    AttachmentDescription { "Uploaded · 1.8 MB" }
                }
                AttachmentActions {
                    AttachmentAction { "aria-label": "Remove uploaded-report.pdf",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
        }
    }
}
