---
title: Table
description: A responsive table component for displaying structured tabular data.
section: Components
order: 100
---

<ComponentPreview name="table-demo" description="Data Table with header, body, footer, and caption." />

## Installation

<Steps>

### Run the CLI

```bash
shadcn-dioxus add table
```

### Or copy the component source

<ComponentSource name="table" title="src/components/ui/table.rs" />

</Steps>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::{
    Table, TableBody, TableCaption, TableCell, TableFooter, TableHead, TableHeader, TableRow,
};

#[component]
pub fn Example() -> Element {
    rsx! {
        Table {
            TableCaption { "Recent invoices." }
            TableHeader {
                TableRow {
                    TableHead { "Invoice" }
                    TableHead { "Status" }
                    TableHead { class: "text-right", "Amount" }
                }
            }
            TableBody {
                TableRow {
                    TableCell { "INV001" }
                    TableCell { "Paid" }
                    TableCell { class: "text-right", "$250.00" }
                }
            }
            TableFooter {
                TableRow {
                    TableCell { "Total" }
                    TableCell { "" }
                    TableCell { class: "text-right", "$250.00" }
                }
            }
        }
    }
}
```

## Accessibility

`Table` uses native HTML table semantics (`<table>`, `<thead>`, `<tbody>`, `<tfoot>`, `<tr>`, `<th>`, `<td>`, `<caption>`). For Blitz Native compatibility where `:has()` selectors are not evaluated, pass `expanded: true` on `TableRow` when displaying expanded row state, and `has_checkbox: true` on `TableHead` or `TableCell` when rendering selection checkboxes.
