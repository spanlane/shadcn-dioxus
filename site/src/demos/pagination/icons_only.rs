use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight};
use shadcn_dioxus::{
    ButtonSize, Field, FieldLabel, FieldOrientation, Pagination, PaginationContent, PaginationItem,
    PaginationNext, PaginationPrevious, Select, SelectAlign, SelectContent, SelectGroup,
    SelectItem, SelectItemData, SelectTrigger, SelectValue,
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
            Field { orientation: FieldOrientation::Horizontal, class: "w-fit",
                FieldLabel { r#for: "select-rows-per-page", "Rows per page" }
                Select { items: Some(items), default_value: "25",
                    SelectTrigger { class: "w-20", id: "select-rows-per-page",
                        SelectValue {}
                    }
                    SelectContent { align: SelectAlign::Start,
                        SelectGroup {
                            SelectItem { value: "10", "10" }
                            SelectItem { value: "25", "25" }
                            SelectItem { value: "50", "50" }
                            SelectItem { value: "100", "100" }
                        }
                    }
                }
            }
            Pagination { class: "mx-0 w-auto",
                PaginationContent {
                    PaginationItem {
                        PaginationPrevious {
                            href: "#prev-rows",
                            size: ButtonSize::Icon,
                            on_click: move |evt: MouseEvent| evt.prevent_default(),
                            ChevronLeft { class: "size-4 cn-rtl-flip", "aria-hidden": "true" }
                        }
                    }
                    PaginationItem {
                        PaginationNext {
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
