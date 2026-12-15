---
title: Collapsible
description: An interactive component which expands and collapses a panel.
section: Components
order: 145
links:
  doc: monoxus:collapsible
  api: monoxus:collapsible#api-reference
---

<ComponentPreview name="collapsible-demo" align="start" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add collapsible
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="collapsible" title="src/components/ui/collapsible.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::{Button, ButtonVariant, Collapsible};
```

```rust showLineNumbers
rsx! {
    Collapsible::Root {
        Collapsible::Trigger {
            child: Callback::new(|attrs: Vec<Attribute>| {
                rsx! {
                    Button { variant: ButtonVariant::Ghost, attributes: attrs,
                        "Can I use this in my project?"
                    }
                }
            }),
        }
        Collapsible::Content {
            "Yes. Free to use for personal and commercial projects."
        }
    }
}
```

## Composition

Use the following composition to build a `Collapsible`:

```text
Collapsible
├── CollapsibleTrigger
└── CollapsibleContent
```

## Controlled State

Pass `open: Some(open())` and `on_open_change` to control expansion state from a signal.

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Collapsible, CollapsibleContent, CollapsibleTrigger};

#[component]
pub fn ControlledCollapsible() -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        Collapsible {
            open: Some(open()),
            on_open_change: move |next| open.set(next),
            CollapsibleTrigger { "Toggle" }
            CollapsibleContent { "Expanded content" }
        }
    }
}
```

## Basic

A collapsible disclosure panel inside a `Card` with a rotating chevron trigger.

<ComponentPreview name="collapsible-basic" align="start" />

## Settings Panel

Use a compact icon trigger button to expand secondary form controls on demand.

<ComponentPreview name="collapsible-settings" />

## File Tree

Nest `Collapsible` components to build an expandable folder and file tree.

<ComponentPreview name="collapsible-file-tree" previewClassName="h-[36rem]" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="collapsible-rtl" direction="rtl" align="start" />
