---
title: Menubar
description: A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands.
section: Components
order: 225
---

<ComponentPreview name="menubar-demo" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add menubar
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="menubar" title="src/components/ui/menubar.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Menubar, MenubarContent, MenubarGroup, MenubarItem, MenubarMenu, MenubarSeparator,
    MenubarShortcut, MenubarTrigger,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Menubar {
            MenubarMenu { value: "file",
                MenubarTrigger { "File" }
                MenubarContent {
                    MenubarGroup {
                        MenubarItem {
                            "New Tab"
                            MenubarShortcut { "⌘T" }
                        }
                        MenubarItem { "New Window" }
                    }
                    MenubarSeparator {}
                    MenubarGroup {
                        MenubarItem { "Share" }
                        MenubarItem { "Print" }
                    }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Menubar`:

```text
Menubar
├── MenubarMenu
│   ├── MenubarTrigger
│   └── MenubarContent
│       ├── MenubarGroup
│       │   ├── MenubarLabel
│       │   ├── MenubarItem
│       │   └── MenubarItem
│       ├── MenubarSeparator
│       ├── MenubarGroup
│       │   ├── MenubarLabel
│       │   ├── MenubarCheckboxItem
│       │   └── MenubarCheckboxItem
│       ├── MenubarSeparator
│       ├── MenubarGroup
│       │   ├── MenubarLabel
│       │   └── MenubarRadioGroup
│       │       ├── MenubarRadioItem
│       │       └── MenubarRadioItem
│       └── MenubarSub
│           ├── MenubarSubTrigger
│           └── MenubarSubContent
│               └── MenubarGroup
│                   ├── MenubarLabel
│                   ├── MenubarItem
│                   └── MenubarItem
└── MenubarMenu
    ├── MenubarTrigger
    └── MenubarContent
        └── MenubarGroup
            ├── MenubarLabel
            ├── MenubarItem
            └── MenubarItem
```

## Checkbox

Use `MenubarCheckboxItem` with `CheckedState` for toggleable options.

<ComponentPreview name="menubar-checkbox" />

## Radio

Use `MenubarRadioGroup` and `MenubarRadioItem` for single-select options.

<ComponentPreview name="menubar-radio" />

## Submenu

Use `MenubarSub`, `MenubarSubTrigger`, and `MenubarSubContent` for nested menus.

<ComponentPreview name="menubar-submenu" />

## With Icons

<ComponentPreview name="menubar-icons" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="menubar-rtl" direction="rtl" />

## Accessibility

`Menubar` implements the WAI-ARIA Menubar pattern (`role="menubar"`, `role="menu"`, `role="menuitem"`, `role="menuitemcheckbox"`, and `role="menuitemradio"`). Top-level triggers support roving horizontal focus with `ArrowLeft` and `ArrowRight`, open panels support vertical navigation with `ArrowDown` and `ArrowUp`, nested submenus open and close directionally according to `dir`, and `Escape` dismisses the active menu and returns focus to its trigger.

## API Reference

| Component | Key Props |
| --- | --- |
| `Menubar` | `value`, `default_value`, `on_value_change`, `dir` (`Direction`), `loop_focus` (`true`), `class` |
| `MenubarMenu` | `value`, `on_open_change_details`, `on_open_change_complete` |
| `MenubarTrigger` | `disabled`, `child`, `class` |
| `MenubarContent` | `side` (`MenubarSide`), `align` (`Start`), `side_offset` (`8.0`), `align_offset` (`-4.0`), `dir`, `class` |
| `MenubarItem` | `inset`, `variant` (`Default` / `Destructive`), `disabled`, `close_on_select`, `on_select`, `class` |
| `MenubarCheckboxItem` | `checked` (`CheckedState`), `default_checked`, `on_checked_change`, `inset`, `disabled`, `class` |
| `MenubarRadioGroup` | `value`, `default_value`, `on_value_change`, `class` |
| `MenubarRadioItem` | `value`, `inset`, `disabled`, `on_select`, `class` |
| `MenubarSub` / `MenubarSubTrigger` / `MenubarSubContent` | `open`, `default_open`, `on_open_change`, `inset`, `disabled`, `class` |
| `MenubarGroup` / `MenubarLabel` / `MenubarSeparator` / `MenubarShortcut` | `inset` (label), `class` |
