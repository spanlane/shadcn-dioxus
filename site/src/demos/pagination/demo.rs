use dioxus::prelude::*;
use shadcn_dioxus::Pagination;

#[component]
pub fn PaginationDemo() -> Element {
    let mut current = use_signal(|| 2usize);
    let page = current();

    rsx! {
        Pagination::Root {
            Pagination::Content {
                Pagination::Item {
                    Pagination::Previous {
                        href: "#prev",
                        on_click: move |evt: MouseEvent| {
                            evt.prevent_default();
                            let prev = current().saturating_sub(1).max(1);
                            current.set(prev);
                        },
                    }
                }
                for n in 1..=3usize {
                    Pagination::Item { key: "{n}",
                        Pagination::Link {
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
                Pagination::Item {
                    Pagination::Ellipsis {}
                }
                Pagination::Item {
                    Pagination::Next {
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
