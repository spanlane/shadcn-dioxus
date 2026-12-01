---
title: Select
description: Displays a list of options for the user to pick from — triggered by a button.
section: Components
order: 245
---

<ComponentPreview name="select-demo" description="Select dropdown with grouped options, placeholder, and check indicator." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add select
```

### Or copy the component source

<ComponentSource name="select" title="src/components/ui/select.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectTrigger,
    SelectValue,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Select {
            SelectTrigger { class: "w-[180px]",
                SelectValue { placeholder: "Select a fruit" }
            }
            SelectContent {
                SelectGroup {
                    SelectLabel { "Fruits" }
                    SelectItem { value: "apple", "Apple" }
                    SelectItem { value: "banana", "Banana" }
                    SelectItem { value: "blueberry", "Blueberry" }
                }
            }
        }
    }
}
```

## Accessibility

`Select` wraps `monoxus::select` primitives with WAI-ARIA `combobox`, `listbox`, and `option` roles, `aria-expanded`, `aria-selected`, typeahead search, and full keyboard navigation (`ArrowDown`, `ArrowUp`, `Home`, `End`, `Enter`, `Space`, and `Escape`). `SelectContent` preserves `FloatingContentChildProps`, `SelectValue` uses the `data-placeholder:` variant guard, and `SelectItem` styles active focus via `data-highlighted:bg-accent data-highlighted:text-accent-foreground` for consistent dual-host rendering across Web and Blitz Native.
