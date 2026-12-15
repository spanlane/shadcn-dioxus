use dioxus::prelude::*;
use dioxus_icons::lucide::{Check, Copy, Info, Star};
use shadcn_dioxus::{
    ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize, Popover, PopoverAlign,
};

#[component]
pub fn InputGroupButtonExample() -> Element {
    let mut is_copied = use_signal(|| false);
    let mut is_favorite = use_signal(|| false);

    rsx! {
        div {
            class: "grid w-full max-w-sm gap-6",
            InputGroup::Root {
                InputGroup::Input {
                    placeholder: "https://dioxuslabs.com",
                    readonly: true,
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    InputGroup::Button {
                        size: InputGroupButtonSize::IconXs,
                        "aria-label": "Copy",
                        on_press: move |_| is_copied.set(!is_copied()),
                        if is_copied() {
                            Check { class: "size-3.5", "aria-hidden": "true" }
                        } else {
                            Copy { class: "size-3.5", "aria-hidden": "true" }
                        }
                    }
                }
            }
            InputGroup::Root {
                class: "[--radius:9999px]",
                InputGroup::Input {
                    id: "input-secure-url",
                    placeholder: "example.com",
                }
                InputGroup::Addon {
                    has_button: true,
                    Popover::Root {
                        Popover::Trigger {
                            child: Callback::new(move |attrs: Vec<Attribute>| {
                                rsx! {
                                    InputGroup::Button {
                                        variant: ButtonVariant::Secondary,
                                        size: InputGroupButtonSize::IconXs,
                                        "aria-label": "Connection info",
                                        attributes: attrs,
                                        Info { class: "size-3.5", "aria-hidden": "true" }
                                    }
                                }
                            }),
                        }
                        Popover::Content {
                            align: PopoverAlign::Start,
                            class: "flex flex-col gap-1 rounded-xl text-sm",
                            p { class: "font-medium", "Your connection is not secure." }
                            p { "You should not enter any sensitive information on this site." }
                        }
                    }
                    InputGroup::Text { class: "ps-1.5 text-muted-foreground", "https://" }
                }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    InputGroup::Button {
                        size: InputGroupButtonSize::IconXs,
                        "aria-label": "Favorite",
                        on_press: move |_| is_favorite.set(!is_favorite()),
                        Star {
                            class: "size-3.5 data-[favorite=true]:fill-blue-600 data-[favorite=true]:stroke-blue-600",
                            "data-favorite": if is_favorite() { "true" } else { "false" },
                            "aria-hidden": "true",
                        }
                    }
                }
            }
            InputGroup::Root {
                InputGroup::Input { placeholder: "Type to search..." }
                InputGroup::Addon {
                    align: InputGroupAddonAlign::InlineEnd,
                    has_button: true,
                    InputGroup::Button {
                        variant: ButtonVariant::Secondary,
                        "Search"
                    }
                }
            }
        }
    }
}
