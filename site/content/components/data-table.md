---
title: Data Table
description: Pure-Rust interactive data table with sorting, column filtering, pagination, row selection, and column visibility.
section: Components
order: 365
---

<ComponentPreview name="data-table-demo" description="Interactive Data Table with sorting, filtering, pagination, row selection, and column visibility." />

## Installation

<CodeTabs>

<TabsList>
  <TabsTrigger value="cli">Command</TabsTrigger>
  <TabsTrigger value="manual">Manual</TabsTrigger>
</TabsList>

<TabsContent value="cli">

```bash
shadcn-dioxus add data-table
```

</TabsContent>

<TabsContent value="manual">

<Steps>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="data-table" title="src/components/ui/data_table.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

```rust
use dioxus::prelude::*;
use shadcn_dioxus::ui::data_table::{
    DataTable, DataTableAlign, DataTableColumn, DataTableState, RowIdFn,
};

#[derive(Clone, PartialEq)]
struct Payment {
    id: &'static str,
    email: &'static str,
    status: &'static str,
    amount_cents: i64,
}

#[component]
pub fn Example() -> Element {
    let data = vec![
        Payment {
            id: "pay_01",
            email: "ken99@example.com",
            status: "Success",
            amount_cents: 31600,
        },
        Payment {
            id: "pay_02",
            email: "abe45@example.com",
            status: "Processing",
            amount_cents: 24200,
        },
    ];

    let columns = vec![
        DataTableColumn::new("status", "Status", |row: &Payment| row.status.to_string())
            .with_sortable(true),
        DataTableColumn::new("email", "Email", |row: &Payment| row.email.to_string())
            .with_sortable(true),
        DataTableColumn::new("amount", "Amount", |row: &Payment| {
            format!("${:.2}", row.amount_cents as f64 / 100.0)
        })
        .with_sortable(true)
        .with_align(DataTableAlign::Right)
        .with_comparator(|a, b| a.amount_cents.cmp(&b.amount_cents)),
    ];

    let state = use_signal(|| DataTableState::with_page_size(10));

    rsx! {
        DataTable {
            data: data,
            columns: columns,
            row_id: RowIdFn(|row: &Payment| row.id.to_string()),
            state: Some(state),
            filter_column: Some("email".to_string()),
            filter_placeholder: "Filter emails...".to_string(),
        }
    }
}
```

## Architecture

`DataTable` is built in pure Rust on top of `Table`, `Input`, `Button`, `Checkbox`, and `DropdownMenu` with zero JavaScript or external table dependencies.

### Column Definitions (`DataTableColumn<T>`)

Each column is configured via `DataTableColumn::new(id, header, accessor_text)` and builder methods:

- `with_sortable(bool)` — Enables interactive sorting (`SortDirection::None -> Asc -> Desc -> None`).
- `with_hideable(bool)` — Controls whether the column appears in the toolbar visibility dropdown.
- `with_align(DataTableAlign)` — Aligns header and body cells (`Left`, `Center`, `Right`).
- `with_comparator(fn(&T, &T) -> Ordering)` — Supplies a typed comparator instead of case-insensitive text sorting.
- `with_render_cell(fn(&T) -> Element)` — Overrides default plain-text cell rendering with custom RSX.

### Headless State (`DataTableState`)

`DataTableState` manages all table state in a single `Clone + PartialEq` struct:

- **Sorting (`SortingState`)** — Single-column sort direction (`SortDirection`) with `aria-sort` projection.
- **Filtering (`Vec<ColumnFilter>`)** — Case-insensitive substring matching against `accessor_text` via `filtered_indices`.
- **Pagination (`PaginationState`)** — Zero-based `page_index` and `page_size` (clamped to at least `1`).
- **Row Selection (`RowSelectionState`)** — `BTreeSet<String>` of selected row IDs extracted via `RowIdFn<T>`.
- **Column Visibility (`ColumnVisibilityState`)** — `BTreeMap<String, bool>` overrides controlled by the toolbar menu.

### Composable Subcomponents

You can also compose `DataTableColumnHeader`, `DataTableToolbar`, and `DataTablePagination` directly when building custom table layouts.

## Accessibility

`DataTable` inherits native HTML table semantics from `Table` and sets `aria-sort="ascending"`, `aria-sort="descending"`, or `aria-sort="none"` on sortable column headers. Row selection checkboxes, filter inputs, visibility menus, and pagination buttons are all keyboard-operable across Web and Blitz Native.
