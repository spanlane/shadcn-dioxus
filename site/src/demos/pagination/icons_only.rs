use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight};
use shadcn_dioxus::{
    ButtonSize, Field, FieldOrientation, Pagination, Select, SelectAlign, SelectItemData,
};

#[component]
pub fn PaginationIconsOnly() -> Element {
    let items = vec![
        SelectItemData::new("10", "10", false),
        SelectItemData::new("25", "25", false),
        SelectItemData::new("50", "50", false),
        SelectItemData::new("100", "100", false),
    ];

    rsx! {
        div { class: "flex items-center justify-between gap-4",
            Field::Root { orientation: FieldOrientation::Horizontal, class: "w-fit",
                Field::Label { r#for: "select-rows-per-page", "Rows per page" }
                Select::Root { items: Some(items), default_value: "25",
                    Select::Trigger { class: "w-20", id: "select-rows-per-page",
                        Select::Value {}
                    }
                    Select::Content { align: SelectAlign::Start,
                        Select::Group {
                            Select::Item { value: "10", "10" }
                            Select::Item { value: "25", "25" }
                            Select::Item { value: "50", "50" }
                            Select::Item { value: "100", "100" }
                        }
                    }
                }
            }
            Pagination::Root { class: "mx-0 w-auto",
                Pagination::Content {
                    Pagination::Item {
                        Pagination::Previous {
                            href: "#prev-rows",
                            size: ButtonSize::Icon,
                            on_click: move |evt: MouseEvent| evt.prevent_default(),
                            ChevronLeft { class: "size-4 cn-rtl-flip", "aria-hidden": "true" }
                        }
                    }
                    Pagination::Item {
                        Pagination::Next {
                            href: "#next-rows",
                            size: ButtonSize::Icon,
                            on_click: move |evt: MouseEvent| evt.prevent_default(),
                            ChevronRight { class: "size-4 cn-rtl-flip", "aria-hidden": "true" }
                        }
                    }
                }
            }
        }
    }
}
