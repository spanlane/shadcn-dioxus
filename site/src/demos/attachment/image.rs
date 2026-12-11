use dioxus::prelude::*;
use dioxus_icons::lucide::X;
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentGroup, AttachmentMedia, AttachmentMediaVariant, AttachmentOrientation,
    AttachmentTitle, AttachmentTrigger,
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
pub fn AttachmentImage() -> Element {
    rsx! {
        div { class: "mx-auto w-full max-w-sm py-12",
            AttachmentGroup { class: "w-full",
                for &(name, meta, src, alt) in IMAGES {
                    Attachment {
                        key: "{name}",
                        orientation: AttachmentOrientation::Vertical,
                        interactive: true,
                        has_media: true,
                        has_content: true,
                        AttachmentMedia { variant: AttachmentMediaVariant::Image,
                            img { src, alt }
                        }
                        AttachmentContent {
                            AttachmentTitle { "{name}" }
                            AttachmentDescription { "{meta}" }
                        }
                        AttachmentActions {
                            AttachmentAction { "aria-label": "Remove {name}",
                                X { class: "size-3.5", "aria-hidden": "true" }
                            }
                        }
                        AttachmentTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    a {
                                        href: src,
                                        target: "_blank",
                                        rel: "noreferrer",
                                        "aria-label": "Open {name}",
                                        ..attrs,
                                    }
                                }
                            }),
                        }
                    }
                }
            }
        }
    }
}
