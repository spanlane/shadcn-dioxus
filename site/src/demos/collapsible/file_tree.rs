use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronRight, File, Folder};
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader, CardSize, Collapsible,
    CollapsibleContent, CollapsibleTrigger, Tabs, TabsList, TabsTrigger,
};

#[derive(Clone, PartialEq)]
enum TreeEntry {
    File(&'static str),
    Dir {
        name: &'static str,
        children: &'static [TreeEntry],
    },
}

const FILE_TREE: &[TreeEntry] = &[
    TreeEntry::Dir {
        name: "components",
        children: &[
            TreeEntry::Dir {
                name: "ui",
                children: &[
                    TreeEntry::File("button.rs"),
                    TreeEntry::File("card.rs"),
                    TreeEntry::File("dialog.rs"),
                    TreeEntry::File("input.rs"),
                    TreeEntry::File("select.rs"),
                ],
            },
            TreeEntry::File("login_form.rs"),
            TreeEntry::File("register_form.rs"),
        ],
    },
    TreeEntry::Dir {
        name: "hooks",
        children: &[
            TreeEntry::File("use_mobile.rs"),
            TreeEntry::File("use_theme.rs"),
        ],
    },
    TreeEntry::File("main.rs"),
    TreeEntry::File("Cargo.toml"),
];

impl TreeEntry {
    const fn name(&self) -> &'static str {
        match self {
            Self::File(name) => name,
            Self::Dir { name, .. } => name,
        }
    }
}

#[component]
fn TreeNode(entry: TreeEntry) -> Element {
    match entry {
        TreeEntry::Dir { name, children } => {
            let default_open = name == "components" || name == "ui";
            rsx! {
                Collapsible { default_open: default_open,
                    CollapsibleTrigger {
                        child: Callback::new(move |attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    class: "group w-full justify-start hover:bg-accent hover:text-accent-foreground",
                                    attributes: attrs,
                                    ChevronRight {
                                        class: "cn-rtl-flip transition-transform group-data-[state=open]:rotate-90",
                                        "aria-hidden": "true",
                                    }
                                    Folder { "aria-hidden": "true" }
                                    "{name}"
                                }
                            }
                        }),
                    }
                    CollapsibleContent { class: "mt-1 ms-5 flex flex-col gap-1",
                        for child in children {
                            TreeNode { key: "{child.name()}", entry: child.clone() }
                        }
                    }
                }
            }
        }
        TreeEntry::File(name) => rsx! {
            Button {
                variant: ButtonVariant::Link,
                size: ButtonSize::Sm,
                class: "w-full justify-start gap-2 text-foreground",
                File { "aria-hidden": "true" }
                span { "{name}" }
            }
        },
    }
}

#[component]
pub fn CollapsibleFileTree() -> Element {
    rsx! {
        Card { size: CardSize::Sm, class: "mx-auto w-full max-w-[16rem] gap-2",
            CardHeader {
                Tabs { default_value: "explorer",
                    TabsList { class: "w-full",
                        TabsTrigger { value: "explorer", "Explorer" }
                        TabsTrigger { value: "outline", "Outline" }
                    }
                }
            }
            CardContent {
                div { class: "flex flex-col gap-1",
                    for entry in FILE_TREE {
                        TreeNode { key: "{entry.name()}", entry: entry.clone() }
                    }
                }
            }
        }
    }
}
