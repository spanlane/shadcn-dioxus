---
title: Progress
description: Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.
section: Components
order: 170
links:
  doc: monoxus:progress
  api: monoxus:progress#api-reference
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
use shadcn_dioxus::Progress;
```

```rust showLineNumbers
rsx! {
    Progress { value: Some(33.0) }
}
```

## Composition

### With label and value

Use `Field::Root` and `Field::Label` to add a label and percentage readout to `Progress`.

```rust showLineNumbers
use shadcn_dioxus::{Field, Progress};

rsx! {
    Field::Root { class: "w-full max-w-sm",
        Field::Label { r#for: "progress-upload",
            span { "Upload progress" }
            span { class: "ms-auto", "56%" }
        }
        Progress {
            value: Some(56.0),
            id: "progress-upload",
        }
    }
}
```

```text
Field::Root
├── Field::Label
└── Progress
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
