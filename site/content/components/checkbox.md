---
title: Checkbox
description: A control that allows the user to toggle between checked, unchecked, and indeterminate states.
section: Components
order: 140
---

<ComponentPreview name="checkbox-demo" description="Interactive Checkbox states including checked, unchecked, indeterminate, and disabled." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add checkbox
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="checkbox" title="src/components/ui/checkbox.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Checkbox, CheckedState, Label};

#[component]
pub fn Example() -> Element {
    let mut state = use_signal(|| CheckedState::Unchecked);

    rsx! {
        div { class: "flex items-center gap-2",
            Checkbox {
                id: "terms",
                checked: Some(state()),
                on_checked_change: move |next| state.set(next),
            }
            Label { r#for: "terms", "Accept terms and conditions" }
        }
    }
}
```

## Accessibility

`Checkbox` wraps `monoxus::checkbox::CheckboxRoot` and `CheckboxIndicator`, managing `role="checkbox"`, `aria-checked` (`true`, `false`, or `mixed`), `Space` key toggling, and form integration via `name`, `value`, `required`, and `disabled`. Pass `invalid: Some(true)` to emit `aria-invalid="true"` for validation styling across Web and Blitz Native.
