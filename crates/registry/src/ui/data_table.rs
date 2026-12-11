//! Thin Tailwind-styled interactive data table shell backed by [`tabloxus`] and `tabloxus::tablecore`.

use std::any::{Any, TypeId};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::fmt;
use std::rc::Rc;

use dioxus::prelude::*;
use tabloxus::tablecore::{
    CellValue, ColumnAlign, ColumnDef, ColumnFilter as CoreColumnFilter, ColumnSort, FilterValue,
    TableCore, TableOptions, TableState,
};
use tabloxus::{CellRenderContext, ColumnRenderDef, SortButtonAttrs, TableCallbacks, use_table_with};

use crate::icons::{ChevronDown, ChevronLeft, ChevronRight, ChevronUp, ChevronsUpDown};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::checkbox::{Checkbox, CheckedState};
use crate::ui::direction::Direction;
use crate::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuAlign, DropdownMenuCheckboxItem, DropdownMenuContent,
    DropdownMenuTrigger,
};
use crate::ui::input::Input;
use crate::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use crate::utils::{cn, cn2};

pub use tabloxus::tablecore::{ColumnVisibilityState, PaginationState, RowSelectionState, SortDirection};
pub use tabloxus::{TableLabels, TextDirection};

/// Active single-column sort state for [`DataTableState`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SortingState { pub column_id: Option<String>, pub direction: SortDirection }

impl SortingState {
    #[must_use] pub fn new(column_id: impl Into<String>, direction: SortDirection) -> Self {
        if direction == SortDirection::None { Self::default() } else { Self { column_id: Some(column_id.into()), direction } }
    }
    #[must_use] pub fn is_sorted(&self) -> bool { self.column_id.is_some() && self.direction != SortDirection::None }
    #[must_use] pub fn direction_for(&self, column_id: &str) -> SortDirection {
        if self.column_id.as_deref() == Some(column_id) { self.direction } else { SortDirection::None }
    }
    fn to_core(&self) -> tabloxus::tablecore::SortingState {
        if self.direction == SortDirection::None { return Vec::new(); }
        self.column_id.as_ref().map(|id| vec![ColumnSort::new(id.clone(), self.direction == SortDirection::Desc)]).unwrap_or_default()
    }
    fn from_core(s: &[ColumnSort]) -> Self { s.first().map(|e| Self::new(e.id.clone(), e.direction())).unwrap_or_default() }
}

/// Column filter entry matching a column identifier to a query string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnFilter { pub column_id: String, pub value: String }

impl ColumnFilter {
    #[must_use] pub fn new(column_id: impl Into<String>, value: impl Into<String>) -> Self { Self { column_id: column_id.into(), value: value.into() } }
}

/// Horizontal cell alignment for [`DataTableColumn`] headers and cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataTableAlign { #[default] Left, Center, Right }

impl DataTableAlign {
    #[must_use] pub const fn text_class(self) -> &'static str { match self { Self::Left => "text-start", Self::Center => "text-center", Self::Right => "text-end" } }
    #[must_use] pub const fn justify_class(self) -> &'static str { match self { Self::Left => "justify-start", Self::Center => "justify-center", Self::Right => "justify-end" } }
    const fn to_column_align(self) -> ColumnAlign { match self { Self::Left => ColumnAlign::Start, Self::Center => ColumnAlign::Center, Self::Right => ColumnAlign::End } }
    const fn from_column_align(a: ColumnAlign) -> Self { match a { ColumnAlign::Start => Self::Left, ColumnAlign::Center => Self::Center, ColumnAlign::End => Self::Right } }
}

/// Row-ID extractor function pointer wrapper using [`core::ptr::fn_addr_eq`] equality.
pub struct RowIdFn<T: 'static>(pub fn(&T) -> String);

impl<T: 'static> RowIdFn<T> { #[must_use] pub fn call(&self, row: &T) -> String { (self.0)(row) } }
impl<T: 'static> Clone for RowIdFn<T> { fn clone(&self) -> Self { *self } }
impl<T: 'static> Copy for RowIdFn<T> {}
impl<T: 'static> PartialEq for RowIdFn<T> { fn eq(&self, other: &Self) -> bool { core::ptr::fn_addr_eq(self.0, other.0) } }
impl<T: 'static> Eq for RowIdFn<T> {}
impl<T: 'static> fmt::Debug for RowIdFn<T> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_tuple("RowIdFn").field(&(self.0 as usize)).finish() } }
impl<T: 'static> From<fn(&T) -> String> for RowIdFn<T> { fn from(f: fn(&T) -> String) -> Self { Self(f) } }

/// Memoization-stable cell renderer backed directly by [`tabloxus::CellRenderer`].
pub struct CellRenderer<T: 'static>(tabloxus::CellRenderer<T>);

impl<T: 'static> CellRenderer<T> {
    #[must_use] pub fn from_fn(renderer: fn(&T) -> Element) -> Self { Self(tabloxus::CellRenderer::from_row_fn(renderer)) }
    #[must_use] pub fn keyed(key: impl Into<Cow<'static, str>>, renderer: impl Fn(&T) -> Element + 'static) -> Self {
        Self(tabloxus::CellRenderer::keyed(key, move |ctx| renderer(ctx.row)))
    }
    #[must_use] pub fn new(renderer: impl Fn(&T) -> Element + 'static) -> Self {
        Self(tabloxus::CellRenderer::new(move |ctx| renderer(ctx.row)))
    }
    pub fn call(&self, row: &T) -> Element {
        let ctx = CellRenderContext { row_index: 0, row_id: "", row, column_id: "", value: CellValue::Null };
        self.0.render(&ctx)
    }
}
impl<T: 'static> Clone for CellRenderer<T> { fn clone(&self) -> Self { Self(self.0.clone()) } }
impl<T: 'static> PartialEq for CellRenderer<T> { fn eq(&self, other: &Self) -> bool { self.0 == other.0 } }
impl<T: 'static> Eq for CellRenderer<T> {}
impl<T: 'static> fmt::Debug for CellRenderer<T> { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_tuple("CellRenderer").field(&self.0).finish() } }
impl<T: 'static, F: Fn(&T) -> Element + 'static> From<F> for CellRenderer<T> {
    fn from(renderer: F) -> Self {
        if let Some(&fn_ptr) = (&renderer as &dyn Any).downcast_ref::<fn(&T) -> Element>() { return Self::from_fn(fn_ptr); }
        if std::mem::size_of::<F>() == 0 { return Self::keyed(format!("__zst:{:?}", TypeId::of::<F>()), renderer); }
        Self::new(renderer)
    }
}

