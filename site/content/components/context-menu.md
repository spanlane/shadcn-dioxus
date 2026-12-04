---
title: Context Menu
description: Displays a menu to the user — such as a set of actions or functions — triggered by a button or right-click.
section: Components
order: 205
---

<ComponentPreview name="context-menu-demo" description="Right-click Context Menu with items, shortcuts, checkbox items, and submenus." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add context-menu
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="context-menu" title="src/components/ui/context_menu.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuSeparator,
    ContextMenuShortcut, ContextMenuTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        ContextMenu {
            ContextMenuTrigger {
                class: "flex h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed text-sm",
                "Right click here"
            }
            ContextMenuContent {
                ContextMenuItem {
                    "Back"
                    ContextMenuShortcut { "⌘[" }
                }
                ContextMenuItem {
                    "Reload"
                    ContextMenuShortcut { "⌘R" }
                }
                ContextMenuSeparator {}
                ContextMenuItem { "View Page Source" }
            }
        }
    }
}
```

## Accessibility

`ContextMenu` wraps `monoxus::context_menu` primitives with `role="menu"`, `role="menuitem"`, `role="menuitemcheckbox"`, and `role="menuitemradio"`, supporting full roving keyboard navigation (`ArrowDown`, `ArrowUp`, `ArrowRight`, `ArrowLeft`, `Home`, `End`, `Enter`, `Space`, and `Escape`) plus typeahead. `ContextMenuContent` and `ContextMenuSubContent` preserve `FloatingContentChildProps` for floating placement and omit `data-inset` when `inset` is `false` so inset padding rules apply cleanly in both Web and Blitz Native.
