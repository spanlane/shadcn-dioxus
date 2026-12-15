---
title: Command
description: Fast, composable command menu for search and quick actions.
section: Components
order: 280
links:
  doc: monoxus:command
  api: monoxus:command#api-reference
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
use shadcn_dioxus::Command;
```

```rust showLineNumbers
rsx! {
    Command::Root {
        label: "Command Menu",
        class: "max-w-sm rounded-lg border",
        Command::Input { placeholder: "Type a command or search..." }
        Command::List {
            Command::Empty { "No results found." }
            Command::Group {
                heading: "Suggestions",
                Command::Item { value: "calendar", "Calendar" }
                Command::Item { value: "search-emoji", "Search Emoji" }
                Command::Item { value: "calculator", "Calculator" }
            }
            Command::Separator {}
            Command::Group {
                heading: "Settings",
                Command::Item {
                    value: "profile",
                    "Profile"
                    Command::Shortcut { "⌘P" }
                }
                Command::Item {
                    value: "billing",
                    "Billing"
                    Command::Shortcut { "⌘B" }
                }
                Command::Item {
                    value: "settings",
                    "Settings"
                    Command::Shortcut { "⌘S" }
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
