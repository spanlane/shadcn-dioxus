use dioxus::prelude::*;
use shadcn_dioxus::{
    ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
};

#[component]
pub fn ResizableHandleDemo() -> Element {
    rsx! {
        ResizablePanelGroup {
            orientation: ResizableOrientation::Horizontal,
            class: "h-[200px] max-w-md rounded-lg border md:min-w-[450px]",
            ResizablePanel { default_size: 25.0,
                div { class: "flex h-full items-center justify-center p-6",
                    span { class: "font-semibold", "Sidebar" }
                }
            }
            ResizableHandle { with_handle: true }
            ResizablePanel { default_size: 75.0,
                div { class: "flex h-full items-center justify-center p-6",
                    span { class: "font-semibold", "Content" }
                }
            }
        }
    }
}
