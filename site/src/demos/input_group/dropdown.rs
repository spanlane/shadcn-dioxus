use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronDown, Ellipsis};
use shadcn_dioxus::{
    ButtonVariant, DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuGroup,
    DropdownMenuItem, DropdownMenuTrigger, InputGroup, InputGroupAddon, InputGroupAddonAlign,
    InputGroupButton, InputGroupButtonSize, InputGroupInput,
};

#[component]
pub fn InputGroupDropdown() -> Element {
    rsx! {
        div {
            class: "grid w-full max-w-sm gap-4",
            InputGroup {
                InputGroupInput { placeholder: "Enter file name" }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    DropdownMenu {
                        DropdownMenuTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroupButton {
                                        variant: ButtonVariant::Ghost,
                                        size: InputGroupButtonSize::IconXs,
                                        "aria-label": "More",
                                        attributes: attrs,
                                        Ellipsis { class: "size-4", "aria-hidden": "true" }
                                    }
                                }
                            }),
                        }
                        DropdownMenuContent {
                            align: DropdownMenuAlign::End,
                            DropdownMenuGroup {
                                DropdownMenuItem { "Settings" }
                                DropdownMenuItem { "Copy path" }
                                DropdownMenuItem { "Open location" }
                            }
                        }
                    }
                }
            }
            InputGroup {
                class: "[--radius:1rem]",
                InputGroupInput { placeholder: "Enter search query" }
                InputGroupAddon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    DropdownMenu {
                        DropdownMenuTrigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroupButton {
                                        variant: ButtonVariant::Ghost,
                                        class: "pe-1.5! text-xs",
                                        attributes: attrs,
                                        "Search In..."
                                        ChevronDown { class: "size-3", "aria-hidden": "true" }
                                    }
                                }
                            }),
                        }
                        DropdownMenuContent {
                            align: DropdownMenuAlign::End,
                            class: "[--radius:0.95rem]",
                            DropdownMenuGroup {
                                DropdownMenuItem { "Documentation" }
                                DropdownMenuItem { "Blog Posts" }
                                DropdownMenuItem { "Changelog" }
                            }
                        }
                    }
                }
            }
        }
    }
}
