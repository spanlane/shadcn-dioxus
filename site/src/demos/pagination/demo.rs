use dioxus::prelude::*;
use shadcn_dioxus::{
    Pagination, PaginationContent, PaginationEllipsis, PaginationItem, PaginationLink,
    PaginationNext, PaginationPrevious,
};

#[component]
pub fn PaginationDemo() -> Element {
    let mut current = use_signal(|| 2usize);
    let page = current();

    rsx! {
        Pagination {
            PaginationContent {
                PaginationItem {
                    PaginationPrevious {
                        href: "#prev",
                        on_click: move |evt: MouseEvent| {
                            evt.prevent_default();
                            let prev = current().saturating_sub(1).max(1);
                            current.set(prev);
                        },
                    }
                }
                for n in 1..=3usize {
                    PaginationItem { key: "{n}",
                        PaginationLink {
                            href: "#page-{n}",
                            is_active: page == n,
                            on_click: move |evt: MouseEvent| {
                                evt.prevent_default();
                                current.set(n);
                            },
                            "{n}"
                        }
                    }
                }
                PaginationItem {
                    PaginationEllipsis {}
                }
                PaginationItem {
                    PaginationNext {
                        href: "#next",
                        on_click: move |evt: MouseEvent| {
                            evt.prevent_default();
                            let next = (current() + 1).min(3);
                            current.set(next);
                        },
                    }
                }
            }
        }
    }
}
