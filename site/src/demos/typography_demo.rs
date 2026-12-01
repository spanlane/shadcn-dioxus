use dioxus::prelude::*;

#[component]
pub fn TypographyDemo() -> Element {
    rsx! {
        div {
            class: "w-full max-w-xl space-y-4",
            h1 {
                class: "scroll-m-20 text-3xl font-extrabold tracking-tight text-balance",
                "Taxing Laughter: The Joke Tax Chronicles"
            }
            p {
                class: "text-lg text-muted-foreground",
                "A modal dialog that interrupts the user with important content and expects a response."
            }
            h2 {
                class: "scroll-m-20 border-b pb-2 text-2xl font-semibold tracking-tight",
                "The People of the Kingdom"
            }
            p {
                class: "leading-7",
                "The king thought long and hard, and finally came up with a brilliant plan: he would tax the jokes in the kingdom using "
                code {
                    class: "relative rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold",
                    "shadcn-dioxus"
                }
                "."
            }
            blockquote {
                class: "border-l-2 pl-6 italic text-muted-foreground",
                "\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\""
            }
            h3 {
                class: "scroll-m-20 text-xl font-semibold tracking-tight",
                "The Joke Tax"
            }
            ul {
                class: "ml-6 list-disc [&>li]:mt-1.5 text-sm",
                li { "1st level of puns: 5 gold coins" }
                li { "2nd level of jokes: 10 gold coins" }
                li { "3rd level of one-liners: 20 gold coins" }
            }
            h4 {
                class: "scroll-m-20 text-lg font-semibold tracking-tight",
                "Scale Variants"
            }
            div {
                class: "space-y-1",
                div { class: "text-lg font-semibold", "Large text sample" }
                small { class: "block text-sm leading-none font-medium", "Small label text" }
                p { class: "text-sm text-muted-foreground", "Muted supporting description." }
            }
        }
    }
}
