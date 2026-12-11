use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Bell, CircleQuestionMark, CreditCard, Download, Ellipsis, Eye, File, FileCode, FileText,
    Folder, FolderOpen, FolderSearch, Keyboard, Languages, LayoutGrid, LogOut, Mail, Monitor, Moon,
    Palette, Save, Settings, Shield, Sun, User,
};
use shadcn_dioxus::{
    Button, ButtonVariant, CheckedState, DropdownMenu, DropdownMenuCheckboxItem,
    DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuLabel, DropdownMenuPortal, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub, DropdownMenuSubContent,
    DropdownMenuSubTrigger, DropdownMenuTrigger,
};

#[component]
pub fn DropdownMenuComplex() -> Element {
    let mut email_notif = use_signal(|| CheckedState::Checked);
    let mut sms_notif = use_signal(|| CheckedState::Unchecked);
    let mut push_notif = use_signal(|| CheckedState::Checked);
    let mut theme = use_signal(|| "light".to_string());

    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Complex Menu"
                        }
                    }
                }),
            }
            DropdownMenuContent {
                class: "w-44",
                DropdownMenuGroup {
                    DropdownMenuLabel { "File" }
                    DropdownMenuItem {
                        File { class: "size-4", "aria-hidden": "true" }
                        "New File"
                        DropdownMenuShortcut { "⌘N" }
                    }
                    DropdownMenuItem {
                        Folder { class: "size-4", "aria-hidden": "true" }
                        "New Folder"
                        DropdownMenuShortcut { "⇧⌘N" }
                    }
                    DropdownMenuSub {
                        DropdownMenuSubTrigger {
                            FolderOpen { class: "size-4", "aria-hidden": "true" }
                            "Open Recent"
                        }
                        DropdownMenuPortal {
                            DropdownMenuSubContent {
                                DropdownMenuGroup {
                                    DropdownMenuLabel { "Recent Projects" }
                                    DropdownMenuItem {
                                        FileCode { class: "size-4", "aria-hidden": "true" }
                                        "Project Alpha"
                                    }
                                    DropdownMenuItem {
                                        FileCode { class: "size-4", "aria-hidden": "true" }
                                        "Project Beta"
                                    }
                                    DropdownMenuSub {
                                        DropdownMenuSubTrigger {
                                            Ellipsis { class: "size-4", "aria-hidden": "true" }
                                            "More Projects"
                                        }
                                        DropdownMenuPortal {
                                            DropdownMenuSubContent {
                                                DropdownMenuItem {
                                                    FileCode { class: "size-4", "aria-hidden": "true" }
                                                    "Project Gamma"
                                                }
                                                DropdownMenuItem {
                                                    FileCode { class: "size-4", "aria-hidden": "true" }
                                                    "Project Delta"
                                                }
                                            }
                                        }
                                    }
                                }
                                DropdownMenuSeparator {}
                                DropdownMenuGroup {
                                    DropdownMenuItem {
                                        FolderSearch { class: "size-4", "aria-hidden": "true" }
                                        "Browse..."
                                    }
                                }
                            }
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuItem {
                        Save { class: "size-4", "aria-hidden": "true" }
                        "Save"
                        DropdownMenuShortcut { "⌘S" }
                    }
                    DropdownMenuItem {
                        Download { class: "size-4", "aria-hidden": "true" }
                        "Export"
                        DropdownMenuShortcut { "⇧⌘E" }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuLabel { "View" }
                    DropdownMenuCheckboxItem {
                        checked: Some(email_notif()),
                        on_checked_change: move |next: CheckedState| email_notif.set(next),
                        Eye { class: "size-4", "aria-hidden": "true" }
                        "Show Sidebar"
                    }
                    DropdownMenuCheckboxItem {
                        checked: Some(sms_notif()),
                        on_checked_change: move |next: CheckedState| sms_notif.set(next),
                        LayoutGrid { class: "size-4", "aria-hidden": "true" }
                        "Show Status Bar"
                    }
                    DropdownMenuSub {
                        DropdownMenuSubTrigger {
                            Palette { class: "size-4", "aria-hidden": "true" }
                            "Theme"
                        }
                        DropdownMenuPortal {
                            DropdownMenuSubContent {
                                DropdownMenuGroup {
                                    DropdownMenuLabel { "Appearance" }
                                    DropdownMenuRadioGroup {
                                        value: theme(),
                                        on_value_change: move |next: String| theme.set(next),
                                        DropdownMenuRadioItem {
                                            value: "light",
                                            Sun { class: "size-4", "aria-hidden": "true" }
                                            "Light"
                                        }
                                        DropdownMenuRadioItem {
                                            value: "dark",
                                            Moon { class: "size-4", "aria-hidden": "true" }
                                            "Dark"
                                        }
                                        DropdownMenuRadioItem {
                                            value: "system",
                                            Monitor { class: "size-4", "aria-hidden": "true" }
                                            "System"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuLabel { "Account" }
                    DropdownMenuItem {
                        User { class: "size-4", "aria-hidden": "true" }
                        "Profile"
                        DropdownMenuShortcut { "⇧⌘P" }
                    }
                    DropdownMenuItem {
                        CreditCard { class: "size-4", "aria-hidden": "true" }
                        "Billing"
                    }
                    DropdownMenuSub {
                        DropdownMenuSubTrigger {
                            Settings { class: "size-4", "aria-hidden": "true" }
                            "Settings"
                        }
                        DropdownMenuPortal {
                            DropdownMenuSubContent {
                                DropdownMenuGroup {
                                    DropdownMenuLabel { "Preferences" }
                                    DropdownMenuItem {
                                        Keyboard { class: "size-4", "aria-hidden": "true" }
                                        "Keyboard Shortcuts"
                                    }
                                    DropdownMenuItem {
                                        Languages { class: "size-4", "aria-hidden": "true" }
                                        "Language"
                                    }
                                    DropdownMenuSub {
                                        DropdownMenuSubTrigger {
                                            Bell { class: "size-4", "aria-hidden": "true" }
                                            "Notifications"
                                        }
                                        DropdownMenuPortal {
                                            DropdownMenuSubContent {
                                                DropdownMenuGroup {
                                                    DropdownMenuLabel { "Notification Types" }
                                                    DropdownMenuCheckboxItem {
                                                        checked: Some(push_notif()),
                                                        on_checked_change: move |next: CheckedState| push_notif.set(next),
                                                        Bell { class: "size-4", "aria-hidden": "true" }
                                                        "Push Notifications"
                                                    }
                                                    DropdownMenuCheckboxItem {
                                                        checked: Some(email_notif()),
                                                        on_checked_change: move |next: CheckedState| email_notif.set(next),
                                                        Mail { class: "size-4", "aria-hidden": "true" }
                                                        "Email Notifications"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                DropdownMenuSeparator {}
                                DropdownMenuGroup {
                                    DropdownMenuItem {
                                        Shield { class: "size-4", "aria-hidden": "true" }
                                        "Privacy & Security"
                                    }
                                }
                            }
                        }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuItem {
                        CircleQuestionMark { class: "size-4", "aria-hidden": "true" }
                        "Help & Support"
                    }
                    DropdownMenuItem {
                        FileText { class: "size-4", "aria-hidden": "true" }
                        "Documentation"
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuItem {
                        variant: DropdownMenuItemVariant::Destructive,
                        LogOut { class: "size-4", "aria-hidden": "true" }
                        "Sign Out"
                        DropdownMenuShortcut { "⇧⌘Q" }
                    }
                }
            }
        }
    }
}
