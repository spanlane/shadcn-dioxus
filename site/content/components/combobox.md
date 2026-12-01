---
title: Combobox
description: Autocomplete input and command palette with a list of suggestions.
section: Components
order: 275
---

<ComponentPreview name="combobox-demo" description="Filterable combobox with single-select and multi-select ComboboxChips support." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add combobox
```

### Or copy the component source

<ComponentSource name="combobox" title="src/components/ui/combobox.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList,
};

#[component]
pub fn Example() -> Element {
    let mut value = use_signal(|| Some("dioxus".to_string()));

    rsx! {
        Combobox {
            value: value(),
            on_value_change: move |next| value.set(next),
            ComboboxInput {
                class: "w-[240px]",
                placeholder: "Select a framework...",
                show_clear: true,
            }
            ComboboxContent {
                ComboboxList {
                    ComboboxEmpty { "No framework found." }
                    ComboboxItem { value: "dioxus", label: "Dioxus", "Dioxus" }
                    ComboboxItem { value: "leptos", label: "Leptos", "Leptos" }
                    ComboboxItem { value: "yew", label: "Yew", "Yew" }
                }
            }
        }
    }
}
```

## Accessibility

`Combobox` wraps `monoxus::combobox` primitives with WAI-ARIA `combobox`, `listbox`, and `option` roles, `aria-expanded`, `aria-activedescendant`, live filtering, and full keyboard navigation (`ArrowDown`, `ArrowUp`, `Home`, `End`, `Enter`, and `Escape`). `ComboboxContent` preserves `FloatingContentChildProps` and `--monoxus-combobox-*` sizing variables, `ComboboxItem` styles active and selected states using presence attributes (`data-selected=""` and `data-highlighted=""`), and multi-select mode pairs `ComboboxChips`, `ComboboxChip`, and `ComboboxChipsInput` for consistent dual-host rendering across Web and Blitz Native.
