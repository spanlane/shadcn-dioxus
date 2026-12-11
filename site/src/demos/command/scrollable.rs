use dioxus::prelude::*;
use dioxus_icons::lucide::{
    Bell, Calculator, Calendar, ClipboardPaste, Code, Copy, CreditCard, FileText, Folder,
    FolderPlus, House, Image, Inbox, Info, LayoutGrid, List, Plus, Scissors, Settings, Trash, User,
    ZoomIn, ZoomOut,
};
use shadcn_dioxus::{
    Button, ButtonVariant, Command, CommandDialog, CommandEmpty, CommandGroup, CommandInput,
    CommandItem, CommandList, CommandSeparator, CommandShortcut,
};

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
            CommandDialog {
                open: Some(open()),
                on_open_change: move |next| open.set(next),
                Command {
                    label: "Scrollable command palette",
                    CommandInput { placeholder: "Type a command or search..." }
                    CommandList {
                        CommandEmpty { "No results found." }
                        CommandGroup {
                            heading: "Navigation",
                            CommandItem {
                                value: "home",
                                on_select: move |_: ()| open.set(false),
                                House { class: "size-4", "aria-hidden": "true" }
                                span { "Home" }
                                CommandShortcut { "⌘H" }
                            }
                            CommandItem {
                                value: "inbox",
                                on_select: move |_: ()| open.set(false),
                                Inbox { class: "size-4", "aria-hidden": "true" }
                                span { "Inbox" }
                                CommandShortcut { "⌘I" }
                            }
                            CommandItem {
                                value: "documents",
                                on_select: move |_: ()| open.set(false),
                                FileText { class: "size-4", "aria-hidden": "true" }
                                span { "Documents" }
                                CommandShortcut { "⌘D" }
                            }
                            CommandItem {
                                value: "folders",
                                on_select: move |_: ()| open.set(false),
                                Folder { class: "size-4", "aria-hidden": "true" }
                                span { "Folders" }
                                CommandShortcut { "⌘F" }
                            }
                        }
                        CommandSeparator {}
                        CommandGroup {
                            heading: "Actions",
                            CommandItem {
                                value: "new-file",
                                on_select: move |_: ()| open.set(false),
                                Plus { class: "size-4", "aria-hidden": "true" }
                                span { "New File" }
                                CommandShortcut { "⌘N" }
                            }
                            CommandItem {
                                value: "new-folder",
                                on_select: move |_: ()| open.set(false),
                                FolderPlus { class: "size-4", "aria-hidden": "true" }
                                span { "New Folder" }
                                CommandShortcut { "⇧⌘N" }
                            }
                            CommandItem {
                                value: "copy",
                                on_select: move |_: ()| open.set(false),
                                Copy { class: "size-4", "aria-hidden": "true" }
                                span { "Copy" }
                                CommandShortcut { "⌘C" }
                            }
                            CommandItem {
                                value: "cut",
                                on_select: move |_: ()| open.set(false),
                                Scissors { class: "size-4", "aria-hidden": "true" }
                                span { "Cut" }
                                CommandShortcut { "⌘X" }
                            }
                            CommandItem {
                                value: "paste",
                                on_select: move |_: ()| open.set(false),
                                ClipboardPaste { class: "size-4", "aria-hidden": "true" }
                                span { "Paste" }
                                CommandShortcut { "⌘V" }
                            }
                            CommandItem {
                                value: "delete",
                                on_select: move |_: ()| open.set(false),
                                Trash { class: "size-4", "aria-hidden": "true" }
                                span { "Delete" }
                                CommandShortcut { "⌫" }
                            }
                        }
                        CommandSeparator {}
                        CommandGroup {
                            heading: "View",
                            CommandItem {
                                value: "grid-view",
                                on_select: move |_: ()| open.set(false),
                                LayoutGrid { class: "size-4", "aria-hidden": "true" }
                                span { "Grid View" }
                            }
                            CommandItem {
                                value: "list-view",
                                on_select: move |_: ()| open.set(false),
                                List { class: "size-4", "aria-hidden": "true" }
                                span { "List View" }
                            }
                            CommandItem {
                                value: "zoom-in",
                                on_select: move |_: ()| open.set(false),
                                ZoomIn { class: "size-4", "aria-hidden": "true" }
                                span { "Zoom In" }
                                CommandShortcut { "⌘+" }
                            }
                            CommandItem {
                                value: "zoom-out",
                                on_select: move |_: ()| open.set(false),
                                ZoomOut { class: "size-4", "aria-hidden": "true" }
                                span { "Zoom Out" }
                                CommandShortcut { "⌘-" }
                            }
                        }
                        CommandSeparator {}
                        CommandGroup {
                            heading: "Account",
                            CommandItem {
                                value: "profile",
                                on_select: move |_: ()| open.set(false),
                                User { class: "size-4", "aria-hidden": "true" }
                                span { "Profile" }
                                CommandShortcut { "⌘P" }
                            }
                            CommandItem {
                                value: "billing",
                                on_select: move |_: ()| open.set(false),
                                CreditCard { class: "size-4", "aria-hidden": "true" }
                                span { "Billing" }
                                CommandShortcut { "⌘B" }
                            }
                            CommandItem {
                                value: "settings",
                                on_select: move |_: ()| open.set(false),
                                Settings { class: "size-4", "aria-hidden": "true" }
                                span { "Settings" }
                                CommandShortcut { "⌘S" }
                            }
                            CommandItem {
                                value: "notifications",
                                on_select: move |_: ()| open.set(false),
                                Bell { class: "size-4", "aria-hidden": "true" }
                                span { "Notifications" }
                            }
                            CommandItem {
                                value: "help-support",
                                on_select: move |_: ()| open.set(false),
                                Info { class: "size-4", "aria-hidden": "true" }
                                span { "Help & Support" }
                            }
                        }
                        CommandSeparator {}
                        CommandGroup {
                            heading: "Tools",
                            CommandItem {
                                value: "calculator",
                                on_select: move |_: ()| open.set(false),
                                Calculator { class: "size-4", "aria-hidden": "true" }
                                span { "Calculator" }
                            }
                            CommandItem {
                                value: "calendar",
                                on_select: move |_: ()| open.set(false),
                                Calendar { class: "size-4", "aria-hidden": "true" }
                                span { "Calendar" }
                            }
                            CommandItem {
                                value: "image-editor",
                                on_select: move |_: ()| open.set(false),
                                Image { class: "size-4", "aria-hidden": "true" }
                                span { "Image Editor" }
                            }
                            CommandItem {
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
