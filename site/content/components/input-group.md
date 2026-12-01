---
title: Input Group
description: Displays additional information, icons, or actions attached to an input or textarea.
section: Components
order: 155
---

<ComponentPreview name="input-group-demo" description="InputGroup with inline-start/inline-end addons, buttons, and block addons for textarea." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add input-group
```

### Or copy the component source

<ComponentSource name="input-group" title="src/components/ui/input_group.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    InputGroup, InputGroupAddon, InputGroupAddonAlign, InputGroupButton, InputGroupButtonSize,
    InputGroupInput, InputGroupText,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        InputGroup {
            InputGroupAddon { align: InputGroupAddonAlign::InlineStart,
                InputGroupText { "https://" }
            }
            InputGroupInput { placeholder: "example.com" }
            InputGroupAddon { align: InputGroupAddonAlign::InlineEnd, has_button: true,
                InputGroupButton { size: InputGroupButtonSize::Xs, "Copy" }
            }
        }
    }
}
```

## Accessibility

`InputGroup` provides `InputGroupContext` holding the mounted `InputGroupInput` or `InputGroupTextarea` control reference. Clicking an `InputGroupAddon` focuses the associated control (`set_focus(true)`), while `InputGroupButton` calls `stop_propagation()` so button clicks do not steal or trigger addon focus redirection. For Blitz Native compatibility where CSS `:has()` selectors are not evaluated, pass `has_block_addon`, `has_textarea`, `disabled`, or `invalid` on `InputGroup` (emitting `data-invalid="true"` / `aria-invalid="true"` styling) and `has_button: true` on `InputGroupAddon`.
