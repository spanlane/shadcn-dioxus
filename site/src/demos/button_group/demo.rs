use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Archive, ArrowLeft, CalendarPlus, Clock, Ellipsis, ListFilter, MailCheck, Tag, Trash,
};
use shadcn_dioxus::{
    Button, ButtonGroup, ButtonSize, ButtonVariant, DropdownMenu, DropdownMenuAlign,
    DropdownMenuItemVariant,
};

#[component]
pub fn ButtonGroupDemo() -> Element {
    let mut label = use_signal(|| "personal".to_string());

    rsx! {
        ButtonGroup::Root { nested: true,
            ButtonGroup::Root { class: "hidden sm:flex",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    "aria-label": "Go Back",
                    ArrowLeft { class: "cn-rtl-flip", "aria-hidden": "true" }
                }
            }
            ButtonGroup::Root {
                Button { variant: ButtonVariant::Outline, "Archive" }
                Button { variant: ButtonVariant::Outline, "Report" }
            }
            ButtonGroup::Root {
                Button { variant: ButtonVariant::Outline, "Snooze" }
                DropdownMenu::Root {
                    DropdownMenu::Trigger {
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
                    DropdownMenu::Content { align: DropdownMenuAlign::End, class: "w-40",
                        DropdownMenu::Group {
                            DropdownMenu::Item {
                                MailCheck { "aria-hidden": "true" }
                                "Mark as Read"
                            }
                            DropdownMenu::Item {
                                Archive { "aria-hidden": "true" }
                                "Archive"
                            }
                        }
                        DropdownMenu::Separator {}
                        DropdownMenu::Group {
                            DropdownMenu::Item {
                                Clock { "aria-hidden": "true" }
                                "Snooze"
                            }
                            DropdownMenu::Item {
                                CalendarPlus { "aria-hidden": "true" }
                                "Add to Calendar"
                            }
                            DropdownMenu::Item {
                                ListFilter { "aria-hidden": "true" }
                                "Add to List"
                            }
                            DropdownMenu::Sub {
                                DropdownMenu::SubTrigger {
                                    Tag { "aria-hidden": "true" }
                                    "Label As..."
                                }
                                DropdownMenu::Portal {
                                    DropdownMenu::SubContent {
                                        DropdownMenu::RadioGroup {
                                            value: label(),
                                            on_value_change: move |next: String| label.set(next),
                                            DropdownMenu::RadioItem { value: "personal", "Personal" }
                                            DropdownMenu::RadioItem { value: "work", "Work" }
                                            DropdownMenu::RadioItem { value: "other", "Other" }
                                        }
                                    }
                                }
                            }
                        }
                        DropdownMenu::Separator {}
                        DropdownMenu::Group {
                            DropdownMenu::Item { variant: DropdownMenuItemVariant::Destructive,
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