/// Typed column definition for [`DataTable`].
pub struct DataTableColumn<T: 'static> {
    pub id: String, pub header: String, pub sortable: bool, pub hideable: bool, pub align: DataTableAlign,
    pub accessor_text: fn(&T) -> String, pub comparator: Option<fn(&T, &T) -> Ordering>, pub render_cell: Option<CellRenderer<T>>,
}

impl<T: 'static> Clone for DataTableColumn<T> {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), header: self.header.clone(), sortable: self.sortable, hideable: self.hideable, align: self.align, accessor_text: self.accessor_text, comparator: self.comparator, render_cell: self.render_cell.clone() }
    }
}
impl<T: 'static> PartialEq for DataTableColumn<T> { fn eq(&self, other: &Self) -> bool { self.meta_eq(other) && self.render_cell == other.render_cell } }
impl<T: 'static> Eq for DataTableColumn<T> {}
impl<T: 'static> fmt::Debug for DataTableColumn<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DataTableColumn").field("id", &self.id).field("header", &self.header).field("sortable", &self.sortable).field("hideable", &self.hideable).field("align", &self.align).field("has_comparator", &self.comparator.is_some()).field("has_render_cell", &self.render_cell.is_some()).finish()
    }
}

impl<T: 'static> DataTableColumn<T> {
    #[must_use]
    pub fn new(id: impl Into<String>, header: impl Into<String>, accessor_text: fn(&T) -> String) -> Self {
        Self { id: id.into(), header: header.into(), sortable: false, hideable: true, align: DataTableAlign::Left, accessor_text, comparator: None, render_cell: None }
    }
    #[must_use] pub fn with_sortable(mut self, sortable: bool) -> Self { self.sortable = sortable; self }
    #[must_use] pub fn with_hideable(mut self, hideable: bool) -> Self { self.hideable = hideable; self }
    #[must_use] pub fn with_align(mut self, align: DataTableAlign) -> Self { self.align = align; self }
    #[must_use] pub fn with_comparator(mut self, comparator: fn(&T, &T) -> Ordering) -> Self { self.comparator = Some(comparator); self }
    #[must_use] pub fn with_render_cell(mut self, render_cell: impl Into<CellRenderer<T>>) -> Self { self.render_cell = Some(render_cell.into()); self }

    fn meta_eq(&self, other: &Self) -> bool {
        let cmp_eq = match (self.comparator, other.comparator) {
            (Some(a), Some(b)) => core::ptr::fn_addr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        self.id == other.id && self.header == other.header && self.sortable == other.sortable
            && self.hideable == other.hideable && self.align == other.align
            && core::ptr::fn_addr_eq(self.accessor_text, other.accessor_text) && cmp_eq
    }
    fn to_column_def(&self) -> ColumnDef<T> {
        let acc = self.accessor_text;
        let mut def = ColumnDef::accessor(self.id.clone(), self.header.clone(), move |row: &T| CellValue::Text(acc(row)))
            .with_align(self.align.to_column_align()).with_sortable(self.sortable).with_hideable(self.hideable);
        if let Some(cmp) = self.comparator { def = def.with_custom_sort(cmp); }
        def
    }
    fn to_render_def(&self) -> ColumnRenderDef<T> {
        let mut def = ColumnRenderDef::new(self.id.clone());
        if let Some(ref cell) = self.render_cell { def = def.with_cell(cell.0.clone()); }
        def
    }
}

struct ProjectedRow { values: Vec<CellValue>, row_id: String }

/// Headless state container for [`DataTable`], delegating pipeline evaluation to `TableCore`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataTableState {
    pub sorting: SortingState, pub column_filters: Vec<ColumnFilter>, pub pagination: PaginationState,
    pub row_selection: RowSelectionState, pub column_visibility: ColumnVisibilityState,
}

