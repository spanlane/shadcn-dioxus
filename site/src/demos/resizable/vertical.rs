use dioxus::prelude::*;
use shadcn_dioxus::{Resizable, ResizableOrientation};

#[component]
pub fn ResizableVertical() -> Element {
    rsx! {
        Resizable::PanelGroup {
            orientation: ResizableOrientation::Vertical,
            class: "min-h-[200px] max-w-sm rounded-lg border",
            Resizable::Panel { default_size: 25.0,
                div { class: "flex h-full items-center justify-center p-6",
                    span { class: "font-semibold", "Header" }
                }
            }
            Resizable::Handle {}
            Resizable::Panel { default_size: 75.0,
                div { class: "flex h-full items-center justify-center p-6",
                    span { class: "font-semibold", "Content" }
                }
            }
        }
    }
}
