use dioxus::prelude::*;
use shadcn_dioxus::icons::Search;
use shadcn_dioxus::{
    Button, ButtonVariant, Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia,
    EmptyMediaVariant, EmptyTitle,
};

#[component]
pub fn EmptyDemo() -> Element {
    rsx! {
        Empty {
            class: "max-w-md rounded-lg border border-dashed p-8",
            EmptyHeader {
                EmptyMedia {
                    variant: EmptyMediaVariant::Icon,
                    Search {}
                }
                EmptyTitle { "No projects found" }
                EmptyDescription {
                    "Get started by creating a new project or importing an existing repository."
                }
            }
            EmptyContent {
                div {
                    class: "flex flex-wrap items-center justify-center gap-2",
                    Button {
                        variant: ButtonVariant::Default,
                        "Create project"
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        "Import repo"
                    }
                }
            }
        }
    }
}
