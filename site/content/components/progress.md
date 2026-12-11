---
title: Progress
description: Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.
section: Components
order: 170
---

<ComponentPreview name="progress-demo" description="Progress bar with interactive value controls and percentage display." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add progress
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="progress" title="src/components/ui/progress.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::Progress;

#[component]
pub fn Example() -> Element {
    rsx! {
        Progress { value: Some(33.0) }
    }
}
```

## Label

Use a `Field` component to add a label and percentage readout to the progress bar.

<ComponentPreview name="progress-label" />

## Controlled

A progress bar synchronized with a `Slider`.

<ComponentPreview name="progress-controlled" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="progress-rtl" direction="rtl" />

## API Reference

### Progress

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` | `Option<f64>` | `None` | Current progress value; `None` renders an indeterminate state. |
| `min` | `f64` | `0.0` | Minimum value of the progress range. |
| `max` | `f64` | `100.0` | Maximum value of the progress range. |
| `get_value_label` | `Option<Callback<(f64, f64), String>>` | `None` | Formats custom `aria-valuetext` from `(value, max)`. |
| `loaded_state_alias` | `bool` | `false` | Emits `data-state="loaded"` instead of `"complete"` at `max`. |
| `child` | `Option<Callback<Vec<Attribute>, Element>>` | `None` | Custom root element renderer receiving merged attributes. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the root track. |

## Accessibility

- Exposes `role="progressbar"` along with `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, and optional `aria-valuetext` via `get_value_label`.
- When `value` is `None`, omits `aria-valuenow` and marks the indicator as indeterminate.
- Associate every progress bar with a visible `FieldLabel`, `Label`, or `aria-label`.
