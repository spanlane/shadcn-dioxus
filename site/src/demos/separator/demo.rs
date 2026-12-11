use dioxus::prelude::*;
use shadcn_dioxus::Separator;

#[component]
pub fn SeparatorDemo() -> Element {
    rsx! {
        div { class: "flex max-w-sm flex-col gap-4 text-sm",
            div { class: "flex flex-col gap-1.5",
                div { class: "leading-none font-medium", "shadcn-dioxus" }
                div { class: "text-muted-foreground",
                    "The foundation for your design system"
                }
            }
            Separator {}
            div {
                "A set of beautifully designed components that you can customize, extend, and build on."
            }
        }
    }
}
