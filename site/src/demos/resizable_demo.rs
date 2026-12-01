use dioxus::prelude::*;
use shadcn_dioxus::{
    ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup,
};

#[component]
pub fn ResizableDemo() -> Element {
    rsx! {
        ResizablePanelGroup {
            orientation: ResizableOrientation::Horizontal,
            class: "min-h-[200px] max-w-md rounded-lg border md:min-w-[450px]",
            ResizablePanel {
                default_size: Some(50.0),
                div {
                    class: "flex h-[200px] items-center justify-center p-6",
                    span { class: "font-semibold", "One" }
                }
            }
            ResizableHandle { with_handle: true }
            ResizablePanel {
                default_size: Some(50.0),
                ResizablePanelGroup {
                    orientation: ResizableOrientation::Vertical,
                    ResizablePanel {
                        default_size: Some(25.0),
                        div {
                            class: "flex h-full items-center justify-center p-6",
                            span { class: "font-semibold", "Two" }
                        }
                    }
                    ResizableHandle { with_handle: true }
                    ResizablePanel {
                        default_size: Some(75.0),
                        div {
                            class: "flex h-full items-center justify-center p-6",
                            span { class: "font-semibold", "Three" }
                        }
                    }
                }
            }
        }
    }
}
