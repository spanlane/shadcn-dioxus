---
title: Table
description: A responsive table component for displaying structured tabular data.
section: Components
order: 100
---

<ComponentPreview
  name="table-demo"
  previewClassName="h-[30rem]"
  description="Invoice Table with header, body, summary footer, and caption."
/>

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add table
```

</TabsContent>

<TabsContent value="manual">

<Steps className="mb-0 pt-2">

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="table" title="src/components/ui/table.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{
    Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Table {
            TableCaption { "A list of your recent invoices." }
            TableHeader {
                TableRow {
                    TableHead { class: "w-[100px]", "Invoice" }
                    TableHead { "Status" }
                    TableHead { "Method" }
                    TableHead { class: "text-end", "Amount" }
                }
            }
            TableBody {
                TableRow {
                    TableCell { class: "font-medium", "INV001" }
                    TableCell { "Paid" }
                    TableCell { "Credit Card" }
                    TableCell { class: "text-end", "$250.00" }
                }
            }
        }
    }
}
```

## Composition

Use the following composition to build a `Table`:

```text
Table
├── TableCaption
├── TableHeader
│   └── TableRow
│       ├── TableHead
│       ├── TableHead
│       ├── TableHead
│       └── TableHead
├── TableBody
│   ├── TableRow
│   │   ├── TableCell
│   │   ├── TableCell
│   │   ├── TableCell
│   │   └── TableCell
│   └── TableRow
│       ├── TableCell
│       ├── TableCell
│       ├── TableCell
│       └── TableCell
└── TableFooter
```

## Footer

Use `TableFooter` to add a summary footer row to the table:

<ComponentPreview name="table-footer" />

## Actions

Compose row actions using `DropdownMenu` inside an end-aligned `TableCell`:

<ComponentPreview name="table-actions" />

## Data Table

For sorting, filtering, pagination, column visibility, and row selection, use the [Data Table](/docs/components/data-table) component built on top of `Table`.

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview name="table-rtl" direction="rtl" previewClassName="h-auto" />

## API Reference

| Component | Key Props | Description |
|---|---|---|
| `Table` | `class`, `attributes` | Responsive horizontally scrollable container wrapping a semantic `<table>`. |
| `TableHeader` / `TableBody` / `TableFooter` | `class`, `attributes` | Semantic `<thead>`, `<tbody>`, and `<tfoot>` table sections. |
| `TableRow` | `expanded`, `class`, `attributes` | Semantic `<tr>` element with optional `expanded` highlight state. |
| `TableHead` / `TableCell` | `has_checkbox`, `class`, `attributes` | Semantic `<th>` and `<td>` cells (`has_checkbox` trims trailing padding for selection checkboxes). |
| `TableCaption` | `class`, `attributes` | Accessible `<caption>` describing the table contents. |

## Accessibility

`Table` uses native HTML table semantics (`<table>`, `<thead>`, `<tbody>`, `<tfoot>`, `<tr>`, `<th>`, `<td>`, and `<caption>`) so screen readers announce headers, row counts, and column relationships accurately. Use `TableCaption` to describe the dataset and logical alignment classes (`text-start` / `text-end`) so columns mirror cleanly in RTL layouts.
