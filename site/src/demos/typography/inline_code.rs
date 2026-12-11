use dioxus::prelude::*;

#[component]
pub fn TypographyInlineCode() -> Element {
    rsx! {
        code {
            class: "relative rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold",
            "shadcn-dioxus"
        }
    }
}
