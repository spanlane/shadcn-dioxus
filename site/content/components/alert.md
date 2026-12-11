---
title: Alert
description: Displays a callout for user attention.
section: Components
order: 10
---

<ComponentPreview
  name="alert-demo"
  previewClassName="h-auto sm:h-72 p-6"
  description="Default Alert callouts with icons, titles, and descriptions."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add alert
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="alert" title="src/components/ui/alert.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::icons::Info;
use shadcn_dioxus::{
    Alert, AlertAction, AlertDescription, AlertTitle, Button, ButtonSize, ButtonVariant,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Alert { has_icon: true, has_action: true,
            Info {}
            AlertTitle { "Heads up!" }
            AlertDescription {
                "You can add components and dependencies to your app using the CLI."
            }
            AlertAction {
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Xs, "Enable" }
            }
        }
    }
}
```

## Composition

Use the following composition to build an `Alert`:

```text
Alert
├── Icon
├── AlertTitle
├── AlertDescription
└── AlertAction
```

## Basic

A basic alert with an icon, title, and description.

<ComponentPreview name="alert-basic" previewClassName="h-auto sm:h-72 p-6" />

## Destructive

Use `variant: AlertVariant::Destructive` to create a destructive alert.

<ComponentPreview name="alert-destructive" previewClassName="h-auto sm:h-72 p-6" />

## Action

Use `AlertAction` to add a button or other action element to the alert.

<ComponentPreview name="alert-action" previewClassName="h-auto sm:h-72 p-6" />

## Custom Colors

Customize the alert colors by adding utility classes such as `bg-amber-50 dark:bg-amber-950` to the `Alert` component.

<ComponentPreview name="alert-colors" previewClassName="h-auto sm:h-72 p-6" />

## RTL

To enable RTL support in shadcn-dioxus, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="alert-rtl"
  direction="rtl"
  previewClassName="h-auto sm:h-72 p-6"
/>

## API Reference

### Alert

Displays a callout for user attention.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `variant` | `AlertVariant` | `AlertVariant::Default` | Visual treatment (`Default` or `Destructive`). |
| `has_icon` | `bool` | `false` | Applies icon grid columns when a leading icon is present. |
| `has_action` | `bool` | `false` | Reserves trailing inline padding when an `AlertAction` slot is rendered. |
| `class` | `Option<String>` | `None` | Additional classes merged onto the root container. |

### AlertTitle

Displays the heading of the alert.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the title element. |

### AlertDescription

Displays the body text or supporting details of the alert.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the description element. |

### AlertAction

Displays an action element (such as a `Button`) anchored to the trailing edge of the alert.

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `class` | `Option<String>` | `None` | Additional classes merged onto the action container. |

## Accessibility

`Alert` renders with `role="alert"` so assistive technologies announce status updates immediately. Avoid relying on color alone for destructive or warning alerts; pair color treatments with clear icons and descriptive text in `AlertTitle` and `AlertDescription`.
