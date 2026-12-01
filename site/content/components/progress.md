---
title: Progress
description: Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.
section: Components
order: 170
---

<ComponentPreview name="progress-demo" description="Progress bar with interactive value controls and percentage display." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add progress
```

### Or copy the component source

<ComponentSource name="progress" title="src/components/ui/progress.rs" />

</Steps>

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
