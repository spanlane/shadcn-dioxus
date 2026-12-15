---
title: Radio Group
description: A set of checkable buttons—known as radio buttons—where no more than one of the buttons can be checked at a time.
section: Components
order: 175
links:
  doc: monoxus:radio-group
  api: monoxus:radio-group#api-reference
---

<ComponentPreview name="radio-group-demo" description="Interactive RadioGroup with multiple options and associated labels." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add radio-group
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="radio-group" title="src/components/ui/radio_group.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::{Label, RadioGroup};
```

```rust showLineNumbers
rsx! {
    RadioGroup::Root { default_value: "option-one",
        div { class: "flex items-center gap-3",
            RadioGroup::Item { id: "option-one", value: "option-one" }
            Label { r#for: "option-one", "Option One" }
        }
        div { class: "flex items-center gap-3",
            RadioGroup::Item { id: "option-two", value: "option-two" }
            Label { r#for: "option-two", "Option Two" }
        }
    }
}
```

## Composition

Use the following composition to build a `RadioGroup`:

```text
RadioGroup
├── RadioGroupItem
└── RadioGroupItem
```

## Description

Pair radio group items with `Field`, `FieldContent`, `FieldLabel`, and `FieldDescription`.

<ComponentPreview name="radio-group-description" />

## Choice Card

Wrap a horizontal `Field` in `FieldLabel` (`has_field: true`) for clickable card-style selection.

<ComponentPreview name="radio-group-choice-card" />

## Fieldset

Use `FieldSet` and `FieldLegend` to group radio items with a heading and description.

<ComponentPreview name="radio-group-fieldset" />

## Disabled

Use `disabled: true` on individual `RadioGroupItem` elements and their wrapping `Field`.

<ComponentPreview name="radio-group-disabled" />

## Invalid

Pass `invalid: Some(true)` on `RadioGroup` and `invalid: true` on `Field` to display validation styling.

<ComponentPreview name="radio-group-invalid" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="radio-group-rtl" direction="rtl" />
