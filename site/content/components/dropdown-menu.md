---
title: Dropdown Menu
description: Displays a menu to the user — such as a set of actions or functions — triggered by a button.
section: Components
order: 215
---

<ComponentPreview name="dropdown-menu-demo" description="A dropdown menu with groups, keyboard shortcuts, and submenus." />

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

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="dropdown-menu" title="src/components/ui/dropdown_menu.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Button, ButtonVariant, DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                child: Callback::new(move |attrs: Vec<Attribute>| {
                    rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            attributes: attrs,
                            "Open"
                        }
                    }
                }),
            }
            DropdownMenuContent {
                DropdownMenuGroup {
                    DropdownMenuLabel { "My Account" }
                    DropdownMenuItem { "Profile" }
                    DropdownMenuItem { "Billing" }
                }
                DropdownMenuSeparator {}
                DropdownMenuGroup {
                    DropdownMenuItem { "Team" }
                    DropdownMenuItem { "Subscription" }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `DropdownMenu`:

```text
DropdownMenu
├── DropdownMenuTrigger
└── DropdownMenuContent
    ├── DropdownMenuGroup
    │   ├── DropdownMenuLabel
    │   ├── DropdownMenuItem
    │   └── DropdownMenuItem
    ├── DropdownMenuSeparator
    ├── DropdownMenuGroup
    │   ├── DropdownMenuLabel
    │   ├── DropdownMenuCheckboxItem
    │   └── DropdownMenuCheckboxItem
    ├── DropdownMenuSeparator
    ├── DropdownMenuGroup
    │   ├── DropdownMenuLabel
    │   └── DropdownMenuRadioGroup
    │       ├── DropdownMenuRadioItem
    │       └── DropdownMenuRadioItem
    └── DropdownMenuSub
        ├── DropdownMenuSubTrigger
        └── DropdownMenuPortal
            └── DropdownMenuSubContent
                └── DropdownMenuGroup
                    ├── DropdownMenuLabel
                    ├── DropdownMenuItem
                    └── DropdownMenuItem
```

## Basic

A basic dropdown menu with labels and separators.

<ComponentPreview name="dropdown-menu-basic" />

## Submenu

Use `DropdownMenuSub` and `DropdownMenuPortal` to nest secondary actions.

<ComponentPreview name="dropdown-menu-submenu" />

## Shortcuts

Add `DropdownMenuShortcut` to show keyboard hints.

<ComponentPreview name="dropdown-menu-shortcuts" />

## Icons

Combine icons with labels for quick scanning.

<ComponentPreview name="dropdown-menu-icons" />

## Checkboxes

Use `DropdownMenuCheckboxItem` with `CheckedState` for toggles.

<ComponentPreview name="dropdown-menu-checkboxes" />

## Checkboxes Icons

Add icons to checkbox items.

<ComponentPreview name="dropdown-menu-checkboxes-icons" />

## Radio Group

Use `DropdownMenuRadioGroup` for exclusive choices.

<ComponentPreview name="dropdown-menu-radio-group" />

## Radio Icons

Show radio options with icons.

<ComponentPreview name="dropdown-menu-radio-icons" />

## Destructive

Use `variant: DropdownMenuItemVariant::Destructive` for irreversible actions.

<ComponentPreview name="dropdown-menu-destructive" />

## Avatar

An account switcher dropdown triggered by an avatar button.

<ComponentPreview name="dropdown-menu-avatar" />

## Complex

A richer example combining groups, icons, checkboxes, radios, and nested submenus.

<ComponentPreview name="dropdown-menu-complex" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="dropdown-menu-rtl" direction="rtl" />

## Accessibility

`DropdownMenu` implements WAI-ARIA `menu`, `menuitem`, `menuitemcheckbox`, and `menuitemradio` roles with `aria-haspopup="menu"`, `aria-expanded`, typeahead search, and full keyboard navigation (`ArrowDown`, `ArrowUp`, `ArrowRight`, `ArrowLeft`, `Home`, `End`, `Enter`, `Space`, and `Escape`). Use the `child` callback on `DropdownMenuTrigger` when rendering a `Button` so trigger attributes bind directly without nesting interactive buttons.

## API Reference

| Component | Key Props |
| --- | --- |
| `DropdownMenu` | `open`, `default_open`, `on_open_change`, `modal`, `dir`, `loop_focus` |
| `DropdownMenuTrigger` | `disabled`, `child`, `class` |
| `DropdownMenuPortal` | `host`, `disabled`, `force_mount` |
| `DropdownMenuContent` | `side`, `align`, `side_offset`, `align_offset`, `avoid_collisions`, `dir`, `class` |
| `DropdownMenuGroup` | `aria_labelledby`, `class` |
| `DropdownMenuItem` | `variant` (`Default \| Destructive`), `inset`, `disabled`, `close_on_select`, `on_select`, `child`, `class` |
| `DropdownMenuCheckboxItem` | `checked`, `default_checked`, `on_checked_change`, `inset`, `disabled`, `class` |
| `DropdownMenuRadioGroup` | `value`, `default_value`, `on_value_change`, `class` |
| `DropdownMenuRadioItem` | `value`, `inset`, `disabled`, `class` |
| `DropdownMenuLabel` | `inset`, `class` |
| `DropdownMenuSeparator` | `class` |
| `DropdownMenuShortcut` | `class` |
| `DropdownMenuSub` | `open`, `default_open`, `on_open_change`, `open_delay_ms` |
| `DropdownMenuSubTrigger` | `inset`, `disabled`, `class` |
| `DropdownMenuSubContent` | `side`, `align`, `side_offset`, `align_offset`, `class` |
