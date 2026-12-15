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
use shadcn_dioxus::Table;
```

```rust showLineNumbers
rsx! {
    Table::Root {
        Table::Caption { "A list of your recent invoices." }
        Table::Header {
            Table::Row {
                Table::Head { class: "w-[100px]", "Invoice" }
                Table::Head { "Status" }
                Table::Head { "Method" }
                Table::Head { class: "text-end", "Amount" }
            }
        }
        Table::Body {
            Table::Row {
                Table::Cell { class: "font-medium", "INV001" }
                Table::Cell { "Paid" }
                Table::Cell { "Credit Card" }
                Table::Cell { class: "text-end", "$250.00" }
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
