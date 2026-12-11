---
title: Data Table
description: Pure-Rust interactive data table with sorting, filtering, pagination, row selection, column visibility, and row actions.
section: Components
order: 365
---

<ComponentPreview
  name="data-table-demo"
  align="start"
  previewClassName="items-start h-auto px-4 md:px-8"
  description="Interactive Data Table with sorting, filtering, pagination, row selection, column visibility, and row actions."
/>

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

<Steps className="mb-0 pt-2">

<Step>Install the peer UI components `table`, `input`, `button`, `checkbox`, and `dropdown-menu` if you have not already.</Step>

<Step>Copy and paste the following code into your project.</Step>

<ComponentSource name="data-table" title="src/components/ui/data_table.rs" />

<Step>Update the import paths to match your project setup.</Step>

</Steps>

</TabsContent>

</CodeTabs>

## Usage

`DataTable<T>` is implemented in pure Rust on top of `Table`, `Input`, `Button`, `Checkbox`, and `DropdownMenu` with zero JavaScript table dependencies.

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{DataTable, DataTableAlign, DataTableColumn, DataTableState, RowIdFn};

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
            amount_cents: 31_600,
        },
        Payment {
            id: "pay_02",
            email: "abe45@example.com",
            status: "Processing",
            amount_cents: 24_200,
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
            filter_column: "email",
            filter_placeholder: "Filter emails...",
        }
    }
}
```

## Basic Table

Start by defining a row struct, a `Vec<DataTableColumn<T>>`, and a stable `RowIdFn<T>` extractor:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{DataTable, DataTableColumn, RowIdFn};

#[derive(Clone, PartialEq)]
struct Payment {
    id: &'static str,
    status: &'static str,
    email: &'static str,
    amount_cents: u32,
}

#[component]
pub fn PaymentsTable(payments: Vec<Payment>) -> Element {
    let columns = vec![
        DataTableColumn::new("status", "Status", |row: &Payment| row.status.to_string()),
        DataTableColumn::new("email", "Email", |row: &Payment| row.email.to_string()),
        DataTableColumn::new("amount", "Amount", |row: &Payment| {
            format!("${}.{:02}", row.amount_cents / 100, row.amount_cents % 100)
        }),
    ];

    rsx! {
        DataTable::<Payment> {
            data: payments,
            columns: columns,
            row_id: RowIdFn(|row: &Payment| row.id.to_string()),
            enable_pagination: false,
        }
    }
}
```

## Cell Formatting

Use `.with_align(DataTableAlign::Right)` and `.with_render_cell(...)` to render formatted badges, currency values, or custom RSX inside any cell:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::{Badge, BadgeVariant, DataTableAlign, DataTableColumn};

fn render_status(row: &Payment) -> Element {
    let variant = match row.status {
        "success" => BadgeVariant::Default,
        "processing" => BadgeVariant::Secondary,
        "failed" => BadgeVariant::Destructive,
        _ => BadgeVariant::Outline,
    };
    rsx! { Badge { variant: variant, class: "capitalize", "{row.status}" } }
}

let status_col = DataTableColumn::new("status", "Status", |row: &Payment| row.status.to_string())
    .with_render_cell(render_status);

let amount_col = DataTableColumn::new("amount", "Amount", |row: &Payment| {
    format!("${}.{:02}", row.amount_cents / 100, row.amount_cents % 100)
})
.with_align(DataTableAlign::Right)
.with_render_cell(|row: &Payment| {
    let formatted = format!("${}.{:02}", row.amount_cents / 100, row.amount_cents % 100);
    rsx! { span { class: "font-mono font-medium tabular-nums", "{formatted}" } }
});
```

## Row Actions

Pass a stateful closure wrapped in `CellRenderer::new(...)` to `.with_render_cell(...)` to attach a `DropdownMenu` action menu to each row while capturing local `Signal`s or event handlers:

```rust showLineNumbers
use dioxus::prelude::*;
use shadcn_dioxus::icons::MoreHorizontal;
use shadcn_dioxus::{
    Button, ButtonSize, ButtonVariant, CellRenderer, DataTableAlign, DataTableColumn,
    DropdownMenu, DropdownMenuAlign, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuSeparator, DropdownMenuTrigger,
};

let mut selected_id = use_signal(|| Option::<String>::None);

let actions_col = DataTableColumn::new("actions", "", |row: &Payment| row.id.to_string())
    .with_hideable(false)
    .with_align(DataTableAlign::Right)
    .with_render_cell(CellRenderer::new(move |row: &Payment| {
        let id = row.id;
        rsx! {
            DropdownMenu {
                DropdownMenuTrigger {
                    child: Callback::new(move |attrs: Vec<Attribute>| {
                        rsx! {
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconXs,
                                attributes: attrs,
                                span { class: "sr-only", "Open menu" }
                                MoreHorizontal {}
                            }
                        }
                    }),
                }
                DropdownMenuContent {
                    align: DropdownMenuAlign::End,
                    DropdownMenuGroup {
                        DropdownMenuLabel { "Actions" }
                        DropdownMenuItem {
                            on_select: move |_| selected_id.set(Some(id.to_string())),
                            "Copy payment ID"
                        }
                    }
                    DropdownMenuSeparator {}
                    DropdownMenuGroup {
                        DropdownMenuItem { "View customer" }
                        DropdownMenuItem { "View payment details" }
                    }
                }
            }
        }
    }));
