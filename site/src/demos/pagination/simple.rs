use dioxus::prelude::*;
use shadcn_dioxus::Pagination;

#[component]
pub fn PaginationSimple() -> Element {
    let mut current = use_signal(|| 2usize);
    let page = current();

    rsx! {
        Pagination::Root {
            Pagination::Content {
                for n in 1..=5usize {
                    Pagination::Item { key: "{n}",
                        Pagination::Link {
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
