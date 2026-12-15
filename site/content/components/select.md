---
title: Select
description: Displays a list of options for the user to pick from—triggered by a button.
section: Components
order: 245
links:
  doc: monoxus:select
  api: monoxus:select#api-reference
---

<ComponentPreview name="select-demo" description="Select dropdown with grouped options, placeholder, and check indicator." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add select
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="select" title="src/components/ui/select.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::{Select, SelectItemData};
```

```rust showLineNumbers
let items = vec![
    SelectItemData::new("light", "Light", false),
    SelectItemData::new("dark", "Dark", false),
    SelectItemData::new("system", "System", false),
];

rsx! {
    Select::Root {
        default_value: "light",
        items: Some(items),
        Select::Trigger { class: "w-[180px]",
            Select::Value { placeholder: "Theme" }
        }
        Select::Content {
            Select::Group {
                Select::Label { "Theme" }
                Select::Item { value: "light", "Light" }
                Select::Item { value: "dark", "Dark" }
                Select::Item { value: "system", "System" }
            }
        }
    }
}
```

Pass `items: Some(Vec<SelectItemData>)` on `Select` when you supply a pre-selected `value` or `default_value` so `SelectValue` resolves the human-readable label immediately before the popup is opened for the first time.

## Composition

Use the following composition to build a `Select`:

```text
Select
├── SelectTrigger
│   └── SelectValue
└── SelectContent
    ├── SelectGroup
    │   ├── SelectLabel
    │   ├── SelectItem
    │   └── SelectItem
    ├── SelectSeparator
    └── SelectGroup
        ├── SelectLabel
        ├── SelectItem
        └── SelectItem
```

## Align Item With Trigger

`SelectContent` defaults to `SelectPosition::Popper`, which aligns the floating popup to the trigger edge with open/close transitions and trigger-matched width. Set `position: SelectPosition::ItemAligned` to switch to `data-align-trigger="true"`.

<ComponentPreview name="select-align-item" />

## Groups

Use `SelectGroup`, `SelectLabel`, and `SelectSeparator` to organize related options.

<ComponentPreview name="select-groups" />

## Scrollable

A select with many grouped options that scrolls with automatic up/down scroll buttons.

<ComponentPreview name="select-scrollable" />

## Disabled

Pass `disabled: true` on `Select` to disable the entire control, or on individual `SelectItem` options.

<ComponentPreview name="select-disabled" />

## Invalid

Pass `invalid: true` on `Field` and `invalid: Some(true)` on `Select` / `SelectTrigger` to display validation styling.

<ComponentPreview name="select-invalid" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="select-rtl" direction="rtl" />
