use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Clock, FileExclamationPoint, FileText, RefreshCw, X};
use shadcn_dioxus::{Attachment, AttachmentState, Spinner};

#[component]
pub fn AttachmentStates() -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-sm flex-col gap-2 py-12",
            Attachment::Root {
                state: AttachmentState::Idle,
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    Clock { class: "size-4", "aria-hidden": "true" }
                }
                Attachment::Content {
                    Attachment::Title { "selected-file.pdf" }
                    Attachment::Description { "Ready to upload" }
                }
                Attachment::Actions {
                    Attachment::Action { "aria-label": "Remove selected-file.pdf",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment::Root {
                state: AttachmentState::Uploading,
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    Spinner {}
                }
                Attachment::Content {
                    Attachment::Title { "design-system.zip" }
                    Attachment::Description { "Uploading · 64%" }
                }
                Attachment::Actions {
                    Attachment::Action { "aria-label": "Cancel upload",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment::Root {
                state: AttachmentState::Processing,
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    FileText { class: "size-4", "aria-hidden": "true" }
                }
                Attachment::Content {
                    Attachment::Title { "market-research.pdf" }
                    Attachment::Description { "Processing document" }
                }
                Attachment::Actions {
                    Attachment::Action { "aria-label": "Remove market-research.pdf",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment::Root {
                state: AttachmentState::Error,
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    FileExclamationPoint { class: "size-4", "aria-hidden": "true" }
                }
                Attachment::Content {
                    Attachment::Title { "financial-model.xlsx" }
                    Attachment::Description { "Upload failed. Try again." }
                }
                Attachment::Actions {
                    Attachment::Action { "aria-label": "Retry upload",
                        RefreshCw { class: "size-3.5", "aria-hidden": "true" }
                    }
                    Attachment::Action { "aria-label": "Remove financial-model.xlsx",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment::Root {
                state: AttachmentState::Done,
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    Check { class: "size-4", "aria-hidden": "true" }
                }
                Attachment::Content {
                    Attachment::Title { "uploaded-report.pdf" }
                    Attachment::Description { "Uploaded · 1.8 MB" }
                }
                Attachment::Actions {
                    Attachment::Action { "aria-label": "Remove uploaded-report.pdf",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
        }
    }
}
