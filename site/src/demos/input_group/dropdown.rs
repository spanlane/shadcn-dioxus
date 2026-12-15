use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronDown, Ellipsis};
use shadcn_dioxus::{
    ButtonVariant, DropdownMenu, DropdownMenuAlign, InputGroup, InputGroupAddonAlign,
    InputGroupButtonSize,
};

#[component]
pub fn InputGroupDropdown() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-4",
            InputGroup::Root {
                InputGroup::Input { placeholder: "Enter file name" }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    DropdownMenu::Root {
                        DropdownMenu::Trigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroup::Button {
                                        variant: ButtonVariant::Ghost,
                                        size: InputGroupButtonSize::IconXs,
                                        "aria-label": "More",
                                        attributes: attrs,
                                        Ellipsis { class: "size-4", "aria-hidden": "true" }
                                    }
                                }
                            }),
                        }
                        DropdownMenu::Content {
                            align: DropdownMenuAlign::End,
                            DropdownMenu::Group {
                                DropdownMenu::Item { "Settings" }
                                DropdownMenu::Item { "Copy path" }
                                DropdownMenu::Item { "Open location" }
                            }
                        }
                    }
                }
            }
            InputGroup::Root {
                class: "[--radius:1rem]",
                InputGroup::Input { placeholder: "Enter search query" }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    DropdownMenu::Root {
                        DropdownMenu::Trigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroup::Button {
                                        variant: ButtonVariant::Ghost,
                                        class: "pe-1.5! text-xs",
                                        attributes: attrs,
                                        "Search In..."
                                        ChevronDown { class: "size-3", "aria-hidden": "true" }
                                    }
                                }
                            }),
                        }
                        DropdownMenu::Content {
                            align: DropdownMenuAlign::End,
                            class: "[--radius:0.95rem]",
                            DropdownMenu::Group {
                                DropdownMenu::Item { "Documentation" }
                                DropdownMenu::Item { "Blog Posts" }
                                DropdownMenu::Item { "Changelog" }
                            }
                        }
                    }
                }
            }
        }
    }
}
