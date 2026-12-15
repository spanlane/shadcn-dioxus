use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Bell, Calculator, Calendar, ClipboardPaste, Code, Copy, CreditCard, FileText, Folder,
    FolderPlus, House, Image, Inbox, Info, LayoutGrid, List, Plus, Scissors, Settings, Trash, User,
    ZoomIn, ZoomOut,
};
use shadcn_dioxus::{Button, ButtonVariant, Command};

#[component]
pub fn CommandScrollable() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        div {
            class: "flex flex-col gap-4",
            Button {
                variant: ButtonVariant::Outline,
                class: "w-fit",
                on_click: move |_| open.set(true),
                "Open Menu"
            }
            Command::Dialog {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                Command::Root {
                    label: "Scrollable command palette",
                    Command::Input { placeholder: "Type a command or search..." }
                    Command::List {
                        Command::Empty { "No results found." }
                        Command::Group {
                            heading: "Navigation",
                            Command::Item {
                                value: "home",
                                on_select: move |_: ()| open.set(false),
                                House { class: "size-4", "aria-hidden": "true" }
                                span { "Home" }
                                Command::Shortcut { "⌘H" }
                            }
                            Command::Item {
                                value: "inbox",
                                on_select: move |_: ()| open.set(false),
                                Inbox { class: "size-4", "aria-hidden": "true" }
                                span { "Inbox" }
                                Command::Shortcut { "⌘I" }
                            }
                            Command::Item {
                                value: "documents",
                                on_select: move |_: ()| open.set(false),
                                FileText { class: "size-4", "aria-hidden": "true" }
                                span { "Documents" }
                                Command::Shortcut { "⌘D" }
                            }
                            Command::Item {
                                value: "folders",
                                on_select: move |_: ()| open.set(false),
                                Folder { class: "size-4", "aria-hidden": "true" }
                                span { "Folders" }
                                Command::Shortcut { "⌘F" }
                            }
                        }
                        Command::Separator {}
                        Command::Group {
                            heading: "Actions",
                            Command::Item {
                                value: "new-file",
                                on_select: move |_: ()| open.set(false),
                                Plus { class: "size-4", "aria-hidden": "true" }
                                span { "New File" }
                                Command::Shortcut { "⌘N" }
                            }
                            Command::Item {
                                value: "new-folder",
                                on_select: move |_: ()| open.set(false),
                                FolderPlus { class: "size-4", "aria-hidden": "true" }
                                span { "New Folder" }
                                Command::Shortcut { "⇧⌘N" }
                            }
                            Command::Item {
                                value: "copy",
                                on_select: move |_: ()| open.set(false),
                                Copy { class: "size-4", "aria-hidden": "true" }
                                span { "Copy" }
                                Command::Shortcut { "⌘C" }
                            }
                            Command::Item {
                                value: "cut",
                                on_select: move |_: ()| open.set(false),
                                Scissors { class: "size-4", "aria-hidden": "true" }
                                span { "Cut" }
                                Command::Shortcut { "⌘X" }
                            }
                            Command::Item {
                                value: "paste",
                                on_select: move |_: ()| open.set(false),
                                ClipboardPaste { class: "size-4", "aria-hidden": "true" }
                                span { "Paste" }
                                Command::Shortcut { "⌘V" }
                            }
                            Command::Item {
                                value: "delete",
                                on_select: move |_: ()| open.set(false),
                                Trash { class: "size-4", "aria-hidden": "true" }
                                span { "Delete" }
                                Command::Shortcut { "⌫" }
                            }
                        }
                        Command::Separator {}
                        Command::Group {
                            heading: "View",
                            Command::Item {
                                value: "grid-view",
                                on_select: move |_: ()| open.set(false),
                                LayoutGrid { class: "size-4", "aria-hidden": "true" }
                                span { "Grid View" }
                            }
                            Command::Item {
                                value: "list-view",
                                on_select: move |_: ()| open.set(false),
                                List { class: "size-4", "aria-hidden": "true" }
                                span { "List View" }
                            }
                            Command::Item {
                                value: "zoom-in",
                                on_select: move |_: ()| open.set(false),
                                ZoomIn { class: "size-4", "aria-hidden": "true" }
                                span { "Zoom In" }
                                Command::Shortcut { "⌘+" }
                            }
                            Command::Item {
                                value: "zoom-out",
                                on_select: move |_: ()| open.set(false),
                                ZoomOut { class: "size-4", "aria-hidden": "true" }
                                span { "Zoom Out" }
                                Command::Shortcut { "⌘-" }
                            }
                        }
                        Command::Separator {}
                        Command::Group {
                            heading: "Account",
                            Command::Item {
                                value: "profile",
                                on_select: move |_: ()| open.set(false),
                                User { class: "size-4", "aria-hidden": "true" }
                                span { "Profile" }
                                Command::Shortcut { "⌘P" }
                            }
                            Command::Item {
                                value: "billing",
                                on_select: move |_: ()| open.set(false),
                                CreditCard { class: "size-4", "aria-hidden": "true" }
                                span { "Billing" }
                                Command::Shortcut { "⌘B" }
                            }
                            Command::Item {
                                value: "settings",
                                on_select: move |_: ()| open.set(false),
                                Settings { class: "size-4", "aria-hidden": "true" }
                                span { "Settings" }
                                Command::Shortcut { "⌘S" }
                            }
                            Command::Item {
                                value: "notifications",
                                on_select: move |_: ()| open.set(false),
                                Bell { class: "size-4", "aria-hidden": "true" }
                                span { "Notifications" }
                            }
                            Command::Item {
                                value: "help-support",
                                on_select: move |_: ()| open.set(false),
                                Info { class: "size-4", "aria-hidden": "true" }
                                span { "Help & Support" }
                            }
                        }
                        Command::Separator {}
                        Command::Group {
                            heading: "Tools",
                            Command::Item {
                                value: "calculator",
                                on_select: move |_: ()| open.set(false),
                                Calculator { class: "size-4", "aria-hidden": "true" }
                                span { "Calculator" }
                            }
                            Command::Item {
                                value: "calendar",
                                on_select: move |_: ()| open.set(false),
                                Calendar { class: "size-4", "aria-hidden": "true" }
                                span { "Calendar" }
                            }
                            Command::Item {
                                value: "image-editor",
                                on_select: move |_: ()| open.set(false),
                                Image { class: "size-4", "aria-hidden": "true" }
                                span { "Image Editor" }
                            }
                            Command::Item {
                                value: "code-editor",
                                on_select: move |_: ()| open.set(false),
                                Code { class: "size-4", "aria-hidden": "true" }
                                span { "Code Editor" }
                            }
                        }
                    }
                }
            }
        }
    }
}
