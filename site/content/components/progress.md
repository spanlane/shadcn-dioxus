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

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="progress" title="src/components/ui/progress.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::Progress;

#[component]
pub fn Example() -> Element {
    rsx! {
        Progress { value: Some(66.0), min: 0.0, max: 100.0 }
    }
}
```

## Accessibility

`Progress` wraps `monoxus::progress::ProgressRoot` and `ProgressIndicator`, exposing `role="progressbar"`, `aria-valuemin`, `aria-valuemax`, `aria-valuenow`, and optional `aria-valuetext` via `get_value_label`. When `value` is `None`, the bar enters the indeterminate state. Indicator translation is computed as an inline `translateX` transform for reliable rendering across Web and Blitz Native.
