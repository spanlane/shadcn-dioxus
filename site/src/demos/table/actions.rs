use dioxus::prelude::*;
use dioxus_icons::lucide::Ellipsis;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign, DropdownMenuContent,
    DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuSeparator, DropdownMenuTrigger, Table,
    TableBody, TableCell, TableHead, TableHeader, TableRow,
};

const PRODUCTS: &[(&str, &str)] = &[
    ("Wireless Mouse", "$29.99"),
    ("Mechanical Keyboard", "$129.99"),
    ("USB-C Hub", "$49.99"),
];

#[component]
pub fn TableActions() -> Element {
    rsx! {
        Table {
            TableHeader {
                TableRow {
                    TableHead { "Product" }
                    TableHead { "Price" }
                    TableHead { class: "text-end", "Actions" }
                }
            }
            TableBody {
                for (name, price) in PRODUCTS {
                    TableRow {
                        key: "{name}",
                        TableCell { class: "font-medium", "{name}" }
                        TableCell { "{price}" }
                        TableCell {
                            class: "text-end",
                            DropdownMenu {
                                DropdownMenuTrigger {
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
                                DropdownMenuContent {
                                    align: DropdownMenuAlign::End,
                                    DropdownMenuItem { "Edit" }
                                    DropdownMenuItem { "Duplicate" }
                                    DropdownMenuSeparator {}
                                    DropdownMenuItem {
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
