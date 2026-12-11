use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowUpRight, FolderCode};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Empty, EmptyContent, EmptyDescription, EmptyHeader,
    EmptyMedia, EmptyMediaVariant, EmptyTitle,
};

#[component]
pub fn EmptyDemo() -> Element {
    rsx! {
        Empty {
            EmptyHeader {
                EmptyMedia {
                    variant: EmptyMediaVariant::Icon,
                    FolderCode { "aria-hidden": "true" }
                }
                EmptyTitle { "No Projects Yet" }
                EmptyDescription {
                    "You haven't created any projects yet. Get started by creating your first project."
                }
            }
            EmptyContent {
                class: "flex-row justify-center gap-2",
                Button { "Create Project" }
                Button { variant: ButtonVariant::Outline, "Import Project" }
            }
            Button {
                variant: ButtonVariant::Link,
                size: ButtonSize::Sm,
                class: "text-muted-foreground",
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        a {
                            href: "#",
                            ..attrs,
                            "Learn More"
                            ArrowUpRight { class: "size-4", "aria-hidden": "true" }
                        }
                    }
                }),
            }
        }
    }
}
