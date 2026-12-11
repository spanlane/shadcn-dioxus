---
title: Combobox
description: Autocomplete input with a live-filtered list of suggestions.
section: Components
order: 275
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
use dioxus::prelude::*;
use shadcn_dioxus::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxItemData,
    ComboboxList,
};

#[component]
pub fn Example() -> Element {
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
        Combobox { items: items,
            ComboboxInput { placeholder: "Select a framework" }
            ComboboxContent {
                ComboboxEmpty { "No items found." }
                ComboboxList {
                    for (val, label) in frameworks {
                        ComboboxItem { key: "{val}", value: val, label: label,
                            "{label}"
                        }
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

### With Chips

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

### With Groups and Collection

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

## API Reference

### Combobox

| Prop | Type | Default |
| --- | --- | --- |
| `mode` | `ComboboxMode` (`Single`, `Multiple`) | `ComboboxMode::Single` |
| `value` | `Option<Option<String>>` | `None` |
| `default_value` | `Option<String>` | `None` |
| `on_value_change` | `Option<EventHandler<Option<String>>>` | `None` |
| `values` | `Option<Vec<String>>` | `None` |
| `default_values` | `Option<Vec<String>>` | `None` |
| `on_values_change` | `Option<EventHandler<Vec<String>>>` | `None` |
| `items` | `Vec<ComboboxItemData>` | `vec![]` |
| `should_filter` | `bool` | `true` |
| `filter_mode` | `ComboboxFilterMode` (`Contains`, `StartsWith`, `EndsWith`, `None`) | `ComboboxFilterMode::Contains` |
| `auto_highlight` | `ComboboxAutoHighlight` (`Off`, `InputChange`, `Always`) | `ComboboxAutoHighlight::Off` |
| `disabled` | `bool` | `false` |
| `invalid` | `Option<bool>` | `None` |

### ComboboxInput

| Prop | Type | Default |
| --- | --- | --- |
| `placeholder` | `Option<String>` | `None` |
| `show_trigger` | `bool` | `true` |
| `show_clear` | `bool` | `false` |
| `disabled` | `bool` | `false` |
| `invalid` | `Option<bool>` | `None` |
| `class` | `Option<String>` | `None` |

## Accessibility

- Implements WAI-ARIA `combobox`, `listbox`, and `option` roles with `aria-expanded` and `aria-activedescendant`.
- Supports live filtering with automatic `ComboboxEmpty` status announcements when no options match.
- Supports full keyboard navigation with `ArrowDown`, `ArrowUp`, `Home`, `End`, `Enter`, and `Escape` across matching items only.
