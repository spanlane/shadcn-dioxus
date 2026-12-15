use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Bell, CircleQuestionMark, CreditCard, Download, Ellipsis, Eye, File, FileCode, FileText,
    Folder, FolderOpen, FolderSearch, Keyboard, Languages, LayoutGrid, LogOut, Mail, Monitor, Moon,
    Palette, Save, Settings, Shield, Sun, User,
};
use shadcn_dioxus::{Button, ButtonVariant, CheckedState, DropdownMenu, DropdownMenuItemVariant};

#[component]
pub fn DropdownMenuComplex() -> Element {
    let mut email_notif = use_signal(|| CheckedState::Checked);
    let mut sms_notif = use_signal(|| CheckedState::Unchecked);
    let mut push_notif = use_signal(|| CheckedState::Checked);
    let mut theme = use_signal(|| "light".to_string());

    rsx! {
        DropdownMenu::Root {
            DropdownMenu::Trigger {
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
            DropdownMenu::Content {
                class: "w-44",
                DropdownMenu::Group {
                    DropdownMenu::Label { "File" }
                    DropdownMenu::Item {
                        File { class: "size-4", "aria-hidden": "true" }
                        "New File"
                        DropdownMenu::Shortcut { "⌘N" }
                    }
                    DropdownMenu::Item {
                        Folder { class: "size-4", "aria-hidden": "true" }
                        "New Folder"
                        DropdownMenu::Shortcut { "⇧⌘N" }
                    }
                    DropdownMenu::Sub {
                        DropdownMenu::SubTrigger {
                            FolderOpen { class: "size-4", "aria-hidden": "true" }
                            "Open Recent"
                        }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent {
                                DropdownMenu::Group {
                                    DropdownMenu::Label { "Recent Projects" }
                                    DropdownMenu::Item {
                                        FileCode { class: "size-4", "aria-hidden": "true" }
                                        "Project Alpha"
                                    }
                                    DropdownMenu::Item {
                                        FileCode { class: "size-4", "aria-hidden": "true" }
                                        "Project Beta"
                                    }
                                    DropdownMenu::Sub {
                                        DropdownMenu::SubTrigger {
                                            Ellipsis { class: "size-4", "aria-hidden": "true" }
                                            "More Projects"
                                        }
                                        DropdownMenu::Portal {
                                            DropdownMenu::SubContent {
                                                DropdownMenu::Item {
                                                    FileCode { class: "size-4", "aria-hidden": "true" }
                                                    "Project Gamma"
                                                }
                                                DropdownMenu::Item {
                                                    FileCode { class: "size-4", "aria-hidden": "true" }
                                                    "Project Delta"
                                                }
                                            }
                                        }
                                    }
                                }
                                DropdownMenu::Separator {}
                                DropdownMenu::Group {
                                    DropdownMenu::Item {
                                        FolderSearch { class: "size-4", "aria-hidden": "true" }
                                        "Browse..."
                                    }
                                }
                            }
                        }
                    }
                    DropdownMenu::Separator {}
                    DropdownMenu::Item {
                        Save { class: "size-4", "aria-hidden": "true" }
                        "Save"
                        DropdownMenu::Shortcut { "⌘S" }
                    }
                    DropdownMenu::Item {
                        Download { class: "size-4", "aria-hidden": "true" }
                        "Export"
                        DropdownMenu::Shortcut { "⇧⌘E" }
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Label { "View" }
                    DropdownMenu::CheckboxItem {
                        checked: Some(email_notif()),
                        on_checked_change: move |next: CheckedState| email_notif.set(next),
                        Eye { class: "size-4", "aria-hidden": "true" }
                        "Show Sidebar"
                    }
                    DropdownMenu::CheckboxItem {
                        checked: Some(sms_notif()),
                        on_checked_change: move |next: CheckedState| sms_notif.set(next),
                        LayoutGrid { class: "size-4", "aria-hidden": "true" }
                        "Show Status Bar"
                    }
                    DropdownMenu::Sub {
                        DropdownMenu::SubTrigger {
                            Palette { class: "size-4", "aria-hidden": "true" }
                            "Theme"
                        }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent {
                                DropdownMenu::Group {
                                    DropdownMenu::Label { "Appearance" }
                                    DropdownMenu::RadioGroup {
                                        value: theme(),
                                        on_value_change: move |next: String| theme.set(next),
                                        DropdownMenu::RadioItem {
                                            value: "light",
                                            Sun { class: "size-4", "aria-hidden": "true" }
                                            "Light"
                                        }
                                        DropdownMenu::RadioItem {
                                            value: "dark",
                                            Moon { class: "size-4", "aria-hidden": "true" }
                                            "Dark"
                                        }
                                        DropdownMenu::RadioItem {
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
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Label { "Account" }
                    DropdownMenu::Item {
                        User { class: "size-4", "aria-hidden": "true" }
                        "Profile"
                        DropdownMenu::Shortcut { "⇧⌘P" }
                    }
                    DropdownMenu::Item {
                        CreditCard { class: "size-4", "aria-hidden": "true" }
                        "Billing"
                    }
                    DropdownMenu::Sub {
                        DropdownMenu::SubTrigger {
                            Settings { class: "size-4", "aria-hidden": "true" }
                            "Settings"
                        }
                        DropdownMenu::Portal {
                            DropdownMenu::SubContent {
                                DropdownMenu::Group {
                                    DropdownMenu::Label { "Preferences" }
                                    DropdownMenu::Item {
                                        Keyboard { class: "size-4", "aria-hidden": "true" }
                                        "Keyboard Shortcuts"
                                    }
                                    DropdownMenu::Item {
                                        Languages { class: "size-4", "aria-hidden": "true" }
                                        "Language"
                                    }
                                    DropdownMenu::Sub {
                                        DropdownMenu::SubTrigger {
                                            Bell { class: "size-4", "aria-hidden": "true" }
                                            "Notifications"
                                        }
                                        DropdownMenu::Portal {
                                            DropdownMenu::SubContent {
                                                DropdownMenu::Group {
                                                    DropdownMenu::Label { "Notification Types" }
                                                    DropdownMenu::CheckboxItem {
                                                        checked: Some(push_notif()),
                                                        on_checked_change: move |next: CheckedState| push_notif.set(next),
                                                        Bell { class: "size-4", "aria-hidden": "true" }
                                                        "Push Notifications"
                                                    }
                                                    DropdownMenu::CheckboxItem {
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
                                DropdownMenu::Separator {}
                                DropdownMenu::Group {
                                    DropdownMenu::Item {
                                        Shield { class: "size-4", "aria-hidden": "true" }
                                        "Privacy & Security"
                                    }
                                }
                            }
                        }
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Item {
                        CircleQuestionMark { class: "size-4", "aria-hidden": "true" }
                        "Help & Support"
                    }
                    DropdownMenu::Item {
                        FileText { class: "size-4", "aria-hidden": "true" }
                        "Documentation"
                    }
                }
                DropdownMenu::Separator {}
                DropdownMenu::Group {
                    DropdownMenu::Item {
                        variant: DropdownMenuItemVariant::Destructive,
                        LogOut { class: "size-4", "aria-hidden": "true" }
                        "Sign Out"
                        DropdownMenu::Shortcut { "⇧⌘Q" }
                    }
                }
            }
        }
    }
}
