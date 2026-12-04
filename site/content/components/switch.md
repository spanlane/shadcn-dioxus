---
title: Switch
description: A control that allows the user to toggle between checked and not checked.
section: Components
order: 185
---

<ComponentPreview name="switch-demo" description="Default and small Switch controls with interactive toggle state." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add switch
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="switch" title="src/components/ui/switch.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Label, Switch, SwitchSize};

#[component]
pub fn Example() -> Element {
    let mut enabled = use_signal(|| false);

    rsx! {
        div { class: "flex items-center gap-2",
            Switch {
                id: "airplane-mode",
                size: SwitchSize::Default,
                checked: Some(enabled()),
                on_checked_change: move |next| enabled.set(next),
            }
            Label { r#for: "airplane-mode", "Airplane Mode" }
        }
    }
}
```

## Accessibility

`Switch` wraps `monoxus::switch::SwitchRoot` and `SwitchThumb`, rendering `role="switch"`, `aria-checked="true"|"false"`, and `data-size="default"|"sm"`. Supports `Space` and `Enter` keyboard activation, `disabled`, `required`, `read_only`, and `invalid: Some(true)` (emitting `aria-invalid="true"`) across Web and Blitz Native.
