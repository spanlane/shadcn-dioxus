---
title: Command
description: Fast, composable, unstyled command menu for Dioxus.
section: Components
order: 280
---

<ComponentPreview name="command-demo" description="Command menu with live search filtering, grouped actions, keyboard shortcuts, and dialog support." />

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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="command" title="src/components/ui/command.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
    CommandSeparator, CommandShortcut,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Command { class: "rounded-lg border shadow-md md:min-w-[450px]",
            CommandInput { placeholder: "Type a command or search..." }
            CommandList {
                CommandEmpty { "No results found." }
                CommandGroup { heading: Some("Suggestions".to_string()),
                    CommandItem { value: "calendar", "Calendar" }
                    CommandItem { value: "search", "Search Emoji" }
                    CommandItem { value: "calculator", "Calculator" }
                }
                CommandSeparator {}
                CommandGroup { heading: Some("Settings".to_string()),
                    CommandItem { value: "profile",
                        "Profile"
                        CommandShortcut { "⌘P" }
                    }
                    CommandItem { value: "settings",
                        "Settings"
                        CommandShortcut { "⌘S" }
                    }
                }
            }
        }
    }
}
```

## Accessibility

`Command` wraps `monoxus::command` primitives and composes `Dialog` for `CommandDialog`, providing WAI-ARIA `listbox` and `option` semantics, live text filtering, and keyboard navigation (`ArrowDown`, `ArrowUp`, `Home`, `End`, `Enter`, and `Escape`). `CommandItem` uses presence attributes (`data-selected=""` and `data-disabled=""`) with the `data-selected:` and `data-disabled:` Tailwind variants for consistent dual-host rendering across Web and Blitz Native.
