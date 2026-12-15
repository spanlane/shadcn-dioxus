use dioxus::prelude::*;
use dioxus_icons::lucide::Ellipsis;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign, DropdownMenuItemVariant,
    Table,
};

const PRODUCTS: &[(&str, &str)] = &[
    ("Wireless Mouse", "$29.99"),
    ("Mechanical Keyboard", "$129.99"),
    ("USB-C Hub", "$49.99"),
];

#[component]
pub fn TableActions() -> Element {
    rsx! {
        Table::Root {
            Table::Header {
                Table::Row {
                    Table::Head { "Product" }
                    Table::Head { "Price" }
                    Table::Head { class: "text-end", "Actions" }
                }
            }
            Table::Body {
                for (name, price) in PRODUCTS {
                    Table::Row {
                        key: "{name}",
                        Table::Cell { class: "font-medium", "{name}" }
                        Table::Cell { "{price}" }
                        Table::Cell {
                            class: "text-end",
                            DropdownMenu::Root {
                                DropdownMenu::Trigger {
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        rsx! {
                                            Button {
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::Icon,
                                                class: "size-8",
                                                attributes: attrs,
                                                Ellipsis { class: "size-4", "aria-hidden": "true" }
                                                span { class: "sr-only", "Open menu" }
                                            }
                                        }
                                    }),
                                }
                                DropdownMenu::Content {
                                    align: DropdownMenuAlign::End,
                                    DropdownMenu::Item { "Edit" }
                                    DropdownMenu::Item { "Duplicate" }
                                    DropdownMenu::Separator {}
                                    DropdownMenu::Item {
                                        variant: DropdownMenuItemVariant::Destructive,
                                        "Delete"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
