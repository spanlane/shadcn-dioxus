use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowRight, CircleAlert, LockKeyhole};
use shadcn_dioxus::{
    Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Field,
    FieldGroup, FieldLabel, Input, Item, ItemContent, ItemDescription, ItemMedia, ItemMediaVariant,
    ItemTitle, ItemVariant,
};

#[component]
pub fn AccountAccess() -> Element {
    rsx! {
        Card {
            CardHeader {
                has_description: true,
                CardTitle { "Account Access" }
                CardDescription {
                    "Update your credentials or re-authenticate."
                }
            }
            CardContent {
                FieldGroup {
                    Field {
                        FieldLabel {
                            r#for: "email-address",
                            "Email Address"
                        }
                        Input {
                            id: "email-address",
                            r#type: "email",
                            placeholder: "artist@studio.inc",
                        }
                    }
                    Field {
                        div {
                            class: "flex items-center justify-between",
                            FieldLabel {
                                r#for: "current-password",
                                "Current Password"
                            }
                            a {
                                href: "#",
                                onclick: move |evt: MouseEvent| evt.prevent_default(),
                                class: "text-xs font-medium tracking-wider text-muted-foreground uppercase hover:text-foreground",
                                "Forgot?"
                            }
                        }
                        Input {
                            id: "current-password",
                            r#type: "password",
                            placeholder: "\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}",
                        }
                    }
                }
            }
            CardFooter {
                class: "flex-col gap-4",
                Button {
                    class: "w-full",
                    LockKeyhole {}
                    "Update Security"
                }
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
                                    CircleAlert { class: "text-destructive" }
                                }
                                ItemContent {
                                    ItemTitle { "Danger Zone" }
                                    ItemDescription {
                                        class: "line-clamp-1",
                                        "Archive account and remove catalog"
                                    }
                                }
                                ArrowRight { class: "size-4" }
                            }
                        }
                    }),
                }
            }
        }
    }
}