impl DataTableState {
    #[must_use] pub fn new() -> Self { Self::default() }
    #[must_use] pub fn with_page_size(page_size: usize) -> Self { Self { pagination: PaginationState::new(0, page_size), ..Self::default() } }
    fn to_table_state(&self) -> TableState {
        TableState {
            sorting: self.sorting.to_core(),
            column_filters: self.column_filters.iter().filter(|f| !f.value.is_empty()).map(|f| CoreColumnFilter::text(f.column_id.clone(), f.value.clone())).collect(),
            global_filter: None, pagination: PaginationState::new(self.pagination.page_index, self.pagination.page_size),
            row_selection: self.row_selection.clone(), column_visibility: self.column_visibility.clone(),
        }
    }
    fn from_table_state(state: &TableState) -> Self {
        Self {
            sorting: SortingState::from_core(&state.sorting),
            column_filters: state.column_filters.iter().filter_map(|f| match &f.value { FilterValue::Text(v) if !v.is_empty() => Some(ColumnFilter::new(f.id.clone(), v.clone())), _ => None }).collect(),
            pagination: state.pagination, row_selection: state.row_selection.clone(), column_visibility: state.column_visibility.clone(),
        }
    }
    fn build_projected_core<T: 'static>(&self, data: &[T], columns: &[DataTableColumn<T>], row_id: Option<fn(&T) -> String>, skip_sort: bool) -> TableCore<ProjectedRow> {
        let rows = data.iter().enumerate().map(|(i, row)| ProjectedRow {
            values: columns.iter().map(|c| CellValue::Text((c.accessor_text)(row))).collect(),
            row_id: row_id.map_or_else(|| i.to_string(), |f| f(row)),
        }).collect();
        let defs = columns.iter().enumerate().map(|(ci, c)| ColumnDef::accessor(c.id.clone(), c.header.clone(), move |r: &ProjectedRow| r.values[ci].clone()).with_sortable(c.sortable).with_hideable(c.hideable)).collect();
        let opts = TableOptions::<ProjectedRow>::default().with_manual_sorting(skip_sort).with_row_id_extractor(|r: &ProjectedRow, _| r.row_id.clone());
        TableCore::with_initial_state(rows, defs, opts, self.to_table_state())
    }
    #[must_use] pub fn filtered_indices<T: 'static>(&self, data: &[T], columns: &[DataTableColumn<T>]) -> Vec<usize> {
        self.build_projected_core(data, columns, None, true).filtered_indices().to_vec()
    }
    #[must_use] pub fn sorted_indices<T: 'static>(&self, data: &[T], columns: &[DataTableColumn<T>]) -> Vec<usize> {
        let custom_cmp = self.sorting.is_sorted().then(|| self.sorting.column_id.as_deref()).flatten().and_then(|id| columns.iter().find(|c| c.id == id && c.sortable)).and_then(|c| c.comparator);
        if let Some(cmp) = custom_cmp {
            let mut idx = self.filtered_indices(data, columns);
            let desc = self.sorting.direction == SortDirection::Desc;
            idx.sort_by(|&a, &b| { let o = cmp(&data[a], &data[b]); if desc { o.reverse() } else { o } });
            idx
        } else {
            self.build_projected_core(data, columns, None, false).sorted_indices().to_vec()
        }
    }
    #[must_use] pub fn page_count(&self, total_rows: usize) -> usize { if total_rows == 0 { 1 } else { total_rows.div_ceil(self.pagination.page_size.max(1)) } }
    #[must_use] pub fn page_indices<T: 'static>(&self, data: &[T], columns: &[DataTableColumn<T>]) -> Vec<usize> {
        let sorted = self.sorted_indices(data, columns);
        let ps = self.pagination.page_size.max(1);
        let start = self.pagination.page_index.min(self.page_count(sorted.len()).saturating_sub(1)).saturating_mul(ps);
        let end = start.saturating_add(ps).min(sorted.len());
        if start >= sorted.len() { Vec::new() } else { sorted[start..end].to_vec() }
    }
    #[must_use] pub fn selected_count(&self) -> usize { self.row_selection.len() }
    #[must_use] pub fn filtered_selected_count<T: 'static>(&self, data: &[T], columns: &[DataTableColumn<T>], row_id: fn(&T) -> String) -> usize {
        self.build_projected_core(data, columns, Some(row_id), true).filtered_selected_count()
    }
    #[must_use] pub fn all_page_rows_selected(&self, ids: &[String]) -> bool { !ids.is_empty() && ids.iter().all(|id| self.row_selection.contains(id)) }
    #[must_use] pub fn some_page_rows_selected(&self, ids: &[String]) -> bool { !ids.is_empty() && !self.all_page_rows_selected(ids) && ids.iter().any(|id| self.row_selection.contains(id)) }
    #[must_use] pub fn is_column_visible(&self, column_id: &str) -> bool { self.column_visibility.get(column_id).copied().unwrap_or(true) }
    #[must_use] pub fn filter_value(&self, column_id: &str) -> &str { self.column_filters.iter().find(|f| f.column_id == column_id).map(|f| f.value.as_str()).unwrap_or("") }
    pub fn toggle_sort(&mut self, column_id: impl Into<String>) {
        let id = column_id.into();
        if self.sorting.column_id.as_deref() == Some(id.as_str()) {
            self.sorting.direction = self.sorting.direction.next();
            if self.sorting.direction == SortDirection::None { self.sorting.column_id = None; }
        } else { self.sorting = SortingState::new(id, SortDirection::Asc); }
        self.pagination.page_index = 0;
    }
    pub fn set_filter(&mut self, column_id: impl Into<String>, value: impl Into<String>) {
        let (id, val) = (column_id.into(), value.into());
        if val.is_empty() { self.column_filters.retain(|f| f.column_id != id); }
        else if let Some(ex) = self.column_filters.iter_mut().find(|f| f.column_id == id) { ex.value = val; }
        else { self.column_filters.push(ColumnFilter::new(id, val)); }
        self.pagination.page_index = 0;
    }
    pub fn toggle_row(&mut self, row_id: impl Into<String>) { let id = row_id.into(); if !self.row_selection.remove(&id) { self.row_selection.insert(id); } }
    pub fn set_row_selected(&mut self, row_id: impl Into<String>, selected: bool) { let id = row_id.into(); if selected { self.row_selection.insert(id); } else { self.row_selection.remove(&id); } }
    pub fn toggle_all_page_rows(&mut self, ids: &[String], select_all: bool) { for id in ids { if select_all { self.row_selection.insert(id.clone()); } else { self.row_selection.remove(id); } } }
    pub fn toggle_column_visibility(&mut self, column_id: impl Into<String>) { let id = column_id.into(); let next = !self.is_column_visible(&id); self.column_visibility.insert(id, next); }
    pub fn set_column_visibility(&mut self, column_id: impl Into<String>, visible: bool) { self.column_visibility.insert(column_id.into(), visible); }
    pub fn set_page_index(&mut self, page_index: usize, total_rows: usize) { self.pagination.page_index = page_index.min(self.page_count(total_rows).saturating_sub(1)); }
    pub fn set_page_size(&mut self, page_size: usize, total_rows: usize) { self.pagination.page_size = page_size.max(1); self.set_page_index(self.pagination.page_index, total_rows); }
    pub fn prev_page(&mut self) { self.pagination.page_index = self.pagination.page_index.saturating_sub(1); }
    pub fn next_page(&mut self, total_rows: usize) { if self.pagination.page_index + 1 < self.page_count(total_rows) { self.pagination.page_index += 1; } }
}

/// Column visibility menu entry for [`DataTableToolbar`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTableColumnVisibilityItem { pub id: String, pub label: String, pub visible: bool }

const fn dir_str(dir: Option<Direction>) -> Option<&'static str> {
    match dir { Some(Direction::Ltr) => Some("ltr"), Some(Direction::Rtl) => Some("rtl"), None => None }
}

/// Properties for [`DataTableColumnHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct DataTableColumnHeaderProps {
    #[props(into)] pub title: String,
    #[props(default = false)] pub sortable: bool,
    #[props(default)] pub sort_direction: SortDirection,
    #[props(default)] pub align: DataTableAlign,
    #[props(default)] pub on_toggle_sort: Option<EventHandler<()>>,
    #[props(default)] pub labels: Option<TableLabels>,
    #[props(default, into)] pub class: Option<String>,
}

fn header_button_class(align: DataTableAlign, class: Option<&str>) -> String {
    let offset = match align { DataTableAlign::Left => "-ms-3", DataTableAlign::Center => "", DataTableAlign::Right => "-me-3" };
    cn([offset, "h-8", align.justify_class(), class.unwrap_or_default()])
}

