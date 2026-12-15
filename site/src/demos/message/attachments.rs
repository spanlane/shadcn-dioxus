use dioxus::prelude::*;
use dioxus_icons::lucide::{Download, FileText};
use shadcn_dioxus::sonner::toast;
use shadcn_dioxus::{
    Attachment, AttachmentMediaVariant, AttachmentOrientation, Bubble, BubbleVariant, ButtonSize,
    ButtonType, ButtonVariant, Message, MessageAlign,
};

#[component]
pub fn MessageAttachments() -> Element {
    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-8 py-12",
            Message::Root { align: MessageAlign::End,
                Message::Content {
                    Attachment::Root {
                        orientation: AttachmentOrientation::Vertical,
                        has_media: true,
                        Attachment::Media { variant: AttachmentMediaVariant::Image,
                            img {
                                src: "https://images.unsplash.com/photo-1497366754035-f200968a6e72?w=900&auto=format&fit=crop&q=80",
                                alt: "Workspace",
                            }
                        }
                    }
                    Bubble::Root {
                        Bubble::Content {
                            "Here's the image. Can you add it to the PDF? Use it for the cover page."
                        }
                    }
                }
            }
            Message::Root {
                Message::Content {
                    Bubble::Root { variant: BubbleVariant::Muted,
                        Bubble::Content {
                            "Done. Here's the PDF with the image added as the cover page."
                        }
                    }
                    Attachment::Root { has_media: true, has_content: true,
                        Attachment::Media {
                            FileText { class: "size-4", "aria-hidden": "true" }
                        }
                        Attachment::Content {
                            Attachment::Title { "sales-dashboard.pdf" }
                            Attachment::Description { "PDF · 2.4 MB" }
                        }
                        Attachment::Actions {
                            Attachment::Action {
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
            Message::Root { align: MessageAlign::End,
                Message::Content {
                    Bubble::Root {
                        Bubble::Content { "Thanks. Looks good." }
                    }
                }
            }
        }
    }
}
