---
title: Field
description: Combines labels, controls, descriptions, and validation errors into accessible form fields.
section: Components
order: 150
---

<ComponentPreview name="field-demo" description="FieldSet and Field layouts with labels, descriptions, FieldSeparator, and deduplicated FieldError messages." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add field
```

### Or copy the component source

<ComponentSource name="field" title="src/components/ui/field.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Field, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldLegend, FieldOrientation,
    FieldSet, Input,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        FieldSet {
            FieldLegend { "Profile" }
            FieldGroup {
                Field {
                    orientation: FieldOrientation::Vertical,
                    invalid: true,
                    FieldLabel { "Username" }
                    Input { placeholder: "shadcn", aria_invalid: "true" }
                    FieldDescription { "This is your public display name." }
                    FieldError {
                        errors: vec![
                            "Username is required.".to_string(),
                            "Username is required.".to_string(),
                        ],
                    }
                }
            }
        }
    }
}
```

## Accessibility

`Field` wraps `monoxus::field::FieldRoot` and emits `data-invalid="true"` and `data-disabled="true"` when `invalid` or `disabled` is set, ensuring consistent invalid-state styling in both Web and Blitz Native. `FieldError` wraps `monoxus::field::FieldError` with built-in message deduplication (`FieldError` dedupe) so duplicate error strings are collapsed before rendering a single message or bulleted list, and announces updates via its live region (`FieldErrorLiveMode`).
