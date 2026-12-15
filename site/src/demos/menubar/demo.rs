use dioxus::prelude::*;
use shadcn_dioxus::{CheckedState, Menubar};

#[component]
pub fn MenubarDemo() -> Element {
    let mut bookmarks_bar = use_signal(|| CheckedState::Unchecked);
    let mut full_urls = use_signal(|| CheckedState::Checked);
    let mut profile = use_signal(|| "benoit".to_string());

    rsx! {
        Menubar::Root { class: "w-72",
            Menubar::Menu { value: "file",
                Menubar::Trigger { "File" }
                Menubar::Content {
                    Menubar::Group {
                        Menubar::Item {
                            "New Tab"
                            Menubar::Shortcut { "⌘T" }
                        }
                        Menubar::Item {
                            "New Window"
                            Menubar::Shortcut { "⌘N" }
                        }
                        Menubar::Item { disabled: true, "New Incognito Window" }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Sub {
                            Menubar::SubTrigger { "Share" }
                            Menubar::SubContent {
                                Menubar::Group {
                                    Menubar::Item { "Email link" }
                                    Menubar::Item { "Messages" }
                                    Menubar::Item { "Notes" }
                                }
                            }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item {
                            "Print..."
                            Menubar::Shortcut { "⌘P" }
                        }
                    }
                }
            }
            Menubar::Menu { value: "edit",
                Menubar::Trigger { "Edit" }
                Menubar::Content {
                    Menubar::Group {
                        Menubar::Item {
                            "Undo"
                            Menubar::Shortcut { "⌘Z" }
                        }
                        Menubar::Item {
                            "Redo"
                            Menubar::Shortcut { "⇧⌘Z" }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Sub {
                            Menubar::SubTrigger { "Find" }
                            Menubar::SubContent {
                                Menubar::Group {
                                    Menubar::Item { "Search the web" }
                                }
                                Menubar::Separator {}
                                Menubar::Group {
                                    Menubar::Item { "Find..." }
                                    Menubar::Item { "Find Next" }
                                    Menubar::Item { "Find Previous" }
                                }
                            }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { "Cut" }
                        Menubar::Item { "Copy" }
                        Menubar::Item { "Paste" }
                    }
                }
            }
            Menubar::Menu { value: "view",
                Menubar::Trigger { "View" }
                Menubar::Content { class: "w-44",
                    Menubar::Group {
                        Menubar::CheckboxItem {
                            checked: Some(bookmarks_bar()),
                            on_checked_change: move |next| bookmarks_bar.set(next),
                            "Bookmarks Bar"
                        }
                        Menubar::CheckboxItem {
                            checked: Some(full_urls()),
                            on_checked_change: move |next| full_urls.set(next),
                            "Full URLs"
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true,
                            "Reload"
                            Menubar::Shortcut { "⌘R" }
                        }
                        Menubar::Item { disabled: true, inset: true,
                            "Force Reload"
                            Menubar::Shortcut { "⇧⌘R" }
                        }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true, "Toggle Fullscreen" }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true, "Hide Sidebar" }
                    }
                }
            }
            Menubar::Menu { value: "profiles",
                Menubar::Trigger { "Profiles" }
                Menubar::Content {
                    Menubar::RadioGroup {
                        value: Some(profile()),
                        on_value_change: move |next| profile.set(next),
                        Menubar::RadioItem { value: "andy", "Andy" }
                        Menubar::RadioItem { value: "benoit", "Benoit" }
                        Menubar::RadioItem { value: "luis", "Luis" }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true, "Edit..." }
                    }
                    Menubar::Separator {}
                    Menubar::Group {
                        Menubar::Item { inset: true, "Add Profile..." }
                    }
                }
            }
        }
    }
}
