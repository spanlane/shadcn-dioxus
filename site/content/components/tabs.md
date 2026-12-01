---
title: Tabs
description: A set of layered sections of content, known as tab panels, that are displayed one at a time.
section: Components
order: 190
---

<ComponentPreview name="tabs-demo" description="Tabs with default pill and line TabsList variants switching between tab panels." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add tabs
```

### Or copy the component source

<ComponentSource name="tabs" title="src/components/ui/tabs.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{Tabs, TabsContent, TabsList, TabsListVariant, TabsTrigger};

#[component]
pub fn Example() -> Element {
    rsx! {
        Tabs { default_value: "account",
            TabsList { variant: TabsListVariant::Default,
                TabsTrigger { value: "account", "Account" }
                TabsTrigger { value: "password", "Password" }
            }
            TabsContent { value: "account", "Make changes to your account here." }
            TabsContent { value: "password", "Change your password here." }
        }
    }
}
```

## Accessibility

`Tabs`, `TabsList`, `TabsTrigger`, and `TabsContent` wrap `monoxus::tabs` primitives, managing `role="tablist"`, `role="tab"`, `role="tabpanel"`, `aria-selected`, `aria-controls`, and `aria-labelledby`. Supports horizontal and vertical orientations (`TabsOrientation`), automatic or manual activation (`TabsActivationMode`), and roving arrow-key navigation across Web and Blitz Native.
