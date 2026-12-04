---
title: Native Select
description: A styled native HTML select element with consistent design system tokens.
section: Components
order: 80
---

<ComponentPreview name="native-select-demo" description="NativeSelect with options, option groups, and size variants." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add native-select
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="native-select" title="src/components/ui/native_select.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{NativeSelect, NativeSelectOptGroup, NativeSelectOption, NativeSelectSize};

#[component]
pub fn Example() -> Element {
    rsx! {
        NativeSelect { size: NativeSelectSize::Default,
            NativeSelectOption { value: "", "Select status" }
            NativeSelectOptGroup { label: "Active",
                NativeSelectOption { value: "todo", "Todo" }
                NativeSelectOption { value: "in-progress", "In Progress" }
            }
        }
    }
}
```

## Accessibility

`NativeSelect` wires `monoxus::field::use_field_control_with_id` for `id`, `aria-describedby`, `aria-invalid`, and `disabled` state. For Blitz Native compatibility, `disabled: true` also applies wrapper opacity styling directly via `native_select_wrapper_class` without relying on `:has()`.
