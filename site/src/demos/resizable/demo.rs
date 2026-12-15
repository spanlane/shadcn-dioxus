use dioxus::prelude::*;
use shadcn_dioxus::{Resizable, ResizableOrientation};

#[component]
pub fn ResizableDemo() -> Element {
    rsx! {
        Resizable::PanelGroup {
            orientation: ResizableOrientation::Horizontal,
            class: "max-w-sm rounded-lg border",
            Resizable::Panel { default_size: 50.0,
                div { class: "flex h-[200px] items-center justify-center p-6",
                    span { class: "font-semibold", "One" }
                }
            }
            Resizable::Handle { with_handle: true }
            Resizable::Panel { default_size: 50.0,
                Resizable::PanelGroup { orientation: ResizableOrientation::Vertical,
                    Resizable::Panel { default_size: 25.0,
                        div { class: "flex h-full items-center justify-center p-6",
                            span { class: "font-semibold", "Two" }
                        }
                    }
                    Resizable::Handle { with_handle: true }
                    Resizable::Panel { default_size: 75.0,
                        div { class: "flex h-full items-center justify-center p-6",
                            span { class: "font-semibold", "Three" }
                        }
                    }
                }
            }
        }
    }
}
