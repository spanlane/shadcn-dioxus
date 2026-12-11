use dioxus::prelude::*;
use shadcn_dioxus::{Pagination, PaginationContent, PaginationItem, PaginationLink};

#[component]
pub fn PaginationSimple() -> Element {
    let mut current = use_signal(|| 2usize);
    let page = current();

    rsx! {
        Pagination {
            PaginationContent {
                for n in 1..=5usize {
                    PaginationItem { key: "{n}",
                        PaginationLink {
                            href: "#simple-{n}",
                            is_active: page == n,
                            on_click: move |evt: MouseEvent| {
                                evt.prevent_default();
                                current.set(n);
                            },
                            "{n}"
                        }
                    }
                }
            }
        }
    }
}
