---
title: Checkbox
description: A control that allows the user to toggle between checked, unchecked, and indeterminate states.
section: Components
order: 140
links:
  doc: monoxus:checkbox
  api: monoxus:checkbox#api-reference
---

<ComponentPreview name="checkbox-demo" previewClassName="h-80" />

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

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="checkbox" title="src/components/ui/checkbox.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::{Checkbox, CheckedState, Field, FieldOrientation};
```

```rust showLineNumbers
let mut state = use_signal(|| CheckedState::Unchecked);

rsx! {
    Field::Root { orientation: FieldOrientation::Horizontal,
        Checkbox {
            id: "terms",
            checked: Some(state()),
            on_checked_change: move |next| state.set(next),
        }
        Field::Label { r#for: "terms", "Accept terms and conditions" }
    }
}
```

## Checked State

Use `default_checked` for uncontrolled checkboxes, or `checked: Some(state)` and `on_checked_change` to control `CheckedState::Unchecked`, `CheckedState::Checked`, and `CheckedState::Indeterminate`.

## Indeterminate

When `CheckedState::Indeterminate` is active, `Checkbox` renders a minus indicator icon and emits `aria-checked="mixed"`.

<ComponentPreview name="checkbox-indeterminate" />

## Basic

Pair `Checkbox` with `Field` and `FieldLabel` for accessible layout and label click-targeting.

<ComponentPreview name="checkbox-basic" />

## Description

Use `FieldContent` and `FieldDescription` to add helper text beneath the label.

<ComponentPreview name="checkbox-description" />

## Disabled

Pass `disabled: true` on both `Checkbox` and its wrapping `Field` to disable interaction and apply muted styling.

<ComponentPreview name="checkbox-disabled" />

## Invalid State

Pass `invalid: Some(true)` on `Checkbox` and `invalid: true` on `Field` to display validation styling.

<ComponentPreview name="checkbox-invalid" />

## Group

Combine `FieldSet`, `FieldLegend`, and `FieldGroup` to build a multi-option checkbox list.

<ComponentPreview name="checkbox-group" />

## Table

Use `Checkbox` inside `TableHeader` and `TableBody` for row selection with an indeterminate select-all header state.

<ComponentPreview name="checkbox-table" previewClassName="p-4 md:p-8" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="checkbox-rtl" direction="rtl" previewClassName="h-80" />
