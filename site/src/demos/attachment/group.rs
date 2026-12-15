use dioxus::prelude::*;
use dioxus_icons::lucide::{FileCode, FileText, Table, X};
use shadcn_dioxus::{Attachment, AttachmentMediaVariant};

#[component]
pub fn AttachmentGroupDemo() -> Element {
    rsx! {
        div { class: "mx-auto w-full max-w-sm py-12",
            Attachment::Group { class: "w-full",
                Attachment::Root { has_media: true, has_content: true, class: "w-64",
                    Attachment::Media {
                        FileText { class: "size-4", "aria-hidden": "true" }
                    }
                    Attachment::Content {
                        Attachment::Title { "briefing-notes.pdf" }
                        Attachment::Description { "PDF · 1.4 MB" }
                    }
                    Attachment::Actions {
                        Attachment::Action { "aria-label": "Remove briefing-notes.pdf",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
                Attachment::Root { has_media: true, has_content: true, class: "w-64",
                    Attachment::Media { variant: AttachmentMediaVariant::Image,
                        img {
                            src: "https://images.unsplash.com/photo-1497366754035-f200968a6e72?w=900&auto=format&fit=crop&q=80",
                            alt: "workspace.png",
                        }
                    }
                    Attachment::Content {
                        Attachment::Title { "workspace.png" }
                        Attachment::Description { "PNG · 820 KB" }
                    }
                    Attachment::Actions {
                        Attachment::Action { "aria-label": "Remove workspace.png",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
                Attachment::Root { has_media: true, has_content: true, class: "w-64",
                    Attachment::Media {
                        Table { class: "size-4", "aria-hidden": "true" }
                    }
                    Attachment::Content {
                        Attachment::Title { "customers.csv" }
                        Attachment::Description { "CSV · 18 KB" }
                    }
                    Attachment::Actions {
                        Attachment::Action { "aria-label": "Remove customers.csv",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
                Attachment::Root { has_media: true, has_content: true, class: "w-64",
                    Attachment::Media {
                        FileCode { class: "size-4", "aria-hidden": "true" }
                    }
                    Attachment::Content {
                        Attachment::Title { "renderer.rs" }
                        Attachment::Description { "Rust · 12 KB" }
                    }
                    Attachment::Actions {
                        Attachment::Action { "aria-label": "Remove renderer.rs",
                            X { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
            }
        }
    }
}
