use dioxus::prelude::*;
use dioxus_icons::lucide::{Download, FileText};
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentMedia, AttachmentMediaVariant, AttachmentOrientation, AttachmentTitle, Bubble,
    BubbleContent, BubbleVariant, ButtonSize, ButtonType, ButtonVariant, Message, MessageAlign,
    MessageContent,
};

#[component]
pub fn MessageAttachments() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Message { align: MessageAlign::End,
                MessageContent {
                    Attachment {
                        orientation: AttachmentOrientation::Vertical,
                        has_media: true,
                        AttachmentMedia { variant: AttachmentMediaVariant::Image,
                            img {
                                src: "https://images.unsplash.com/photo-1497366754035-f200968a6e72?w=900&auto=format&fit=crop&q=80",
                                alt: "Workspace",
                            }
                        }
                    }
                    Bubble {
                        BubbleContent {
                            "Here's the image. Can you add it to the PDF? Use it for the cover page."
                        }
                    }
                }
            }
            Message {
                MessageContent {
                    Bubble { variant: BubbleVariant::Muted,
                        BubbleContent {
                            "Done. Here's the PDF with the image added as the cover page."
                        }
                    }
                    Attachment { has_media: true, has_content: true,
                        AttachmentMedia {
                            FileText { class: "size-4", "aria-hidden": "true" }
                        }
                        AttachmentContent {
                            AttachmentTitle { "sales-dashboard.pdf" }
                            AttachmentDescription { "PDF · 2.4 MB" }
                        }
                        AttachmentActions {
                            AttachmentAction {
                                r#type: ButtonType::Button,
                                title: "Download",
                                "aria-label": "Download",
                                size: ButtonSize::IconSm,
                                variant: ButtonVariant::Secondary,
                                on_click: move |_| {
                                    let _ = toast::message("Downloading sales-dashboard.pdf", None);
                                },
                                Download { class: "size-4", "aria-hidden": "true" }
                            }
                        }
                    }
                }
            }
            Message { align: MessageAlign::End,
                MessageContent {
                    Bubble {
                        BubbleContent { "Thanks. Looks good." }
                    }
                }
            }
        }
    }
}
