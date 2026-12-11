---
title: Context Menu
description: Displays a menu of actions triggered by a right click or long press.
section: Components
order: 205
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
use dioxus::prelude::*;
use shadcn_dioxus::{
    ContextMenu, ContextMenuContent, ContextMenuGroup, ContextMenuItem, ContextMenuTrigger,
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
                ContextMenuGroup {
                    ContextMenuItem { "Profile" }
                    ContextMenuItem { "Billing" }
                    ContextMenuItem { "Team" }
                    ContextMenuItem { "Subscription" }
                }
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

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `ContextMenu` | `open`, `default_open`, `on_open_change`, `modal`, `dir`, `loop_focus`, `submenu_open_delay_ms` | Root provider managing menu open state, directionality, and focus looping. |
| `ContextMenuTrigger` | `disabled`, `class`, `child` | Interactive region opened on right-click (`contextmenu`) or touch long-press. |
| `ContextMenuContent` | `side`, `align`, `side_offset`, `align_offset`, `avoid_collisions`, `dir`, `class` | Floating portaled menu surface with collision handling. |
| `ContextMenuGroup` | `aria_labelledby`, `class` | Semantic group container for related menu items. |
| `ContextMenuItem` | `inset`, `variant`, `disabled`, `close_on_select`, `on_select` | Actionable menu item (`Default` or `Destructive` variant). |
| `ContextMenuCheckboxItem` | `checked`, `default_checked`, `on_checked_change`, `inset`, `disabled` | Toggleable menu item supporting `CheckedState`. |
| `ContextMenuRadioGroup` | `value`, `default_value`, `on_value_change` | Exclusive single-selection group for `ContextMenuRadioItem` children. |
| `ContextMenuRadioItem` | `value`, `inset`, `disabled`, `on_select` | Selectable radio option displaying a check indicator when active. |
| `ContextMenuSub` | `open`, `default_open`, `on_open_change`, `open_delay_ms` | Nested submenu state container. |
| `ContextMenuSubTrigger` | `inset`, `disabled`, `open_delay_ms` | Item that opens a `ContextMenuSubContent` with a directional trailing chevron. |
| `ContextMenuSubContent` | `side`, `align`, `side_offset`, `align_offset`, `class` | Floating submenu panel anchored to `ContextMenuSubTrigger`. |
| `ContextMenuLabel` | `inset`, `class` | Non-interactive section heading inside a menu group. |
| `ContextMenuSeparator` | `class` | Visual divider between groups of items. |
| `ContextMenuShortcut` | `class` | End-aligned keyboard shortcut hint inside an item. |

## Accessibility

`ContextMenu` implements WAI-ARIA `menu`, `menuitem`, `menuitemcheckbox`, and `menuitemradio` roles with roving keyboard navigation (`ArrowDown`, `ArrowUp`, `ArrowRight`, `ArrowLeft`, `Home`, `End`, `Enter`, `Space`, and `Escape`), typeahead search, and focus restoration on close. Submenus automatically flip open/close arrow keys when `dir` is `Direction::Rtl`.
