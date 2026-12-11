use dioxus::prelude::*;
use dioxus_icons::lucide::{FileCode, FileText, Table, X};
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentGroup, AttachmentMedia, AttachmentMediaVariant, AttachmentTitle,
};

#[component]
pub fn AttachmentGroupDemo() -> Element {
    rsx! {
        div { class: "mx-auto w-full max-w-sm py-12",
            AttachmentGroup { class: "w-full",
                Attachment { has_media: true, has_content: true, class: "w-64",
                    AttachmentMedia {
                        FileText { class: "size-4", "aria-hidden": "true" }
                    }
                    AttachmentContent {
                        AttachmentTitle { "briefing-notes.pdf" }
                        AttachmentDescription { "PDF · 1.4 MB" }
                    }
                    AttachmentActions {
                        AttachmentAction { "aria-label": "Remove briefing-notes.pdf",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
                Attachment { has_media: true, has_content: true, class: "w-64",
                    AttachmentMedia { variant: AttachmentMediaVariant::Image,
                        img {
                            src: "https://images.unsplash.com/photo-1497366754035-f200968a6e72?w=900&auto=format&fit=crop&q=80",
                            alt: "workspace.png",
                        }
                    }
                    AttachmentContent {
                        AttachmentTitle { "workspace.png" }
                        AttachmentDescription { "PNG · 820 KB" }
                    }
                    AttachmentActions {
                        AttachmentAction { "aria-label": "Remove workspace.png",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
                Attachment { has_media: true, has_content: true, class: "w-64",
                    AttachmentMedia {
                        Table { class: "size-4", "aria-hidden": "true" }
                    }
                    AttachmentContent {
                        AttachmentTitle { "customers.csv" }
                        AttachmentDescription { "CSV · 18 KB" }
                    }
                    AttachmentActions {
                        AttachmentAction { "aria-label": "Remove customers.csv",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
                Attachment { has_media: true, has_content: true, class: "w-64",
                    AttachmentMedia {
                        FileCode { class: "size-4", "aria-hidden": "true" }
                    }
                    AttachmentContent {
                        AttachmentTitle { "renderer.rs" }
                        AttachmentDescription { "Rust · 12 KB" }
                    }
                    AttachmentActions {
                        AttachmentAction { "aria-label": "Remove renderer.rs",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
            }
        }
    }
}