/// Interactive sortable column header displaying sort direction chevrons.
#[component]
pub fn DataTableColumnHeader(props: DataTableColumnHeaderProps) -> Element {
    if !props.sortable {
        let class = cn(["flex items-center", props.align.justify_class(), props.class.as_deref().unwrap_or_default()]);
        return rsx! { div { "data-slot": "data-table-column-header", class: "{class}", "{props.title}" } };
    }
    let labels = props.labels.unwrap_or_default();
    let btn = SortButtonAttrs::new(&props.title, props.sort_direction, &labels);
    let on_toggle_sort = props.on_toggle_sort;
    rsx! {
        div {
            "data-slot": "data-table-column-header", class: cn(["flex items-center", props.align.justify_class()]),
            Button {
                variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                class: header_button_class(props.align, props.class.as_deref()),
                "data-sort": "{btn.data_sort}", "aria-label": "{btn.aria_label}",
                on_click: move |_| { if let Some(h) = on_toggle_sort { h.call(()); } },
                span { "{props.title}" }
                match props.sort_direction {
                    SortDirection::Asc => rsx! { ChevronUp { class: "ms-2 size-4" } },
                    SortDirection::Desc => rsx! { ChevronDown { class: "ms-2 size-4" } },
                    SortDirection::None => rsx! { ChevronsUpDown { class: "ms-2 size-4 text-muted-foreground" } },
                }
            }
        }
    }
}

/// Properties for [`DataTableToolbar`].
#[derive(Clone, PartialEq, Props)]
pub struct DataTableToolbarProps {
    #[props(default, into)] pub filter_value: String,
    #[props(default, into)] pub filter_placeholder: Option<String>,
    #[props(default = false)] pub show_filter: bool,
    #[props(default)] pub on_filter_change: Option<EventHandler<String>>,
    #[props(default = false)] pub show_column_visibility: bool,
    #[props(default)] pub columns: Vec<DataTableColumnVisibilityItem>,
    #[props(default)] pub on_toggle_column: Option<EventHandler<String>>,
    #[props(default)] pub labels: Option<TableLabels>,
    #[props(default)] pub dir: Option<Direction>,
    #[props(default, into)] pub data_lang: Option<String>,
    #[props(default, into)] pub class: Option<String>,
}

