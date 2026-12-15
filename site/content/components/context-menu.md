---
title: Context Menu
description: Displays a menu of actions triggered by a right click or long press.
section: Components
order: 205
links:
  doc: monoxus:context-menu
  api: monoxus:context-menu#api-reference
---

<ComponentPreview
  name="context-menu-demo"
  description="Right-click context menu with submenus, shortcuts, checkboxes, and radio items."
/>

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="context-menu" title="src/components/ui/context_menu.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::ContextMenu;
```

```rust showLineNumbers
rsx! {
    ContextMenu::Root {
        ContextMenu::Trigger {
            class: "flex h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed text-sm",
            "Right click here"
        }
        ContextMenu::Content {
            ContextMenu::Group {
                ContextMenu::Item { "Profile" }
                ContextMenu::Item { "Billing" }
                ContextMenu::Item { "Team" }
                ContextMenu::Item { "Subscription" }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `ContextMenu`:

```text
ContextMenu
├── ContextMenuTrigger
└── ContextMenuContent
    ├── ContextMenuGroup
    │   ├── ContextMenuLabel
    │   ├── ContextMenuItem
    │   └── ContextMenuItem
    ├── ContextMenuSeparator
    ├── ContextMenuGroup
    │   ├── ContextMenuLabel
    │   ├── ContextMenuCheckboxItem
    │   └── ContextMenuCheckboxItem
    ├── ContextMenuSeparator
    ├── ContextMenuGroup
    │   ├── ContextMenuLabel
    │   └── ContextMenuRadioGroup
    │       ├── ContextMenuRadioItem
    │       └── ContextMenuRadioItem
    └── ContextMenuSub
        ├── ContextMenuSubTrigger
        └── ContextMenuSubContent
            └── ContextMenuGroup
                ├── ContextMenuItem
                └── ContextMenuItem
```

## Basic

A simple context menu with a few actions.

<ComponentPreview name="context-menu-basic" />

## Submenu

Use `ContextMenuSub` to nest secondary actions inside a cascading submenu.

<ComponentPreview name="context-menu-submenu" />

## Shortcuts

Add `ContextMenuShortcut` to show keyboard hints aligned to the end of each item.

<ComponentPreview name="context-menu-shortcuts" />

## Groups

Group related actions with `ContextMenuGroup`, `ContextMenuLabel`, and `ContextMenuSeparator`.

<ComponentPreview name="context-menu-groups" />

## Icons

Combine Lucide icons with labels for quick scanning.

<ComponentPreview name="context-menu-icons" />

## Checkboxes

Use `ContextMenuCheckboxItem` for independent toggleable options.

<ComponentPreview name="context-menu-checkboxes" />

## Radio

Use `ContextMenuRadioGroup` and `ContextMenuRadioItem` for mutually exclusive choices.

<ComponentPreview name="context-menu-radio" />

## Destructive

Use `variant: ContextMenuItemVariant::Destructive` to highlight irreversible actions.

<ComponentPreview name="context-menu-destructive" />

## Sides

Pass `side: Some(ContextMenuSide::Top | Right | Bottom | Left)` to control preferred menu placement.

<ComponentPreview name="context-menu-sides" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="context-menu-rtl" direction="rtl" />
