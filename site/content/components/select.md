---
title: Select
description: Displays a list of options for the user to pick from—triggered by a button.
section: Components
order: 245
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
use dioxus::prelude::*;
use shadcn_dioxus::{
    Select, SelectContent, SelectGroup, SelectItem, SelectItemData, SelectLabel, SelectTrigger,
    SelectValue,
};

#[component]
pub fn Example() -> Element {
    let items = vec![
        SelectItemData::new("light", "Light", false),
        SelectItemData::new("dark", "Dark", false),
        SelectItemData::new("system", "System", false),
    ];

    rsx! {
        Select {
            default_value: "light",
            items: Some(items),
            SelectTrigger { class: "w-[180px]",
                SelectValue { placeholder: "Theme" }
            }
            SelectContent {
                SelectGroup {
                    SelectLabel { "Theme" }
                    SelectItem { value: "light", "Light" }
                    SelectItem { value: "dark", "Dark" }
                    SelectItem { value: "system", "System" }
                }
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

## API Reference

### Select

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `value` / `default_value` | `Option<String>` | `None` | Controlled or initial single-selection value. |
| `values` / `default_values` | `Option<Vec<String>>` | `None` | Controlled or initial multi-selection values (`SelectMode::Multiple`). |
| `mode` | `SelectMode` | `Single` | Selection mode (`Single` or `Multiple`). |
| `items` | `Option<Vec<SelectItemData>>` | `None` | Pre-registered `(value, label, disabled)` metadata for immediate label lookup and SSR. |
| `open` / `default_open` | `Option<bool>` / `bool` | `None` / `false` | Controlled or initial popup open state. |
| `on_value_change` | `Option<EventHandler<Option<String>>>` | `None` | Fired when the selected value changes. |
| `on_open_change` | `Option<EventHandler<bool>>` | `None` | Fired when the dropdown opens or closes. |
| `allow_deselect` | `bool` | `false` | Allows clearing the selected value by selecting it again. |
| `disabled` / `required` | `bool` | `false` | Standard form control state flags. |
| `invalid` | `Option<bool>` | `None` | Sets `aria-invalid` on the trigger. |
| `dir` | `Option<Direction>` | Inherited | Overrides reading direction (`Ltr` or `Rtl`). |

### SelectTrigger

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `size` | `SelectTriggerSize` | `Default` | Trigger height (`Default` or `Sm`). |
| `disabled` | `bool` | `false` | Disables the trigger button. |
| `invalid` | `Option<bool>` | `None` | Applies invalid border and focus ring styling. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the trigger. |

### SelectContent

| Prop | Type | Default | Description |
| --- | --- | --- | --- |
| `position` | `SelectPosition` | `Popper` | Positioning mode (`Popper` or `ItemAligned`). |
| `side` / `align` | `SelectSide` / `SelectAlign` | `Bottom` / `Center` | Preferred placement relative to the trigger. |
| `side_offset` / `align_offset` | `f32` | `4.0` / `0.0` | Pixel offset from the trigger. |
| `same_width` | `bool` | `false` | Matches the popup width strictly to the trigger width. |
| `class` | `Option<String>` | `None` | Additional CSS classes merged onto the listbox surface. |

### Subcomponents

| Component | Key Props | Description |
| --- | --- | --- |
| `SelectValue` | `placeholder`, `class`, `children` | Displays the selected item's label or placeholder text. |
| `SelectGroup` | `aria_labelledby`, `class` | Groups related options semantically. |
| `SelectLabel` | `class` | Non-interactive heading for a `SelectGroup`. |
| `SelectItem` | `value`, `text`, `disabled`, `class` | Selectable option with check indicator and highlight styling. |
| `SelectSeparator` | `class` | Visual divider between option groups. |

## Accessibility

- Implements the WAI-ARIA Listbox / Combobox pattern with `role="combobox"`, `role="listbox"`, `role="option"`, `aria-expanded`, and `aria-selected`.
- Supports typeahead search and full keyboard navigation (`ArrowDown`, `ArrowUp`, `Home`, `End`, `Enter`, `Space`, and `Escape`).
- Returns focus cleanly to `SelectTrigger` when closed.