/// Filter input and column-visibility dropdown toolbar for [`DataTable`].
#[component]
pub fn DataTableToolbar(props: DataTableToolbarProps) -> Element {
    let labels = props.labels.unwrap_or_default();
    let container_class = cn2("flex items-center gap-2 py-4", props.class.as_deref());
    let placeholder = props.filter_placeholder.unwrap_or_else(|| labels.filter_placeholder.clone());
    let columns_label = labels.columns_button.clone();
    let (on_filter, on_toggle) = (props.on_filter_change, props.on_toggle_column);
    rsx! {
        div {
            "data-slot": "data-table-toolbar", class: "{container_class}",
            if props.show_filter {
                Input {
                    r#type: "text", class: "max-w-sm", placeholder: "{placeholder}",
                    value: "{props.filter_value}", "aria-label": "{placeholder}",
                    oninput: move |evt: FormEvent| { if let Some(h) = on_filter { h.call(evt.value()); } },
                }
            }
            if props.show_column_visibility && !props.columns.is_empty() {
                DropdownMenu {
                    dir: props.dir,
                    DropdownMenuTrigger {
                        child: Some(Callback::new(move |trigger_attrs: Vec<Attribute>| {
                            let label = columns_label.clone();
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                                    class: "ms-auto", attributes: trigger_attrs,
                                    "{label}"
                                    ChevronDown { class: "ms-2 size-4" }
                                }
                            }
                        })),
                    }
                    DropdownMenuContent {
                        align: DropdownMenuAlign::End, dir: props.dir, "data-lang": props.data_lang.clone(),
                        for col in props.columns {
                            {
                                let col_id = col.id.clone();
                                let checked = if col.visible { CheckedState::Checked } else { CheckedState::Unchecked };
                                rsx! {
                                    DropdownMenuCheckboxItem {
                                        key: "{col.id}", class: "capitalize", checked: Some(checked), close_on_select: false,
                                        on_checked_change: move |_| { if let Some(h) = on_toggle { h.call(col_id.clone()); } },
                                        "{col.label}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Properties for [`DataTablePagination`].
#[derive(Clone, PartialEq, Props)]
pub struct DataTablePaginationProps {
    pub page_index: usize,
    pub page_count: usize,
    #[props(default = 0)] pub selected_count: usize,
    #[props(default = 0)] pub total_filtered_rows: usize,
    #[props(default = false)] pub show_selection_count: bool,
    #[props(default)] pub on_prev_page: Option<EventHandler<()>>,
    #[props(default)] pub on_next_page: Option<EventHandler<()>>,
    #[props(default)] pub page_size: Option<usize>,
    #[props(default)] pub page_size_options: Option<Vec<usize>>,
    #[props(default)] pub on_page_size_change: Option<EventHandler<usize>>,
    #[props(default = false)] pub show_first_last: bool,
    #[props(default)] pub on_first_page: Option<EventHandler<()>>,
    #[props(default)] pub on_last_page: Option<EventHandler<()>>,
    #[props(default)] pub labels: Option<TableLabels>,
    #[props(default)] pub dir: Option<Direction>,
    #[props(default, into)] pub data_lang: Option<String>,
    #[props(default, into)] pub class: Option<String>,
}

/// Footer pagination bar displaying selection summary, `Page X of Y`, optional
/// rows-per-page selector, and First / Previous / Next / Last navigation controls.
#[component]
pub fn DataTablePagination(props: DataTablePaginationProps) -> Element {
    let labels = props.labels.unwrap_or_default();
    let container_class = cn2("flex items-center justify-between gap-2 py-4", props.class.as_deref());
    let safe_pages = props.page_count.max(1);
    let clamped = props.page_index.min(safe_pages.saturating_sub(1));
    let (can_prev, can_next) = (clamped > 0, clamped + 1 < safe_pages);
    let summary = if props.show_selection_count {
        labels.format_rows_selected(props.selected_count, props.total_filtered_rows)
    } else {
        labels.format_rows_total(props.total_filtered_rows)
    };
    let page_text = labels.format_page_of(clamped + 1, safe_pages);
    let size_opts = props.page_size_options.filter(|o| !o.is_empty());
    let cur_size = props.page_size.or_else(|| size_opts.as_ref().map(|o| o[0])).unwrap_or(10);
    let (on_first, on_prev, on_next, on_last, on_size) = (
        props.on_first_page, props.on_prev_page, props.on_next_page, props.on_last_page, props.on_page_size_change,
    );
    rsx! {
        div {
            "data-slot": "data-table-pagination", class: "{container_class}",
            "dir": dir_str(props.dir), "data-lang": props.data_lang.clone(),
            div { "data-slot": "data-table-selection-summary", class: "flex-1 text-sm text-muted-foreground", "{summary}" }
            div {
                class: "flex items-center gap-2",
                if let Some(options) = size_opts {
                    div {
                        class: "flex items-center gap-2",
                        span { class: "text-sm font-medium", "{labels.rows_per_page}" }
                        select {
                            "data-slot": "data-table-page-size", "aria-label": "{labels.rows_per_page}",
                            class: "h-8 rounded-md border bg-background px-2 text-sm", value: "{cur_size}",
                            onchange: move |evt: FormEvent| { if let Ok(v) = evt.value().parse::<usize>() && let Some(h) = on_size { h.call(v); } },
                            for size in options { option { key: "{size}", value: "{size}", selected: cur_size == size, "{size}" } }
                        }
                    }
                }
                div { "data-slot": "data-table-page-indicator", class: "text-sm font-medium", "{page_text}" }
                if props.show_first_last {
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: !can_prev, "aria-label": "{labels.first_page}", on_click: move |_| { if let Some(h) = on_first { h.call(()); } }, "{labels.first_page}" }
                }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: !can_prev, on_click: move |_| { if let Some(h) = on_prev { h.call(()); } }, ChevronLeft { class: "cn-rtl-flip size-4" } "{labels.previous_page}" }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: !can_next, on_click: move |_| { if let Some(h) = on_next { h.call(()); } }, "{labels.next_page}" ChevronRight { class: "cn-rtl-flip size-4" } }
                if props.show_first_last {
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, disabled: !can_next, "aria-label": "{labels.last_page}", on_click: move |_| { if let Some(h) = on_last { h.call(()); } }, "{labels.last_page}" }
                }
            }
        }
    }
}

/// Properties for [`DataTable`].
#[derive(Clone, PartialEq, Props)]
pub struct DataTableProps<T: Clone + PartialEq + 'static> {
    pub data: Vec<T>,
    pub columns: Vec<DataTableColumn<T>>,
    #[props(into)] pub row_id: RowIdFn<T>,
    #[props(default)] pub state: Option<Signal<DataTableState>>,
    #[props(default, into)] pub filter_column: Option<String>,
    #[props(default, into)] pub filter_placeholder: Option<String>,
    #[props(default = false)] pub enable_row_selection: bool,
    #[props(default = false)] pub enable_column_visibility: bool,
    #[props(default = true)] pub enable_pagination: bool,
    #[props(default = 10)] pub page_size: usize,
    #[props(default)] pub page_size_options: Option<Vec<usize>>,
    #[props(default = false)] pub show_first_last: bool,
    #[props(default, into)] pub empty_message: Option<String>,
    #[props(default)] pub labels: Option<TableLabels>,
    #[props(default)] pub dir: Option<Direction>,
    #[props(default, into)] pub data_lang: Option<String>,
    #[props(default, into)] pub class: Option<String>,
    #[props(default)] pub on_row_selection_change: Option<EventHandler<RowSelectionState>>,
    #[props(default)] pub on_sorting_change: Option<EventHandler<SortingState>>,
    #[props(default)] pub on_column_filters_change: Option<EventHandler<Vec<ColumnFilter>>>,
    #[props(default)] pub on_pagination_change: Option<EventHandler<PaginationState>>,
    #[props(default)] pub on_column_visibility_change: Option<EventHandler<ColumnVisibilityState>>,
}

struct SyncedProps<T: 'static> {
    data: Vec<T>, columns: Vec<DataTableColumn<T>>, row_id: RowIdFn<T>,
    enable_pagination: bool, enable_row_selection: bool, last_controlled_state: Option<DataTableState>,
}

fn build_table_options<T: 'static>(row_id: RowIdFn<T>, enable_pagination: bool, enable_row_selection: bool) -> TableOptions<T> {
    let id_fn = row_id.0;
    TableOptions::default().with_enable_multi_sort(false).with_enable_row_selection(enable_row_selection)
        .with_manual_pagination(!enable_pagination).with_row_id_extractor(move |row: &T, _| id_fn(row))
}

/// Interactive data table backed by `tabloxus` / `tablecore` single-pass `PipelineCache`.
#[component]
pub fn DataTable<T: Clone + PartialEq + 'static>(props: DataTableProps<T>) -> Element {
    let syncing = use_hook(|| Rc::new(Cell::new(false)));
    let synced = use_hook(|| Rc::new(RefCell::new(SyncedProps {
        data: props.data.clone(), columns: props.columns.clone(), row_id: props.row_id,
        enable_pagination: props.enable_pagination, enable_row_selection: props.enable_row_selection,
        last_controlled_state: props.state.map(|s| s.peek().clone()),
    })));
    let table = use_table_with(
        || {
            let init_state = props.state.map_or_else(
                || TableState { pagination: PaginationState::new(0, props.page_size), ..TableState::default() },
                |s| s.peek().to_table_state(),
            );
            let cols = props.columns.iter().map(DataTableColumn::to_column_def).collect();
            TableCore::with_initial_state(props.data.clone(), cols, build_table_options(props.row_id, props.enable_pagination, props.enable_row_selection), init_state)
        },
        |rt| {
            rt.with_renderers(props.columns.iter().map(DataTableColumn::to_render_def));
            if props.state.is_none() { rt.sync_default_page_size(props.page_size); }
        },
    );

    // Wire callbacks strictly after RefCell borrows drop inside TableRuntime.
    let mut cbs = TableCallbacks::new();
    if let Some(h) = props.on_sorting_change { let f = Rc::clone(&syncing); cbs = cbs.with_on_sorting_change(move |n| if !f.get() { h.call(SortingState::from_core(&n)); }); }
    if let Some(h) = props.on_column_filters_change {
        let f = Rc::clone(&syncing);
        cbs = cbs.with_on_column_filters_change(move |n| if !f.get() {
            h.call(n.into_iter().filter_map(|x| match x.value { FilterValue::Text(v) if !v.is_empty() => Some(ColumnFilter::new(x.id, v)), _ => None }).collect());
        });
    }
    if let Some(h) = props.on_pagination_change { let f = Rc::clone(&syncing); cbs = cbs.with_on_pagination_change(move |n| if !f.get() { h.call(n); }); }
    if let Some(h) = props.on_row_selection_change { let f = Rc::clone(&syncing); cbs = cbs.with_on_row_selection_change(move |n| if !f.get() { h.call(n); }); }
    if let Some(h) = props.on_column_visibility_change { let f = Rc::clone(&syncing); cbs = cbs.with_on_column_visibility_change(move |n| if !f.get() { h.call(n); }); }
    if let Some(ext_sig) = props.state {
        let (f, sref) = (Rc::clone(&syncing), Rc::clone(&synced));
        cbs = cbs.with_on_state_change(move |next_state| {
            if f.get() { return; }
            let next_dt = DataTableState::from_table_state(&next_state);
            sref.borrow_mut().last_controlled_state = Some(next_dt.clone());
            let mut sig = ext_sig;
            sig.set(next_dt);
        });
    }
    table.set_callbacks(cbs);

    // Change-detected prop synchronization (never writes to external Signal during render).
    let (d_chg, cm_chg, rc_chg, o_chg) = {
        let mut p = synced.borrow_mut();
        let d = p.data != props.data;
        let cm = p.columns.len() != props.columns.len() || p.columns.iter().zip(&props.columns).any(|(a, b)| !a.meta_eq(b));
        let rc = cm || p.columns.iter().zip(&props.columns).any(|(a, b)| a.render_cell != b.render_cell);
        let o = p.row_id != props.row_id || p.enable_pagination != props.enable_pagination || p.enable_row_selection != props.enable_row_selection;
        if d { p.data = props.data.clone(); }
        if rc { p.columns = props.columns.clone(); }
        if o { p.row_id = props.row_id; p.enable_pagination = props.enable_pagination; p.enable_row_selection = props.enable_row_selection; }
        (d, cm, rc, o)
    };
    syncing.set(true);
    if d_chg || cm_chg || o_chg {
        let new_data = d_chg.then(|| props.data.clone());
        let new_cols = cm_chg.then(|| props.columns.iter().map(DataTableColumn::to_column_def).collect());
        let new_opts = o_chg.then(|| build_table_options(props.row_id, props.enable_pagination, props.enable_row_selection));
        table.batch(|core| {
            if let Some(o) = new_opts { core.set_options(o); }
            if let Some(c) = new_cols { core.set_columns(c); }
            if let Some(d) = new_data { core.set_data(d); }
        });
    }
    if rc_chg { table.register_renderers(props.columns.iter().map(DataTableColumn::to_render_def)); }
    if let Some(ext_sig) = props.state {
        let ext_snap = ext_sig.read().clone();
        let changed = {
            let mut p = synced.borrow_mut();
            if p.last_controlled_state.as_ref() != Some(&ext_snap) { p.last_controlled_state = Some(ext_snap.clone()); true } else { false }
        };
        if changed { table.sync_controlled_state(ext_snap.to_table_state()); }
    } else {
        table.sync_default_page_size(props.page_size);
    }
    syncing.set(false);

    let (labels, data_lang) = (props.labels.unwrap_or_default(), props.data_lang);
    let (header_groups, visible_cols, visible_row_indices) = (table.header_groups(), table.visible_leaf_columns_meta(), table.page_indices());
    let (total_filtered, page_count, current_page_index, current_page_size, filtered_selected) = (
        table.filtered_row_count(), table.display_page_count().unwrap_or(1), table.page_index(), table.page_size(), table.filtered_selected_count(),
    );
    let select_all = table.select_all_checkbox_attrs(&labels);
    let header_checked = if select_all.checked { CheckedState::Checked } else if select_all.indeterminate { CheckedState::Indeterminate } else { CheckedState::Unchecked };
    let toolbar_columns: Vec<DataTableColumnVisibilityItem> = table.leaf_columns_meta().into_iter().filter(|c| c.can_hide)
        .map(|c| DataTableColumnVisibilityItem { id: c.id, label: c.header, visible: c.is_visible }).collect();
    let show_toolbar = props.filter_column.is_some() || (props.enable_column_visibility && !toolbar_columns.is_empty());
    let filter_value = props.filter_column.as_deref().and_then(|id| table.column_filter_value(id))
        .map(|v| match v { FilterValue::Text(s) => s, other => format!("{other:?}") }).unwrap_or_default();
    let filter_col = props.filter_column.clone();
    let total_col_span = visible_cols.len().saturating_add(usize::from(props.enable_row_selection)).max(1);
    let empty_message = props.empty_message.unwrap_or_else(|| labels.empty_message.clone());
    let wrapper_class = cn2("w-full", props.class.as_deref());

    rsx! {
        div {
            "data-slot": "data-table", class: "{wrapper_class}", "dir": dir_str(props.dir), "data-lang": data_lang.clone(),
            if show_toolbar {
                DataTableToolbar {
                    filter_value, filter_placeholder: props.filter_placeholder, show_filter: props.filter_column.is_some(),
                    on_filter_change: move |next: String| {
                        if let Some(ref col_id) = filter_col {
                            if next.is_empty() { table.clear_column_filter(col_id); } else { table.set_column_filter(col_id, FilterValue::Text(next)); }
                        }
                    },
                    show_column_visibility: props.enable_column_visibility, columns: toolbar_columns,
                    on_toggle_column: move |col_id: String| { table.toggle_column_visibility(&col_id, None); },
                    labels: Some(labels.clone()), dir: props.dir, data_lang: data_lang.clone(),
                }
            }
            div {
                "data-slot": "data-table-frame", class: "overflow-hidden rounded-md border",
                Table {
                    TableHeader {
                        for group in header_groups.iter() {
                            TableRow {
                                key: "{group.id}",
                                if props.enable_row_selection {
                                    TableHead {
                                        has_checkbox: true, class: "w-10", scope: "col",
                                        Checkbox {
                                            checked: Some(header_checked), disabled: select_all.disabled, "aria-label": "{select_all.aria_label}",
                                            on_checked_change: move |next: CheckedState| { table.toggle_all_page_rows_selected(Some(next == CheckedState::Checked)); },
                                        }
                                    }
                                }
                                for header in group.headers.iter() {
                                    {
                                        let th = table.th_attrs(header);
                                        let col_id = header.column_id.clone();
                                        let align = DataTableAlign::from_column_align(header.align);
                                        let (can_sort, sort_dir) = (table.can_sort_column(&col_id), table.column_sort_direction(&col_id));
                                        rsx! {
                                            TableHead {
                                                key: "{header.id}", class: align.text_class(), scope: "{th.scope}", "aria-sort": th.aria_sort,
                                                DataTableColumnHeader {
                                                    title: header.header.clone(), sortable: can_sort, sort_direction: sort_dir, align, labels: Some(labels.clone()),
                                                    on_toggle_sort: move |_| { table.toggle_sort(&col_id, None, false); },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    TableBody {
                        if visible_row_indices.is_empty() {
                            TableRow { TableCell { colspan: "{total_col_span}", class: "h-24 text-center text-muted-foreground", "{empty_message}" } }
                        } else {
                            for data_idx in visible_row_indices.into_iter() {
                                {
                                    let row_key = table.row_id(data_idx).unwrap_or_default();
                                    let (row_attrs, row_cb) = (table.row_attrs(&row_key), table.row_checkbox_attrs(data_idx, &labels));
                                    let checked = if row_cb.checked { CheckedState::Checked } else { CheckedState::Unchecked };
                                    let row_id_cb = row_key.clone();
                                    rsx! {
                                        TableRow {
                                            key: "{row_key}", "data-state": row_attrs.data_state,
                                            if props.enable_row_selection {
                                                TableCell {
                                                    has_checkbox: true, class: "w-10",
                                                    Checkbox {
                                                        checked: Some(checked), disabled: row_cb.disabled, "aria-label": "{row_cb.aria_label}",
                                                        on_checked_change: move |next: CheckedState| { table.set_row_selected(&row_id_cb, next == CheckedState::Checked); },
                                                    }
                                                }
                                            }
                                            for col in visible_cols.iter() {
                                                TableCell { key: "{col.id}", class: DataTableAlign::from_column_align(col.align).text_class(), {table.render_cell(data_idx, &col.id)} }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if props.enable_pagination {
                DataTablePagination {
                    page_index: current_page_index, page_count, selected_count: filtered_selected, total_filtered_rows: total_filtered,
                    show_selection_count: props.enable_row_selection, page_size: Some(current_page_size),
                    page_size_options: props.page_size_options, show_first_last: props.show_first_last,
                    on_first_page: move |_| { table.first_page(); }, on_prev_page: move |_| { table.previous_page(); },
                    on_next_page: move |_| { table.next_page(); }, on_last_page: move |_| { table.last_page(); },
                    on_page_size_change: move |sz: usize| { table.set_page_size(sz); },
                    labels: Some(labels), dir: props.dir, data_lang: data_lang.clone(),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Payment { id: &'static str, email: &'static str, status: &'static str, amount_cents: u32 }
    fn payment_id(r: &Payment) -> String { r.id.to_string() }
    fn alt_id(r: &Payment) -> String { format!("alt-{}", r.id) }
    fn payment_email(r: &Payment) -> String { r.email.to_string() }
    fn payment_status(r: &Payment) -> String { r.status.to_string() }
    fn payment_amount_text(r: &Payment) -> String { format!("${}.{:02}", r.amount_cents / 100, r.amount_cents % 100) }
    fn compare_amount(a: &Payment, b: &Payment) -> Ordering { a.amount_cents.cmp(&b.amount_cents) }
    fn compare_amount_rev(a: &Payment, b: &Payment) -> Ordering { b.amount_cents.cmp(&a.amount_cents) }
    fn render_status_cell(r: &Payment) -> Element { rsx! { span { class: "capitalize", "{r.status}" } } }
    fn render_email_cell(r: &Payment) -> Element { rsx! { span { "{r.email}" } } }

    fn sample_payments() -> Vec<Payment> {
        vec![
            Payment { id: "pay-1", email: "ken99@example.com", status: "success", amount_cents: 31600 },
            Payment { id: "pay-2", email: "abe45@example.com", status: "success", amount_cents: 24200 },
            Payment { id: "pay-3", email: "monserrat44@example.com", status: "processing", amount_cents: 83700 },
            Payment { id: "pay-4", email: "silas22@example.com", status: "failed", amount_cents: 72100 },
            Payment { id: "pay-5", email: "carmella@example.com", status: "pending", amount_cents: 12500 },
        ]
    }
    fn sample_columns() -> Vec<DataTableColumn<Payment>> {
        vec![
            DataTableColumn::new("status", "Status", payment_status).with_render_cell(render_status_cell),
            DataTableColumn::new("email", "Email", payment_email).with_sortable(true),
            DataTableColumn::new("amount", "Amount", payment_amount_text).with_sortable(true).with_align(DataTableAlign::Right).with_comparator(compare_amount),
        ]
    }
    fn arabic_labels() -> TableLabels {
        TableLabels {
            filter_placeholder: "تصفية...".into(), columns_button: "الأعمدة".into(), empty_message: "لا توجد نتائج.".into(),
            sort_asc: "تصاعدي".into(), sort_desc: "تنازلي".into(), sort_clear: "مسح الفرز".into(), hide_column: "إخفاء".into(),
            select_all_label: "تحديد الكل".into(), select_row_template: "تحديد الصف {id}".into(),
            sort_column_template: "فرز حسب {column}".into(), rows_selected_template: "تم تحديد {selected} من {total}".into(),
            rows_total_template: "إجمالي {total}".into(), page_of_template: "صفحة {page} من {pages}".into(),
            rows_per_page: "صفوف لكل صفحة".into(), first_page: "الأولى".into(), previous_page: "السابق".into(),
            next_page: "التالي".into(), last_page: "الأخيرة".into(), clear_filters: "مسح التصفية".into(), no_facet_results: "لا توجد نتائج".into(),
        }
    }
    fn snapshot_dom(mut dom: VirtualDom) -> (Vec<(String, String)>, Vec<String>) {
        let mut muts = dioxus::core::Mutations::default();
        dom.rebuild(&mut muts);
        dom.render_immediate(&mut muts);
        let (mut attrs, mut texts) = (Vec::new(), Vec::new());
        for edit in &muts.edits {
            match edit {
                dioxus::core::Mutation::SetAttribute { name, value, .. } => {
                    let v = match value {
                        dioxus::core::AttributeValue::Text(t) => t.clone(),
                        dioxus::core::AttributeValue::Bool(b) => b.to_string(),
                        dioxus::core::AttributeValue::Int(i) => i.to_string(),
                        dioxus::core::AttributeValue::None => continue,
                        _ => String::new(),
                    };
                    attrs.push((name.clone(), v));
                }
                dioxus::core::Mutation::CreateText { value } | dioxus::core::Mutation::SetText { value } => texts.push(value.clone()),
                _ => {}
            }
        }
        (attrs, texts)
    }

    #[test]
    fn d1_d3_pipeline_sort_guard_filter_pagination_and_duplicate_ids() {
        assert_eq!((SortDirection::None.aria_sort_attr(), SortDirection::Asc.aria_sort_attr(), SortDirection::Desc.aria_sort_attr()), (None, Some("ascending"), Some("descending")));
        assert_eq!(SortDirection::None.data_sort_attr(), "none");
        let (data, cols) = (sample_payments(), sample_columns());
        let mut st = DataTableState::with_page_size(2);
        st.set_filter("email", "MONSERRAT");
        assert_eq!(st.filtered_indices(&data, &cols), vec![2]);
        st.set_filter("email", "");
        st.sorting = SortingState::new("status", SortDirection::Asc);
        assert_eq!(st.sorted_indices(&data, &cols), vec![0, 1, 2, 3, 4]);
        st.toggle_sort("email");
        assert_eq!(st.sorted_indices(&data, &cols), vec![1, 4, 0, 2, 3]);
        st.toggle_sort("amount");
        assert_eq!(st.sorted_indices(&data, &cols), vec![4, 1, 0, 3, 2]);
        assert_eq!(st.page_indices(&data, &cols), vec![4, 1]);
        let dup = vec![
            Payment { id: "dup", email: "a@x.com", status: "ok", amount_cents: 100 },
            Payment { id: "dup", email: "b@x.com", status: "ok", amount_cents: 200 },
            Payment { id: "dup#2", email: "c@x.com", status: "ok", amount_cents: 300 },
        ];
        let core = TableCore::new(dup, cols.iter().map(DataTableColumn::to_column_def).collect(), build_table_options(RowIdFn(payment_id), true, true));
        assert_eq!((core.row_id(0), core.row_id(1), core.row_id(2)), (Some("dup"), Some("dup#3"), Some("dup#2")));
    }

    #[test]
    fn d2_fn_addr_eq_on_row_id_column_and_cell_renderer() {
        assert_eq!(RowIdFn(payment_id), RowIdFn(payment_id));
        assert_ne!(RowIdFn(payment_id), RowIdFn(alt_id));
        let a = DataTableColumn::new("email", "Email", payment_email).with_sortable(true);
        let b = DataTableColumn::new("email", "Email", payment_status).with_sortable(true);
        let c = DataTableColumn::new("email", "Email", payment_email).with_sortable(true).with_comparator(compare_amount);
        let d = DataTableColumn::new("email", "Email", payment_email).with_sortable(true).with_comparator(compare_amount_rev);
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert_ne!(c, d);
        let (fn_a, fn_b): (fn(&Payment) -> Element, fn(&Payment) -> Element) = (render_status_cell, render_email_cell);
        assert_eq!(CellRenderer::from(fn_a), CellRenderer::from_fn(render_status_cell));
        assert_ne!(CellRenderer::from(fn_a), CellRenderer::from(fn_b));
        assert_eq!(CellRenderer::keyed("k", |r: &Payment| rsx! { "{r.id}" }), CellRenderer::keyed("k", |r: &Payment| rsx! { "{r.email}" }));
        let cl = CellRenderer::new(|r: &Payment| rsx! { "{r.status}" });
        assert_eq!(cl, cl.clone());
        assert_ne!(cl, CellRenderer::from(fn_a));
    }

    #[test]
    fn d4_d5_aria_sort_row_state_empty_select_all_and_arabic_i18n() {
        let (attrs, _) = snapshot_dom(VirtualDom::new(|| {
            // pay-2 ("abe45@example.com") is row 0 on page 1 when sorted by email ascending.
            let state = use_signal(|| { let mut s = DataTableState::with_page_size(2); s.toggle_row("pay-2"); s.toggle_sort("email"); s });
            rsx! {
                DataTable::<Payment> {
                    data: sample_payments(), columns: sample_columns(), row_id: RowIdFn(payment_id),
                    state: Some(state), filter_column: "email", enable_row_selection: true, enable_column_visibility: true, page_size: 2,
                }
            }
        }));
        assert!(attrs.iter().any(|(k, v)| k == "scope" && v == "col"));
        assert!(attrs.iter().any(|(k, v)| k == "aria-sort" && v == "ascending"));
        assert!(!attrs.iter().any(|(k, v)| k == "aria-sort" && v == "none"));
        assert!(attrs.iter().any(|(k, v)| k == "data-sort" && v == "ascending"));
        assert!(attrs.iter().any(|(k, v)| k == "data-sort" && v == "none"));
        assert!(attrs.iter().any(|(k, v)| k == "data-state" && v == "selected"));
        assert!(!attrs.iter().any(|(k, v)| k == "data-state" && v == "unselected"));
        assert!(attrs.iter().any(|(k, v)| k == "class" && v.contains("cn-rtl-flip")));

        let (ar_attrs, ar_texts) = snapshot_dom(VirtualDom::new(|| rsx! {
            DataTable::<Payment> {
                data: Vec::<Payment>::new(), columns: sample_columns(), row_id: RowIdFn(payment_id),
                filter_column: "email", enable_row_selection: true, enable_column_visibility: true,
                enable_pagination: true, labels: Some(arabic_labels()), dir: Some(Direction::Rtl), data_lang: "ar",
            }
        }));
        assert!(ar_attrs.iter().any(|(k, v)| k == "disabled" && (v == "true" || v.is_empty())));
        assert!(ar_attrs.iter().any(|(k, v)| k == "placeholder" && v == "تصفية..."));
        assert!(ar_texts.iter().any(|t| t.contains("لا توجد نتائج.")));
        assert!(ar_texts.iter().any(|t| t.contains("السابق")));
        assert!(ar_texts.iter().any(|t| t.contains("التالي")));
        let rendered: Vec<&str> = ar_texts.iter().map(String::as_str)
            .chain(ar_attrs.iter().filter(|(k, _)| matches!(k.as_str(), "aria-label" | "placeholder")).map(|(_, v)| v.as_str()))
            .collect();
        for forbidden in ["Filter...", "Columns", "Previous", "Next", "Page ", "row(s)", "Select "] {
            assert!(!rendered.iter().any(|s| s.contains(forbidden)), "English leak `{forbidden}`: {rendered:?}");
        }
    }
}
