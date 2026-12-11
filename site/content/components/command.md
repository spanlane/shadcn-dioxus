---
title: Command
description: Fast, composable command menu for search and quick actions.
section: Components
order: 280
---

<ComponentPreview
  name="command-demo"
  align="start"
  previewClassName="h-[24.5rem]"
  description="Command menu with icons, live search filtering, grouped actions, and keyboard shortcuts."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add command
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Install the peer UI components `dialog` and `input-group` if you have not already.</Step>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="command" title="src/components/ui/command.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandSeparator, CommandShortcut,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Command {
            label: "Command Menu",
            class: "max-w-sm rounded-lg border",
            CommandInput { placeholder: "Type a command or search..." }
            CommandList {
                CommandEmpty { "No results found." }
                CommandGroup {
                    heading: "Suggestions",
                    CommandItem { value: "calendar", "Calendar" }
                    CommandItem { value: "search-emoji", "Search Emoji" }
                    CommandItem { value: "calculator", "Calculator" }
                }
                CommandSeparator {}
                CommandGroup {
                    heading: "Settings",
                    CommandItem {
                        value: "profile",
                        "Profile"
                        CommandShortcut { "⌘P" }
                    }
                    CommandItem {
                        value: "billing",
                        "Billing"
                        CommandShortcut { "⌘B" }
                    }
                    CommandItem {
                        value: "settings",
                        "Settings"
                        CommandShortcut { "⌘S" }
                    }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build an inline `Command` or modal `CommandDialog`:

```text
CommandDialog (optional modal wrapper)
└── Command
    ├── CommandInput
    └── CommandList
        ├── CommandEmpty
        ├── CommandGroup
        │   ├── CommandItem
        │   │   └── CommandShortcut
        │   └── CommandItem
        ├── CommandSeparator
        └── CommandGroup
            └── CommandItem
```

## Basic

A simple command menu rendered inside a `CommandDialog`.

<ComponentPreview name="command-basic" />

## Shortcuts

Display keyboard shortcut hints aligned to the end of each item with `CommandShortcut`.

<ComponentPreview name="command-shortcuts" />

## Groups

Combine multiple `CommandGroup` sections with icons, `CommandSeparator`, and shortcuts.

<ComponentPreview name="command-groups" />

## Scrollable

Scrollable command menu with many grouped items and live filtering.

<ComponentPreview name="command-scrollable" />

## Dialog

Use `CommandDialog` to open the command palette as an accessible modal overlay.

<ComponentPreview name="command-dialog" />

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="command-rtl"
  direction="rtl"
  align="start"
  previewClassName="h-[24.5rem]"
/>

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Command` | `value`, `default_value`, `on_value_change`, `label`, `should_filter`, `filter`, `loop_focus`, `vim_bindings` | Root command palette container managing search, filtering, and active item state. |
| `CommandDialog` | `open`, `default_open`, `on_open_change`, `title`, `description`, `show_close_button` | Modal dialog wrapper around `Command` with screen-reader title and description. |
| `CommandInput` | `value`, `default_value`, `on_value_change`, `placeholder`, `disabled`, `auto_focus` | Search input with a leading search icon. |
| `CommandList` | `aria_label`, `class` | Scrollable results viewport for command groups and empty states. |
| `CommandEmpty` | `force_mount`, `class` | Rendered automatically when no items match the current query. |
| `CommandGroup` | `heading`, `value`, `force_mount` | Groups related command items under an optional heading. |
| `CommandItem` | `value`, `disabled`, `checked`, `keywords`, `on_select`, `force_mount` | Interactive option supporting filtering, keyword matching, and optional check indicator. |
| `CommandSeparator` | `force_mount`, `class` | Visual divider between command groups. |
| `CommandShortcut` | `class` | End-aligned keyboard shortcut hint inside a `CommandItem`. |

## Accessibility

`Command` implements WAI-ARIA combobox and listbox semantics with live text filtering, active descendant tracking, and full keyboard navigation (`ArrowDown`, `ArrowUp`, `Home`, `End`, `Enter`, and `Escape`). `CommandDialog` traps focus inside the modal surface and announces its accessible title and description to assistive technologies.
