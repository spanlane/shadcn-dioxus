use dioxus::prelude::*;
use dioxus_icons::lucide::{FileCode, X};
use shadcn_dioxus::{
    Attachment, AttachmentMediaVariant, AttachmentOrientation, AttachmentState, Spinner,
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
            Attachment::Group {
                for (name, meta, src, alt) in IMAGES {
                    Attachment::Root {
                        key: "{name}",
                        orientation: AttachmentOrientation::Vertical,
                        has_media: true,
                        has_content: true,
                        Attachment::Media { variant: AttachmentMediaVariant::Image,
                            img { src: *src, alt: *alt }
                        }
                        Attachment::Content {
                            Attachment::Title { "{name}" }
                            Attachment::Description { "{meta}" }
                        }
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
                    Attachment::Title { "sales-dashboard.pdf" }
                    Attachment::Description { "Uploading · 64%" }
                }
                Attachment::Actions {
                    Attachment::Action { "aria-label": "Cancel upload",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
            Attachment::Root {
                has_media: true,
                has_content: true,
                class: "w-full",
                Attachment::Media {
                    FileCode { class: "size-4", "aria-hidden": "true" }
                }
                Attachment::Content {
                    Attachment::Title { "message-renderer.rs" }
                    Attachment::Description { "Rust · 12 KB" }
                }
                Attachment::Actions {
                    Attachment::Action { "aria-label": "Remove message-renderer.rs",
                        X { class: "size-3.5", "aria-hidden": "true" }
                    }
                }
            }
        }
    }
}