```

## Pagination

Pagination is enabled by default (`enable_pagination: true`, `page_size: 10`). Pass a smaller `page_size` or bind an external `Signal<DataTableState>` to control page navigation programmatically:

```rust showLineNumbers
let mut state = use_signal(|| DataTableState::with_page_size(5));

rsx! {
    DataTable::<Payment> {
        data: payments,
        columns: columns,
        row_id: RowIdFn(|row: &Payment| row.id.to_string()),
        state: Some(state),
        enable_pagination: true,
    }
}
```

## Sorting

Call `.with_sortable(true)` on any column to render an interactive `DataTableColumnHeader` that cycles `None -> Asc -> Desc -> None`. For numeric or custom ordering, attach `.with_comparator(...)`:

```rust showLineNumbers
let amount_col = DataTableColumn::new("amount", "Amount", |row: &Payment| {
    format!("${}.{:02}", row.amount_cents / 100, row.amount_cents % 100)
})
.with_sortable(true)
.with_comparator(|a, b| a.amount_cents.cmp(&b.amount_cents));
```

## Filtering

Set `filter_column` to the column `id` you want the toolbar search input to filter against (case-insensitive substring match over `accessor_text`):

```rust showLineNumbers
rsx! {
    DataTable::<Payment> {
        data: payments,
        columns: columns,
        row_id: RowIdFn(|row: &Payment| row.id.to_string()),
        filter_column: "email",
        filter_placeholder: "Filter emails...",
    }
}
```

## Column Visibility

Enable `enable_column_visibility: true` to add a `Columns` dropdown in `DataTableToolbar`. Mark structural columns such as row actions with `.with_hideable(false)` so they stay pinned:

```rust showLineNumbers
rsx! {
    DataTable::<Payment> {
        data: payments,
        columns: columns,
        row_id: RowIdFn(|row: &Payment| row.id.to_string()),
        enable_column_visibility: true,
    }
}
```

## Row Selection

Enable `enable_row_selection: true` to render per-row selection checkboxes, an indeterminate select-all header checkbox, and a footer summary (`X of Y row(s) selected.`). Listen to `on_row_selection_change` to react to the selected `RowSelectionState` (`BTreeSet<String>`):

```rust showLineNumbers
let mut selected = use_signal(RowSelectionState::new);

rsx! {
    DataTable::<Payment> {
        data: payments,
        columns: columns,
        row_id: RowIdFn(|row: &Payment| row.id.to_string()),
        enable_row_selection: true,
        on_row_selection_change: move |next| selected.set(next),
    }
}
```

## Composable Subcomponents

For custom layouts, you can compose `DataTableToolbar`, `DataTableColumnHeader`, and `DataTablePagination` directly alongside `DataTableState`:

```text
DataTable
├── DataTableToolbar (filter input + column visibility dropdown)
├── Table
│   ├── TableHeader
│   │   └── TableRow
│   │       └── TableHead -> DataTableColumnHeader
│   └── TableBody
│       └── TableRow -> TableCell
└── DataTablePagination (selection summary + page indicator + Prev/Next)
```

## RTL

To enable RTL support across your app, see the [RTL configuration guide](/docs/rtl).

<ComponentPreview
  name="data-table-rtl"
  direction="rtl"
  align="start"
  previewClassName="items-start h-auto px-4 md:px-8"
/>

## API Reference

| Symbol | Key Props / Methods | Description |
|---|---|---|
| `DataTable<T>` | `data`, `columns`, `row_id`, `state`, `filter_column`, `filter_placeholder`, `enable_row_selection`, `enable_column_visibility`, `enable_pagination`, `page_size`, `empty_message`, `on_row_selection_change` | Complete interactive data table with internal or controlled `DataTableState`. |
| `DataTableColumn<T>` | `new(id, header, accessor_text)`, `with_sortable`, `with_hideable`, `with_align`, `with_comparator`, `with_render_cell` | Column configuration supporting custom comparators and stateful `CellRenderer<T>` closures. |
| `CellRenderer<T>` | `CellRenderer::new(closure)` | Reference-counted cell renderer accepting `'static` closures or plain function pointers. |
| `DataTableState` | `sorting`, `column_filters`, `pagination`, `row_selection`, `column_visibility`, `toggle_sort`, `set_filter`, `toggle_row`, `toggle_column_visibility`, `prev_page`, `next_page` | Pure-Rust headless state engine for sorting, filtering, pagination, selection, and visibility. |
| `DataTableToolbar` | `filter_value`, `filter_placeholder`, `show_filter`, `on_filter_change`, `show_column_visibility`, `columns`, `on_toggle_column` | Reusable toolbar with search input and column visibility menu. |
| `DataTableColumnHeader` | `title`, `sortable`, `sort_direction`, `align`, `on_toggle_sort` | Sortable header control with ascending/descending chevron indicators. |
| `DataTablePagination` | `page_index`, `page_count`, `selected_count`, `total_filtered_rows`, `show_selection_count`, `on_prev_page`, `on_next_page` | Footer summary and Previous/Next pagination controls. |

## Accessibility

`DataTable` builds on native HTML `<table>` semantics and reflects active sorting with `aria-sort="ascending"`, `aria-sort="descending"`, or `aria-sort="none"` on column headers. Row selection checkboxes expose explicit accessible labels (`Select all rows on page` and `Select row`), and toolbar filters, column visibility menus, row action menus, and pagination controls are fully keyboard-operable.
