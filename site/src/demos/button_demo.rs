use dioxus::prelude::*;
use shadcn_dioxus::Button;

#[component]
pub fn ButtonDemo() -> Element {
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-3",
            Button {
                "Button"
            }
            Button {
                class: "bg-secondary text-secondary-foreground hover:bg-secondary/80",
                "Secondary"
            }
            Button {
                class: "border border-input bg-background text-foreground shadow-none hover:bg-accent hover:text-accent-foreground",
                "Outline"
            }
        }
    }
}
