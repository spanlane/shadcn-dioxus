---
title: Dropdown Menu
description: Displays a menu to the user — such as a set of actions or functions — triggered by a button.
section: Components
order: 215
---

<ComponentPreview name="dropdown-menu-demo" description="Dropdown Menu with grouped actions, keyboard shortcuts, checkboxes, radio items, and submenus." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add dropdown-menu
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="dropdown-menu" title="src/components/ui/dropdown_menu.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { "Open" }
            DropdownMenuContent {
                DropdownMenuLabel { "My Account" }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuItem {
                        "Profile"
                        DropdownMenuShortcut { "⇧⌘P" }
                    }
                    DropdownMenuItem {
                        "Settings"
                        DropdownMenuShortcut { "⌘S" }
                    }
                }
            }
        }
    }
}
```

## Accessibility

`DropdownMenu` wraps `monoxus::dropdown_menu` primitives with WAI-ARIA `menu`, `menuitem`, `menuitemcheckbox`, and `menuitemradio` roles, `aria-haspopup="menu"`, `aria-expanded`, and full keyboard navigation (`ArrowDown`, `ArrowUp`, `ArrowRight`, `ArrowLeft`, `Enter`, `Space`, and `Escape`). `DropdownMenuContent` and `DropdownMenuSubContent` preserve `FloatingContentChildProps` for floating placement and omit `data-inset` when `inset` is `false` for consistent styling across Web and Blitz Native.
