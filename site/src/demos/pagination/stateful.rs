use dioxus::prelude::*;
use shadcn_dioxus::Pagination;

#[component]
pub fn PaginationStateful() -> Element {
    let mut page = use_signal(|| 3usize);

    rsx! {
        div { class: "flex flex-col items-center gap-3",
            Pagination::StatefulRoot {
                count: 100,
                per_page: 10,
                sibling_count: 1,
                page: Some(page()),
                on_page_change: move |next| page.set(next),
            }
            p { class: "text-xs text-muted-foreground tabular-nums",
                "Page {page()} of 10"
            }
        }
    }
}
