use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowRight, ChevronUp, Search};
use monoxus::foundation::compose::merge_props;
use shadcn_dioxus::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogSize, AlertDialogTitle, AlertDialogTrigger,
    Badge, BadgeVariant, Button, ButtonGroup, ButtonSize, ButtonVariant, Card, CardContent,
    Checkbox, CheckedState, DropdownMenu, DropdownMenuAlign, DropdownMenuContent,
    DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuSide, DropdownMenuTrigger, Field, FieldGroup, InputGroup,
    InputGroupAddon, InputGroupAddonAlign, InputGroupInput, InputGroupText, RadioGroup,
    RadioGroupItem, Switch, Textarea,
};

#[component]
pub fn UIElements() -> Element {
    rsx! {
        Card { class: "w-full",
            CardContent { class: "flex flex-col gap-6",
                div { class: "flex gap-2",
                    Button {
                        "Button "
                        ArrowRight { "data-icon": "inline-end" }
                    }
                    Button { variant: ButtonVariant::Secondary, "Secondary" }
                    Button { variant: ButtonVariant::Outline, "Outline" }
                }
                FieldGroup {
                    Field {
                        InputGroup {
                            InputGroupInput { placeholder: "Name" }
                            InputGroupAddon { align: InputGroupAddonAlign::InlineEnd,
                                InputGroupText {
                                    Search {}
                                }
                            }
                        }
                    }
                    Field { class: "flex-1",
                        Textarea { placeholder: "Message", class: "resize-none" }
                    }
                }
                div { class: "flex items-center gap-2",
                    div { class: "flex gap-2",
                        Badge { "Badge" }
                        Badge { variant: BadgeVariant::Secondary, "Secondary" }
                        Badge {
                            variant: BadgeVariant::Outline,
                            class: "hidden 4xl:flex",
                            "Outline"
                        }
                    }
                    RadioGroup {
                        default_value: "apple",
                        class: "ml-auto flex w-fit gap-3",
                        "aria-label": "Fruit preference",
                        RadioGroupItem { value: "apple", "aria-label": "Apple" }
                        RadioGroupItem { value: "banana", "aria-label": "Banana" }
                    }
                    div { class: "flex gap-3",
                        Checkbox {
                            default_checked: CheckedState::Checked,
                            "aria-label": "Enable email alerts",
                        }
                        Checkbox {
                            class: "hidden 4xl:flex",
                            "aria-label": "Enable push alerts",
                        }
                    }
                    Switch {
                        default_checked: true,
                        class: "flex 4xl:hidden",
                        "aria-label": "Enable compact notifications",
                    }
                }
                div { class: "flex items-center gap-4",
                    AlertDialog {
                        AlertDialogTrigger {
                            child: move |attrs| {
                                rsx! {
                                    Button {
                                        variant: ButtonVariant::Outline,
                                        attributes: attrs,
                                        span { class: "hidden md:flex style-sera:md:hidden", "Alert Dialog" }
                                        span { class: "flex md:hidden style-sera:md:flex", "Dialog" }
                                    }
                                }
                            },
                        }
                        AlertDialogContent {
                            size: AlertDialogSize::Sm,
                            class: "theme-neutral",
                            AlertDialogHeader {
                                AlertDialogTitle { "Allow accessory to connect?" }
                                AlertDialogDescription {
                                    "Do you want to allow the USB accessory to connect to this device and your data?"
                                }
                            }
                            AlertDialogFooter {
                                AlertDialogCancel { "Don't allow" }
                                AlertDialogAction { "Allow" }
                            }
                        }
                    }
                    ButtonGroup { class: "ml-auto",
                        Button { variant: ButtonVariant::Outline,
                            span { class: "style-sera:hidden", "Button Group" }
                            span { class: "hidden style-sera:block", "Group" }
                        }
                        DropdownMenu {
                            DropdownMenuTrigger {
                                child: move |attrs| {
                                    let merged = merge_props(
                                        attrs,
                                        vec![Attribute::new(
                                            "aria-label",
                                            "Open quick actions",
                                            None,
                                            false,
                                        )],
                                    );
                                    rsx! {
                                        Button {
                                            variant: ButtonVariant::Outline,
                                            size: ButtonSize::Icon,
                                            attributes: merged,
                                            ChevronUp {}
                                        }
                                    }
                                },
                            }
                            DropdownMenuContent {
                                align: DropdownMenuAlign::End,
                                side: Some(DropdownMenuSide::Top),
                                class: "w-40",
                                DropdownMenuGroup {
                                    DropdownMenuLabel { "Quick Actions" }
                                    DropdownMenuItem { "Mute Conversation" }
                                    DropdownMenuItem { "Mark as Read" }
                                    DropdownMenuItem { "Block User" }
                                }
                                DropdownMenuSeparator {}
                                DropdownMenuGroup {
                                    DropdownMenuItem {
                                        variant: DropdownMenuItemVariant::Destructive,
                                        "Delete Conversation"
                                    }
                                }
                            }
                        }
                    }
                    Switch {
                        default_checked: true,
                        class: "hidden 4xl:flex",
                        "aria-label": "Enable advanced setting",
                    }
                }
            }
        }
    }
}
