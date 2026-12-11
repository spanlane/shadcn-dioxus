use dioxus::prelude::*;
use dioxus_icons::lucide::{FileCode, X};
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentGroup, AttachmentMedia, AttachmentMediaVariant, AttachmentOrientation,
    AttachmentState, AttachmentTitle, Spinner,
};

const IMAGES: &[(&str, &str, &str, &str)] = &[
    (
        "workspace.png",
        "PNG · 820 KB",
        "https://images.unsplash.com/photo-1497366754035-f200968a6e72?w=900&auto=format&fit=crop&q=80",
        "Workspace",
    ),
    (
        "desk-reference.jpg",
        "JPG · 1.1 MB",
        "https://images.unsplash.com/photo-1497215728101-856f4ea42174?w=900&auto=format&fit=crop&q=80",
        "Desk",
    ),
    (
        "office-reference.jpg",
        "JPG · 940 KB",
        "https://images.unsplash.com/photo-1497366811353-6870744d04b2?w=900&auto=format&fit=crop&q=80",
        "Office",
    ),
];

#[component]
pub fn AttachmentDemo() -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-sm flex-col gap-3 py-12",
            AttachmentGroup {
                for (name, meta, src, alt) in IMAGES {
                    Attachment {
                        key: "{name}",
                        orientation: AttachmentOrientation::Vertical,
                        has_media: true,
                        has_content: true,
                        AttachmentMedia { variant: AttachmentMediaVariant::Image,
                            img { src: *src, alt: *alt }
                        }
                        AttachmentContent {
                            AttachmentTitle { "{name}" }
                            AttachmentDescription { "{meta}" }
                        }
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
                    AttachmentTitle { "sales-dashboard.pdf" }
                    AttachmentDescription { "Uploading · 64%" }
                }
                AttachmentActions {
                    AttachmentAction { "aria-label": "Cancel upload",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment {
                has_media: true,
                has_content: true,
                class: "w-full",
                AttachmentMedia {
                    FileCode { class: "size-4", "aria-hidden": "true" }
                }
                AttachmentContent {
                    AttachmentTitle { "message-renderer.rs" }
                    AttachmentDescription { "Rust · 12 KB" }
                }
                AttachmentActions {
                    AttachmentAction { "aria-label": "Remove message-renderer.rs",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
        }
    }
}
