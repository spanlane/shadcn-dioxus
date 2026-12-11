use dioxus::prelude::*;

/// Global site footer mirroring shadcn/ui v4 layout and slot-driven auto-hide rules.
#[component]
pub fn SiteFooter() -> Element {
    rsx! {
        footer {
            class: "group-has-[.docs-nav]/body:pb-20 group-has-[.section-soft]/body:bg-surface/40 group-has-[[data-slot=designer]]/body:hidden group-has-[[data-slot=docs]]/body:hidden group-has-[.docs-nav]/body:sm:pb-0 dark:bg-transparent dark:group-has-[.section-soft]/body:bg-surface/40 3xl:fixed:bg-transparent",
            div {
                class: "container-wrapper px-4 xl:px-6",
                div {
                    class: "flex h-(--footer-height) items-center justify-between",
                    div {
                        class: "w-full px-1 text-center text-xs leading-loose text-muted-foreground sm:text-sm",
                        "Built for Dioxus. Explore "
                        a {
                            href: "/llms.txt",
                            class: "font-medium underline underline-offset-4",
                            "LLMs"
                        }
                        ", "
                        a {
                            href: "/r/index.json",
                            class: "font-medium underline underline-offset-4",
                            "Registry"
                        }
                        ", and the source code on "
                        a {
                            href: "https://github.com/spanlane/shadcn-dioxus",
                            target: "_blank",
                            rel: "noreferrer",
                            class: "font-medium underline underline-offset-4",
                            "GitHub"
                        }
                        "."
                    }
                }
            }
        }
    }
}
