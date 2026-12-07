use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowRight, Calendar, Ellipsis, RefreshCw, Settings};
use shadcn_dioxus::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage,
    BreadcrumbSeparator, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader,
    DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuTrigger, Item, ItemContent, ItemDescription, ItemGroup, ItemMedia,
    ItemMediaVariant, ItemTitle, ItemVariant,
};

#[component]
pub fn Payments() -> Element {
    rsx! {
        Card {
            CardHeader {
                class: "flex flex-col gap-3",
                Breadcrumb {
                    BreadcrumbList {
                        BreadcrumbItem {
                            BreadcrumbLink {
                                href: "#",
                                onclick: move |evt: MouseEvent| evt.prevent_default(),
                                "Home"
                            }
                        }
                        BreadcrumbSeparator {}
                        BreadcrumbItem {
                            DropdownMenu {
                                DropdownMenuTrigger {
                                    "aria-label": "Account options",
                                    child: Callback::new(move |attrs: Vec<Attribute>| {
                                        rsx! {
                                            Button {
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::IconSm,
                                                attributes: attrs,
                                                Ellipsis {}
                                                span { class: "sr-only", "Account options" }
                                            }
                                        }
                                    }),
                                }
                                DropdownMenuContent {
                                    align: DropdownMenuAlign::Start,
                                    DropdownMenuGroup {
                                        DropdownMenuItem { "Profile" }
                                        DropdownMenuItem { "Statements" }
                                        DropdownMenuItem { "Documents" }
                                    }
                                }
                            }
                        }
                        BreadcrumbSeparator {}
                        BreadcrumbItem {
                            BreadcrumbPage { "Payments" }
                        }
                    }
                }
            }
            CardContent {
                ItemGroup {
                    div {
                        role: "listitem",
                        class: "w-full",
                        Item {
                            variant: ItemVariant::Muted,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    a {
                                        href: "#",
                                        onclick: move |evt: MouseEvent| evt.prevent_default(),
                                        ..attrs,
                                        ItemMedia {
                                            variant: ItemMediaVariant::Icon,
                                            has_description: true,
                                            Settings {}
                                        }
                                        ItemContent {
                                            ItemTitle { "Change transfer limit" }
                                            ItemDescription {
                                                "Adjust how much you can send from your balance."
                                            }
                                        }
                                        ArrowRight { class: "size-4 shrink-0 text-muted-foreground" }
                                    }
                                }
                            }),
                        }
                    }
                    div {
                        role: "listitem",
                        class: "w-full",
                        Item {
                            variant: ItemVariant::Muted,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    a {
                                        href: "#",
                                        onclick: move |evt: MouseEvent| evt.prevent_default(),
                                        ..attrs,
                                        ItemMedia {
                                            variant: ItemMediaVariant::Icon,
                                            has_description: true,
                                            Calendar {}
                                        }
                                        ItemContent {
                                            ItemTitle { "Scheduled transfers" }
                                            ItemDescription {
                                                "Set up a transfer to send at a later date."
                                            }
                                        }
                                        ArrowRight { class: "size-4 shrink-0 text-muted-foreground" }
                                    }
                                }
                            }),
                        }
                    }
                    div {
                        role: "listitem",
                        class: "w-full",
                        Item {
                            variant: ItemVariant::Muted,
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    a {
                                        href: "#",
                                        onclick: move |evt: MouseEvent| evt.prevent_default(),
                                        ..attrs,
                                        ItemMedia {
                                            variant: ItemMediaVariant::Icon,
                                            has_description: true,
                                            RefreshCw {}
                                        }
                                        ItemContent {
                                            ItemTitle { "Recurring card payments" }
                                            ItemDescription {
                                                "Manage your repeated card transactions."
                                            }
                                        }
                                        ArrowRight { class: "size-4 shrink-0 text-muted-foreground" }
                                    }
                                }
                            }),
                        }
                    }
                }
            }
        }
    }
}
