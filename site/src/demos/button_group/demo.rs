use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Archive, ArrowLeft, CalendarPlus, Clock, Ellipsis, ListFilter, MailCheck, Tag, Trash,
};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuPortal, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuSub, DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};

#[component]
pub fn ButtonGroupDemo() -> Element {
    let mut label = use_signal(|| "personal".to_string());

    rsx! {
        ButtonGroup { nested: true,
            ButtonGroup { class: "hidden sm:flex",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Go Back",
                    ArrowLeft { class: "cn-rtl-flip", "aria-hidden": "true" }
                }
            }
            ButtonGroup {
                Button { variant: ButtonVariant::Outline, "Archive" }
                Button { variant: ButtonVariant::Outline, "Report" }
            }
            ButtonGroup {
                Button { variant: ButtonVariant::Outline, "Snooze" }
                DropdownMenu {
                    DropdownMenuTrigger {
                        child: Callback::new(|attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Icon,
                                    "aria-label": "More Options",
                                    attributes: attrs,
                                    Ellipsis { "aria-hidden": "true" }
                                }
                            }
                        }),
                    }
                    DropdownMenuContent { align: DropdownMenuAlign::End, class: "w-44",
                        DropdownMenuGroup {
                            DropdownMenuItem {
                                MailCheck { "aria-hidden": "true" }
                                "Mark as Read"
                            }
                            DropdownMenuItem {
                                Archive { "aria-hidden": "true" }
                                "Archive"
                            }
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuGroup {
                            DropdownMenuItem {
                                Clock { "aria-hidden": "true" }
                                "Snooze"
                            }
                            DropdownMenuItem {
                                CalendarPlus { "aria-hidden": "true" }
                                "Add to Calendar"
                            }
                            DropdownMenuItem {
                                ListFilter { "aria-hidden": "true" }
                                "Add to List"
                            }
                            DropdownMenuSub {
                                DropdownMenuSubTrigger {
                                    Tag { "aria-hidden": "true" }
                                    "Label As..."
                                }
                                DropdownMenuPortal {
                                    DropdownMenuSubContent {
                                        DropdownMenuRadioGroup {
                                            value: label(),
                                            on_value_change: move |next: String| label.set(next),
                                            DropdownMenuRadioItem { value: "personal", "Personal" }
                                            DropdownMenuRadioItem { value: "work", "Work" }
                                            DropdownMenuRadioItem { value: "other", "Other" }
                                        }
                                    }
                                }
                            }
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuGroup {
                            DropdownMenuItem { variant: DropdownMenuItemVariant::Destructive,
                                Trash { "aria-hidden": "true" }
                                "Trash"
                            }
                        }
                    }
                }
            }
        }
    }
}
