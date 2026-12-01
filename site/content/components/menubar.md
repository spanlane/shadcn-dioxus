---
title: Menubar
description: A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands.
section: Components
order: 225
---

<ComponentPreview name="menubar-demo" description="Desktop-style Menubar with File, Edit, and View menus, shortcuts, and radio/checkbox items." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add menubar
```

### Or copy the component source

<ComponentSource name="menubar" title="src/components/ui/menubar.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Menubar, MenubarContent, MenubarItem, MenubarMenu, MenubarSeparator,
    MenubarShortcut, MenubarTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Menubar {
            MenubarMenu { value: "file",
                MenubarTrigger { "File" }
                MenubarContent {
                    MenubarItem {
                        "New Tab"
                        MenubarShortcut { "⌘T" }
                    }
                    MenubarItem {
                        "New Window"
                        MenubarShortcut { "⌘N" }
                    }
                    MenubarSeparator {}
                    MenubarItem { "Print" }
                }
            }
        }
    }
}
```

## Accessibility

`Menubar` wraps `monoxus::menubar` primitives implementing the WAI-ARIA Menubar pattern (`role="menubar"`, `role="menu"`, `role="menuitem"`, `role="menuitemcheckbox"`, and `role="menuitemradio"`). Supports horizontal roving focus across top-level triggers (`ArrowLeft`, `ArrowRight`), vertical menu navigation (`ArrowDown`, `ArrowUp`), submenu traversal, and `Escape` dismissal. `MenubarContent` and `MenubarSubContent` preserve `FloatingContentChildProps` and omit `data-inset` when `inset` is `false` for dual-host Web and Blitz Native parity.
