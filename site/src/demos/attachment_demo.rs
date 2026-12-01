use dioxus::prelude::*;
use shadcn_dioxus::icons::{Info, Loader2, TriangleAlert, X};
use shadcn_dioxus::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentGroup, AttachmentMedia, AttachmentMediaVariant, AttachmentSize, AttachmentState,
    AttachmentTitle, Button, ButtonSize, ButtonVariant,
};

#[component]
pub fn AttachmentDemo() -> Element {
    let mut show_report = use_signal(|| true);

    rsx! {
        div {
            class: "flex w-full max-w-lg flex-col gap-3",
            AttachmentGroup {
                class: "gap-2",
                if show_report() {
                    Attachment {
                        state: AttachmentState::Done,
                        size: AttachmentSize::Default,
                        has_content: true,
                        has_media: true,
                        AttachmentMedia {
                            variant: AttachmentMediaVariant::Icon,
                            Info {}
                        }
                        AttachmentContent {
                            AttachmentTitle { "quarterly-report.pdf" }
                            AttachmentDescription { "2.4 MB · Ready" }
                        }
                        AttachmentActions {
                            AttachmentAction {
                                "aria-label": "Remove quarterly-report.pdf",
                                on_press: move |_| show_report.set(false),
                                X {}
                            }
                        }
                    }
                }
                Attachment {
                    state: AttachmentState::Uploading,
                    size: AttachmentSize::Default,
                    has_content: true,
                    has_media: true,
                    AttachmentMedia {
                        variant: AttachmentMediaVariant::Icon,
                        Loader2 { class: "animate-spin" }
                    }
                    AttachmentContent {
                        AttachmentTitle { "design-tokens.json" }
                        AttachmentDescription { "Uploading · 64%" }
                    }
                }
                Attachment {
                    state: AttachmentState::Error,
                    size: AttachmentSize::Default,
                    has_content: true,
                    has_media: true,
                    AttachmentMedia {
                        variant: AttachmentMediaVariant::Icon,
                        TriangleAlert {}
                    }
                    AttachmentContent {
                        AttachmentTitle { "archive-2026.zip" }
                        AttachmentDescription { "File exceeds 25 MB limit" }
                    }
                }
            }
            if !show_report() {
                div {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        on_press: move |_| show_report.set(true),
                        "Restore removed attachment"
                    }
                }
            }
        }
    }
}
