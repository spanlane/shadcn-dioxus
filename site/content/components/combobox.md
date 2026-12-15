---
title: Combobox
description: Autocomplete input with a live-filtered list of suggestions.
section: Components
order: 275
links:
  doc: monoxus:combobox
  api: monoxus:combobox#api-reference
---

<ComponentPreview name="combobox-demo" />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add combobox
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Install the following dependencies:</Step>

```bash
cargo add monoxus
```

<Step>Add the `Button` and `InputGroup` components to your project.</Step>

`ComboboxInput`, `ComboboxClear`, and `ComboboxChip` compose `Button` and `InputGroup`. Make sure `button` and `input-group` are installed in your project.

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="combobox" title="src/components/ui/combobox.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use shadcn_dioxus::{Combobox, ComboboxItemData};
```

```rust showLineNumbers
let frameworks = [
    ("dioxus", "Dioxus"),
    ("leptos", "Leptos"),
    ("yew", "Yew"),
];
let items: Vec<ComboboxItemData> = frameworks
    .iter()
    .map(|(val, label)| ComboboxItemData::new(*val, *label, false))
    .collect();

rsx! {
    Combobox::Root { items: items,
        Combobox::Input { placeholder: "Select a framework" }
        Combobox::Content {
            Combobox::Empty { "No items found." }
            Combobox::List {
                for (val, label) in frameworks {
                    Combobox::Item { key: "{val}", value: val, label: label,
                        "{label}"
                    }
                }
            }
        }
    }
}
```

## Composition

### Simple

A single-line input with live filtering and a flat option list.

```text
Combobox
├── ComboboxInput
└── ComboboxContent
    ├── ComboboxEmpty
    └── ComboboxList
        ├── ComboboxItem
        └── ComboboxItem
```

### With chips

Multi-select mode with `ComboboxMode::Multiple`, removable `ComboboxChip` pills, and `ComboboxChipsInput`.

```text
Combobox
├── ComboboxChips
│   ├── ComboboxChip
│   └── ComboboxChipsInput
└── ComboboxContent
    ├── ComboboxEmpty
    └── ComboboxList
        ├── ComboboxItem
        └── ComboboxItem
```

### With groups and collection

Categorized options using `ComboboxGroup`, `ComboboxLabel`, `ComboboxCollection`, and `ComboboxSeparator`.

```text
Combobox
├── ComboboxInput
└── ComboboxContent
    ├── ComboboxEmpty
    └── ComboboxList
        ├── ComboboxGroup
        │   ├── ComboboxLabel
        │   └── ComboboxCollection
        │       ├── ComboboxItem
        │       └── ComboboxItem
        ├── ComboboxSeparator
        └── ComboboxGroup
            ├── ComboboxLabel
            └── ComboboxCollection
                ├── ComboboxItem
                └── ComboboxItem
```

## Basic

A live-filtered combobox with a list of frameworks.

<ComponentPreview name="combobox-basic" />

## Multiple

Set `mode: ComboboxMode::Multiple` and compose `ComboboxChips`, `ComboboxChip`, and `ComboboxChipsInput` anchored with `use_combobox_anchor()`.

<ComponentPreview name="combobox-multiple" />

## Clear Button

Pass `show_clear: true` on `ComboboxInput` to display a clear button whenever a selection or search query is present.

<ComponentPreview name="combobox-clear" />

## Groups

Use `ComboboxGroup`, `ComboboxLabel`, `ComboboxCollection`, and `ComboboxSeparator` to organize options into sections.

<ComponentPreview name="combobox-groups" />

## Custom Items

Render rich structured layouts such as `Item` inside `ComboboxItem`.

<ComponentPreview name="combobox-custom-items" />

## Invalid

Pass `invalid: Some(true)` on `Combobox` and `ComboboxInput` to display validation styles.

<ComponentPreview name="combobox-invalid" />

## Disabled

Pass `disabled: true` on `Combobox` and `ComboboxInput` to disable interaction.

<ComponentPreview name="combobox-disabled" />

## Auto Highlight

Set `auto_highlight: ComboboxAutoHighlight::InputChange` to automatically highlight the first matching option as the user types.

<ComponentPreview name="combobox-auto-highlight" />

## Popup

Trigger the combobox from a `Button` via `ComboboxTrigger`'s `child` callback and render `ComboboxInput { show_trigger: false }` inside `ComboboxContent`.

<ComponentPreview name="combobox-popup" />

## Input Group

Compose leading addons inside `ComboboxInput` using `InputGroupAddon`.

<ComponentPreview name="combobox-input-group" />

## RTL

To enable right-to-left support across your application, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="combobox-rtl" direction="rtl" align="start" />
