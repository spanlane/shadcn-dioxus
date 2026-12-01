use dioxus::prelude::*;
use shadcn_dioxus::PaginationRoot;

#[component]
pub fn PaginationDemo() -> Element {
    let mut current_page = use_signal(|| 2usize);

    rsx! {
        div {
            class: "flex flex-col items-center gap-3",
            PaginationRoot {
                count: 100,
                per_page: 10,
                sibling_count: 1,
                default_page: 2,
                on_page_change: move |next: usize| current_page.set(next),
            }
            p {
                class: "text-xs text-muted-foreground",
                "Page {current_page} of 10"
            }
        }
    }
}
