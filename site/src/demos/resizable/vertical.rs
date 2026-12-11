use dioxus::prelude::*;
use shadcn_dioxus::{
    ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
};

#[component]
pub fn ResizableVertical() -> Element {
    rsx! {
        ResizablePanelGroup {
            orientation: ResizableOrientation::Vertical,
            class: "h-[200px] max-w-sm rounded-lg border",
            ResizablePanel { default_size: 25.0,
                div { class: "flex h-full items-center justify-center p-6",
                    span { class: "font-semibold", "Header" }
                }
            }
            ResizableHandle {}
            ResizablePanel { default_size: 75.0,
                div { class: "flex h-full items-center justify-center p-6",
                    span { class: "font-semibold", "Content" }
                }
            }
        }
    }
}
