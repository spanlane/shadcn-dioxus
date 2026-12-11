//! Pure-Rust headless state engine and styled components for interactive data tables.
//!
//! Composes [`Table`], [`Input`], [`Button`], [`Checkbox`], [`DropdownMenu`], and
//! Lucide icons with zero JavaScript or external table crate dependencies.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::icons::{ChevronDown, ChevronLeft, ChevronRight, ChevronUp, ChevronsUpDown};
use crate::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::ui::checkbox::{Checkbox, CheckedState};
use crate::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuAlign, DropdownMenuCheckboxItem, DropdownMenuContent,
    DropdownMenuTrigger,
};
use crate::ui::input::Input;
use crate::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use crate::utils::{cn, cn2};

/// Sorting direction for a [`DataTableColumn`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortDirection {
    /// No active sort ordering.
    #[default]
    None,
    /// Ascending sort ordering (`aria-sort="ascending"`).
    Asc,
    /// Descending sort ordering (`aria-sort="descending"`).
    Desc,
}

impl SortDirection {
    /// Cycles `None -> Asc -> Desc -> None`.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::None => Self::Asc,
            Self::Asc => Self::Desc,
            Self::Desc => Self::None,
        }
    }

    /// Returns the WAI-ARIA `aria-sort` attribute value.
    #[must_use]
    pub const fn aria_sort(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Asc => "ascending",
            Self::Desc => "descending",
        }
    }
}

/// Active single-column sort state for [`DataTableState`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SortingState {
    /// Identifier of the currently sorted column, if any.
    pub column_id: Option<String>,
    /// Active sort direction.
    pub direction: SortDirection,
}

impl SortingState {
    /// Creates a new [`SortingState`] for a column and direction.
    #[must_use]
    pub fn new(column_id: impl Into<String>, direction: SortDirection) -> Self {
        if direction == SortDirection::None {
            Self::default()
        } else {
            Self {
                column_id: Some(column_id.into()),
                direction,
            }
        }
    }

    /// Returns `true` when an active column sort is applied.
    #[must_use]
    pub fn is_sorted(&self) -> bool {
        self.column_id.is_some() && self.direction != SortDirection::None
    }

    /// Returns the [`SortDirection`] for `column_id`.
    #[must_use]
    pub fn direction_for(&self, column_id: &str) -> SortDirection {
        if self.column_id.as_deref() == Some(column_id) {
            self.direction
        } else {
            SortDirection::None
        }
    }
}

/// Column filter entry matching a column identifier to a query string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnFilter {
    /// Target column identifier.
    pub column_id: String,
    /// Case-insensitive substring query.
    pub value: String,
}

impl ColumnFilter {
    /// Creates a new [`ColumnFilter`].
    #[must_use]
    pub fn new(column_id: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            column_id: column_id.into(),
            value: value.into(),
        }
    }
}

/// Pagination state tracking the active zero-based page index and page size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaginationState {
    /// Zero-based active page index.
    pub page_index: usize,
    /// Maximum number of rows rendered per page (clamped to at least `1`).
    pub page_size: usize,
}

impl Default for PaginationState {
    fn default() -> Self {
        Self {
            page_index: 0,
            page_size: 10,
        }
    }
}

impl PaginationState {
    /// Creates a new [`PaginationState`] with a page size clamped to at least `1`.
    #[must_use]
    pub const fn new(page_index: usize, page_size: usize) -> Self {
        Self {
            page_index,
            page_size: if page_size == 0 { 1 } else { page_size },
        }
    }
}

/// Set of selected row identifiers.
pub type RowSelectionState = BTreeSet<String>;

/// Map of column identifiers to visibility booleans (`true` = visible).
pub type ColumnVisibilityState = BTreeMap<String, bool>;

/// Horizontal cell alignment for [`DataTableColumn`] headers and cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DataTableAlign {
    /// Left-aligned content.
    #[default]
    Left,
    /// Center-aligned content.
    Center,
    /// Right-aligned content.
    Right,
}

impl DataTableAlign {
    /// Returns the Tailwind logical text alignment utility for this alignment.
    #[must_use]
    pub const fn text_class(self) -> &'static str {
        match self {
            Self::Left => "text-start",
            Self::Center => "text-center",
            Self::Right => "text-end",
        }
    }

    /// Returns the Tailwind flex justification utility for this alignment.
    #[must_use]
    pub const fn justify_class(self) -> &'static str {
        match self {
            Self::Left => "justify-start",
            Self::Center => "justify-center",
            Self::Right => "justify-end",
        }
    }
}

/// Wrapper around a row-ID extractor function pointer for [`DataTableProps`].
///
/// Implements [`PartialEq`] without comparing function pointer addresses so
/// Dioxus `#[derive(Props, Clone, PartialEq)]` compiles without warnings.
pub struct RowIdFn<T: 'static>(pub fn(&T) -> String);

impl<T: 'static> RowIdFn<T> {
    /// Extracts the stable row identifier for `row`.
    #[must_use]
    pub fn call(&self, row: &T) -> String {
        (self.0)(row)
    }
}

impl<T: 'static> Clone for RowIdFn<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for RowIdFn<T> {}

impl<T: 'static> PartialEq for RowIdFn<T> {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl<T: 'static> Eq for RowIdFn<T> {}

impl<T: 'static> fmt::Debug for RowIdFn<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RowIdFn(..)")
    }
}

impl<T: 'static> From<fn(&T) -> String> for RowIdFn<T> {
    fn from(f: fn(&T) -> String) -> Self {
        Self(f)
    }
}

/// Reference-counted cell renderer supporting both closures and plain function pointers
/// for [`DataTableColumn::render_cell`].
pub struct CellRenderer<T: 'static>(Rc<dyn Fn(&T) -> Element>);

impl<T: 'static> CellRenderer<T> {
    /// Wraps any `'static` rendering closure or function pointer.
    #[must_use]
    pub fn new(renderer: impl Fn(&T) -> Element + 'static) -> Self {
        Self(Rc::new(renderer))
    }

    /// Renders the cell for `row`.
    pub fn call(&self, row: &T) -> Element {
        (self.0)(row)
    }
}

impl<T: 'static> Clone for CellRenderer<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T: 'static> PartialEq for CellRenderer<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl<T: 'static> Eq for CellRenderer<T> {}

impl<T: 'static> fmt::Debug for CellRenderer<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CellRenderer(..)")
    }
}

impl<T: 'static, F> From<F> for CellRenderer<T>
where
    F: Fn(&T) -> Element + 'static,
{
    fn from(renderer: F) -> Self {
        Self::new(renderer)
    }
}

/// Typed column definition for [`DataTable`].
pub struct DataTableColumn<T: 'static> {
    /// Unique column identifier used for sorting, filtering, and visibility.
    pub id: String,
    /// Display header label.
    pub header: String,
    /// Enables interactive column sorting when `true`.
    pub sortable: bool,
    /// Allows toggling column visibility in the toolbar dropdown when `true`.
    pub hideable: bool,
    /// Horizontal alignment for header and body cells.
    pub align: DataTableAlign,
    /// Plain-text accessor used for filtering, default sorting, and default cell rendering.
    pub accessor_text: fn(&T) -> String,
    /// Optional typed comparator used when sorting this column.
    pub comparator: Option<fn(&T, &T) -> Ordering>,
    /// Optional custom cell renderer overriding the default plain-text cell.
    pub render_cell: Option<CellRenderer<T>>,
}

impl<T: 'static> Clone for DataTableColumn<T> {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            header: self.header.clone(),
            sortable: self.sortable,
            hideable: self.hideable,
            align: self.align,
            accessor_text: self.accessor_text,
            comparator: self.comparator,
            render_cell: self.render_cell.clone(),
        }
    }
}

impl<T: 'static> PartialEq for DataTableColumn<T> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.header == other.header
            && self.sortable == other.sortable
            && self.hideable == other.hideable
            && self.align == other.align
            && self.render_cell == other.render_cell
    }
}

impl<T: 'static> Eq for DataTableColumn<T> {}

impl<T: 'static> fmt::Debug for DataTableColumn<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DataTableColumn")
            .field("id", &self.id)
            .field("header", &self.header)
            .field("sortable", &self.sortable)
            .field("hideable", &self.hideable)
            .field("align", &self.align)
            .field("has_comparator", &self.comparator.is_some())
            .field("has_render_cell", &self.render_cell.is_some())
            .finish()
    }
}

impl<T: 'static> DataTableColumn<T> {
    /// Creates a new column definition with `sortable = false`, `hideable = true`,
    /// and `align = DataTableAlign::Left`.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        header: impl Into<String>,
        accessor_text: fn(&T) -> String,
    ) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            sortable: false,
            hideable: true,
            align: DataTableAlign::Left,
            accessor_text,
            comparator: None,
            render_cell: None,
        }
    }

    /// Sets whether this column can be sorted.
    #[must_use]
    pub fn with_sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Sets whether this column can be hidden via the column visibility menu.
    #[must_use]
    pub fn with_hideable(mut self, hideable: bool) -> Self {
        self.hideable = hideable;
        self
    }

    /// Sets the horizontal alignment for header and body cells.
    #[must_use]
    pub fn with_align(mut self, align: DataTableAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets a custom comparator used when sorting this column.
    #[must_use]
    pub fn with_comparator(mut self, comparator: fn(&T, &T) -> Ordering) -> Self {
        self.comparator = Some(comparator);
        self
    }

    /// Sets a custom cell renderer (closure, function pointer, or [`CellRenderer`]) for this column.
    #[must_use]
    pub fn with_render_cell(mut self, render_cell: impl Into<CellRenderer<T>>) -> Self {
        self.render_cell = Some(render_cell.into());
        self
    }
}

/// Pure-Rust headless state container for [`DataTable`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataTableState {
    /// Active sort column and direction.
    pub sorting: SortingState,
    /// Active column substring filters.
    pub column_filters: Vec<ColumnFilter>,
    /// Active pagination index and page size.
    pub pagination: PaginationState,
    /// Set of selected row identifiers.
    pub row_selection: RowSelectionState,
    /// Explicit column visibility overrides (`false` hides a column).
    pub column_visibility: ColumnVisibilityState,
}

impl DataTableState {
    /// Creates a default [`DataTableState`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a [`DataTableState`] initialized with `page_size` (clamped to at least `1`).
    #[must_use]
    pub fn with_page_size(page_size: usize) -> Self {
        Self {
            pagination: PaginationState::new(0, page_size),
            ..Self::default()
        }
    }

    /// Returns row indices matching all active non-empty [`ColumnFilter`] entries.
    #[must_use]
    pub fn filtered_indices<T: 'static>(
        &self,
        data: &[T],
        columns: &[DataTableColumn<T>],
    ) -> Vec<usize> {
        let active_filters: Vec<(&DataTableColumn<T>, String)> = self
            .column_filters
            .iter()
            .filter(|filter| !filter.value.is_empty())
            .filter_map(|filter| {
                columns
                    .iter()
                    .find(|col| col.id == filter.column_id)
                    .map(|col| (col, filter.value.to_lowercase()))
            })
            .collect();

        if active_filters.is_empty() {
            return (0..data.len()).collect();
        }

        data.iter()
            .enumerate()
            .filter_map(|(idx, row)| {
                let matches_all = active_filters
                    .iter()
                    .all(|(col, needle)| (col.accessor_text)(row).to_lowercase().contains(needle));
                matches_all.then_some(idx)
            })
            .collect()
    }

    /// Returns filtered row indices ordered according to [`Self::sorting`].
    #[must_use]
    pub fn sorted_indices<T: 'static>(
        &self,
        data: &[T],
        columns: &[DataTableColumn<T>],
    ) -> Vec<usize> {
        let mut indices = self.filtered_indices(data, columns);

        if self.sorting.direction == SortDirection::None {
            return indices;
        }

        let Some(column_id) = self.sorting.column_id.as_deref() else {
            return indices;
        };

        let Some(col) = columns.iter().find(|c| c.id == column_id) else {
            return indices;
        };

        let descending = self.sorting.direction == SortDirection::Desc;
        indices.sort_by(|&a, &b| {
            let ordering = if let Some(comparator) = col.comparator {
                comparator(&data[a], &data[b])
            } else {
                let left = (col.accessor_text)(&data[a]).to_lowercase();
                let right = (col.accessor_text)(&data[b]).to_lowercase();
                left.cmp(&right)
            };

            if descending {
                ordering.reverse()
            } else {
                ordering
            }
        });

        indices
    }

    /// Returns the total number of pages for `total_rows` (always at least `1`).
    #[must_use]
    pub fn page_count(&self, total_rows: usize) -> usize {
        let page_size = self.pagination.page_size.max(1);
        if total_rows == 0 {
            1
        } else {
            total_rows.div_ceil(page_size)
        }
    }

    /// Returns the slice of sorted row indices visible on the current (clamped) page.
    #[must_use]
    pub fn page_indices<T: 'static>(
        &self,
        data: &[T],
        columns: &[DataTableColumn<T>],
    ) -> Vec<usize> {
        let sorted = self.sorted_indices(data, columns);
        let page_size = self.pagination.page_size.max(1);
        let max_page = self.page_count(sorted.len()).saturating_sub(1);
        let clamped_page = self.pagination.page_index.min(max_page);
        let start = clamped_page.saturating_mul(page_size);
        let end = start.saturating_add(page_size).min(sorted.len());

        if start >= sorted.len() {
            Vec::new()
        } else {
            sorted[start..end].to_vec()
        }
    }

    /// Returns the total number of selected rows across the dataset.
    #[must_use]
    pub fn selected_count(&self) -> usize {
        self.row_selection.len()
    }

    /// Returns the number of currently filtered rows that are selected.
    #[must_use]
    pub fn filtered_selected_count<T: 'static>(
        &self,
        data: &[T],
        columns: &[DataTableColumn<T>],
        row_id: fn(&T) -> String,
    ) -> usize {
        self.filtered_indices(data, columns)
            .into_iter()
            .filter(|&idx| self.row_selection.contains(&row_id(&data[idx])))
            .count()
    }

    /// Returns `true` when `page_row_ids` is non-empty and every row on the page is selected.
    #[must_use]
    pub fn all_page_rows_selected(&self, page_row_ids: &[String]) -> bool {
        !page_row_ids.is_empty()
            && page_row_ids
                .iter()
                .all(|id| self.row_selection.contains(id))
    }

    /// Returns `true` when at least one, but not all, rows in `page_row_ids` are selected.
    #[must_use]
    pub fn some_page_rows_selected(&self, page_row_ids: &[String]) -> bool {
        !page_row_ids.is_empty()
            && !self.all_page_rows_selected(page_row_ids)
            && page_row_ids
                .iter()
                .any(|id| self.row_selection.contains(id))
    }

    /// Returns `true` if `column_id` is currently visible (defaults to `true`).
    #[must_use]
    pub fn is_column_visible(&self, column_id: &str) -> bool {
        self.column_visibility
            .get(column_id)
            .copied()
            .unwrap_or(true)
    }

    /// Returns the active filter string for `column_id`, or `""` when unset.
    #[must_use]
    pub fn filter_value(&self, column_id: &str) -> &str {
        self.column_filters
            .iter()
            .find(|filter| filter.column_id == column_id)
            .map(|filter| filter.value.as_str())
            .unwrap_or("")
    }

    /// Cycles sorting on `column_id` (`None -> Asc -> Desc -> None`) and resets to page `0`.
    pub fn toggle_sort(&mut self, column_id: impl Into<String>) {
        let column_id = column_id.into();
        if self.sorting.column_id.as_deref() == Some(column_id.as_str()) {
            let next = self.sorting.direction.next();
            self.sorting.direction = next;
            if next == SortDirection::None {
                self.sorting.column_id = None;
            }
        } else {
            self.sorting.column_id = Some(column_id);
            self.sorting.direction = SortDirection::Asc;
        }
        self.pagination.page_index = 0;
    }

    /// Sets or clears the filter value for `column_id` and resets to page `0`.
    pub fn set_filter(&mut self, column_id: impl Into<String>, value: impl Into<String>) {
        let column_id = column_id.into();
        let value = value.into();
        if value.is_empty() {
            self.column_filters
                .retain(|filter| filter.column_id != column_id);
        } else if let Some(existing) = self
            .column_filters
            .iter_mut()
            .find(|filter| filter.column_id == column_id)
        {
            existing.value = value;
        } else {
            self.column_filters
                .push(ColumnFilter::new(column_id, value));
        }
        self.pagination.page_index = 0;
    }

    /// Toggles selection for a single row identifier.
    pub fn toggle_row(&mut self, row_id: impl Into<String>) {
        let row_id = row_id.into();
        if !self.row_selection.remove(&row_id) {
            self.row_selection.insert(row_id);
        }
    }

    /// Explicitly sets selection state for a single row identifier.
    pub fn set_row_selected(&mut self, row_id: impl Into<String>, selected: bool) {
        let row_id = row_id.into();
        if selected {
            self.row_selection.insert(row_id);
        } else {
            self.row_selection.remove(&row_id);
        }
    }

    /// Selects or deselects all row identifiers on the current page.
    pub fn toggle_all_page_rows(&mut self, page_row_ids: &[String], select_all: bool) {
        if select_all {
            for id in page_row_ids {
                self.row_selection.insert(id.clone());
            }
        } else {
            for id in page_row_ids {
                self.row_selection.remove(id);
            }
        }
    }

    /// Toggles visibility for `column_id`.
    pub fn toggle_column_visibility(&mut self, column_id: impl Into<String>) {
        let column_id = column_id.into();
        let visible = self.is_column_visible(&column_id);
        self.column_visibility.insert(column_id, !visible);
    }

    /// Explicitly sets visibility for `column_id`.
    pub fn set_column_visibility(&mut self, column_id: impl Into<String>, visible: bool) {
        self.column_visibility.insert(column_id.into(), visible);
    }

    /// Sets `page_index`, clamped to the valid range for `total_rows`.
    pub fn set_page_index(&mut self, page_index: usize, total_rows: usize) {
        let max_page = self.page_count(total_rows).saturating_sub(1);
        self.pagination.page_index = page_index.min(max_page);
    }

    /// Updates `page_size` (clamped to at least `1`) and clamps `page_index` for `total_rows`.
    pub fn set_page_size(&mut self, page_size: usize, total_rows: usize) {
        self.pagination.page_size = page_size.max(1);
        let max_page = self.page_count(total_rows).saturating_sub(1);
        self.pagination.page_index = self.pagination.page_index.min(max_page);
    }

    /// Moves to the previous page, clamped at `0`.
    pub fn prev_page(&mut self) {
        self.pagination.page_index = self.pagination.page_index.saturating_sub(1);
    }

    /// Moves to the next page, clamped to the last page for `total_rows`.
    pub fn next_page(&mut self, total_rows: usize) {
        let max_page = self.page_count(total_rows).saturating_sub(1);
        if self.pagination.page_index < max_page {
            self.pagination.page_index += 1;
        }
    }
}

/// Column visibility menu entry for [`DataTableToolbar`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTableColumnVisibilityItem {
    /// Column identifier.
    pub id: String,
    /// Display label rendered inside the visibility menu.
    pub label: String,
    /// Current visibility state.
    pub visible: bool,
}

/// Properties for [`DataTableColumnHeader`].
#[derive(Clone, PartialEq, Props)]
pub struct DataTableColumnHeaderProps {
    /// Column title text.
    #[props(into)]
    pub title: String,
    /// Enables interactive sorting button when `true`.
    #[props(default = false)]
    pub sortable: bool,
    /// Active sort direction indicator.
    #[props(default)]
    pub sort_direction: SortDirection,
    /// Horizontal alignment matching the column definition.
    #[props(default)]
    pub align: DataTableAlign,
    /// Callback invoked when the sortable header button is clicked.
    #[props(default)]
    pub on_toggle_sort: Option<EventHandler<()>>,
    /// Additional CSS classes merged onto the header control.
    #[props(default, into)]
    pub class: Option<String>,
}

const fn header_button_offset_class(align: DataTableAlign) -> &'static str {
    match align {
        DataTableAlign::Left => "-ms-3",
        DataTableAlign::Center => "",
        DataTableAlign::Right => "-me-3",
    }
}

fn data_table_column_header_button_class(align: DataTableAlign, class: Option<&str>) -> String {
    cn([
        header_button_offset_class(align),
        "h-8",
        align.justify_class(),
        class.unwrap_or_default(),
    ])
}

const fn data_table_head_aria_sort(sortable: bool, direction: SortDirection) -> Option<&'static str> {
    if sortable {
        Some(direction.aria_sort())
    } else {
        None
    }
}

/// Interactive sortable column header displaying [`ChevronsUpDown`], [`ChevronUp`],
/// or [`ChevronDown`] indicators.
#[component]
pub fn DataTableColumnHeader(props: DataTableColumnHeaderProps) -> Element {
    if !props.sortable {
        let class = cn([
            "flex items-center",
            props.align.justify_class(),
            props.class.as_deref().unwrap_or_default(),
        ]);
        return rsx! {
            div {
                "data-slot": "data-table-column-header",
                class: "{class}",
                "{props.title}"
            }
        };
    }

    let button_class = data_table_column_header_button_class(props.align, props.class.as_deref());
    let sort_attr = props.sort_direction.aria_sort();
    let on_toggle_sort = props.on_toggle_sort;

    rsx! {
        div {
            "data-slot": "data-table-column-header",
            class: cn(["flex items-center", props.align.justify_class()]),
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                class: button_class,
                "data-sort": "{sort_attr}",
                on_click: move |_| {
                    if let Some(handler) = on_toggle_sort {
                        handler.call(());
                    }
                },
                span { "{props.title}" }
                match props.sort_direction {
                    SortDirection::Asc => rsx! {
                        ChevronUp { class: "ms-2 size-4" }
                    },
                    SortDirection::Desc => rsx! {
                        ChevronDown { class: "ms-2 size-4" }
                    },
                    SortDirection::None => rsx! {
                        ChevronsUpDown { class: "ms-2 size-4 text-muted-foreground" }
                    },
                }
            }
        }
    }
}

/// Properties for [`DataTableToolbar`].
#[derive(Clone, PartialEq, Props)]
pub struct DataTableToolbarProps {
    /// Current filter query string.
    #[props(default, into)]
    pub filter_value: String,
    /// Placeholder text displayed inside the filter [`Input`].
    #[props(default, into)]
    pub filter_placeholder: Option<String>,
    /// Renders the filter [`Input`] when `true`.
    #[props(default = false)]
    pub show_filter: bool,
    /// Callback invoked whenever the filter query changes.
    #[props(default)]
    pub on_filter_change: Option<EventHandler<String>>,
    /// Renders the column visibility [`DropdownMenu`] when `true` and `columns` is non-empty.
    #[props(default = false)]
    pub show_column_visibility: bool,
    /// Hideable columns shown inside the visibility dropdown menu.
    #[props(default)]
    pub columns: Vec<DataTableColumnVisibilityItem>,
    /// Callback invoked with a column ID when toggled in the visibility dropdown.
    #[props(default)]
    pub on_toggle_column: Option<EventHandler<String>>,
    /// Additional CSS classes merged onto the toolbar container.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Filter input and column-visibility dropdown toolbar for [`DataTable`].
#[component]
pub fn DataTableToolbar(props: DataTableToolbarProps) -> Element {
    let container_class = cn2("flex items-center gap-2 py-4", props.class.as_deref());
    let placeholder = props
        .filter_placeholder
        .unwrap_or_else(|| String::from("Filter..."));
    let aria_label = placeholder.clone();
    let on_filter_change = props.on_filter_change;
    let on_toggle_column = props.on_toggle_column;

    rsx! {
        div {
            "data-slot": "data-table-toolbar",
            class: "{container_class}",
            if props.show_filter {
                Input {
                    r#type: "text",
                    class: "max-w-sm",
                    placeholder: "{placeholder}",
                    value: "{props.filter_value}",
                    "aria-label": "{aria_label}",
                    oninput: move |evt: FormEvent| {
                        if let Some(handler) = on_filter_change {
                            handler.call(evt.value());
                        }
                    },
                }
            }
            if props.show_column_visibility && !props.columns.is_empty() {
                DropdownMenu {
                    DropdownMenuTrigger {
                        child: Some(Callback::new(move |trigger_attrs: Vec<Attribute>| {
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    class: "ms-auto",
                                    attributes: trigger_attrs,
                                    "Columns"
                                    ChevronDown { class: "ms-2 size-4" }
                                }
                            }
                        })),
                    }
                    DropdownMenuContent {
                        align: DropdownMenuAlign::End,
                        for col in props.columns {
                            {
                                let col_id = col.id.clone();
                                let checked_state = if col.visible {
                                    CheckedState::Checked
                                } else {
                                    CheckedState::Unchecked
                                };
                                rsx! {
                                    DropdownMenuCheckboxItem {
                                        key: "{col.id}",
                                        class: "capitalize",
                                        checked: Some(checked_state),
                                        close_on_select: false,
                                        on_checked_change: move |_| {
                                            if let Some(handler) = on_toggle_column {
                                                handler.call(col_id.clone());
                                            }
                                        },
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
    /// Zero-based active page index.
    pub page_index: usize,
    /// Total number of pages (at least `1`).
    pub page_count: usize,
    /// Number of selected rows in the filtered set.
    #[props(default = 0)]
    pub selected_count: usize,
    /// Total number of rows after filtering.
    #[props(default = 0)]
    pub total_filtered_rows: usize,
    /// Displays `"X of Y row(s) selected."` when `true`.
    #[props(default = false)]
    pub show_selection_count: bool,
    /// Callback invoked when the Previous button is clicked.
    #[props(default)]
    pub on_prev_page: Option<EventHandler<()>>,
    /// Callback invoked when the Next button is clicked.
    #[props(default)]
    pub on_next_page: Option<EventHandler<()>>,
    /// Additional CSS classes merged onto the pagination bar.
    #[props(default, into)]
    pub class: Option<String>,
}

/// Footer pagination bar displaying row selection summary, `Page X of Y`, and
/// Previous / Next navigation [`Button`] controls.
#[component]
pub fn DataTablePagination(props: DataTablePaginationProps) -> Element {
    let container_class = cn2(
        "flex items-center justify-between gap-2 py-4",
        props.class.as_deref(),
    );
    let safe_page_count = props.page_count.max(1);
    let clamped_index = props.page_index.min(safe_page_count.saturating_sub(1));
    let current_page = clamped_index + 1;
    let can_prev = clamped_index > 0;
    let can_next = clamped_index + 1 < safe_page_count;
    let on_prev_page = props.on_prev_page;
    let on_next_page = props.on_next_page;

    rsx! {
        div {
            "data-slot": "data-table-pagination",
            class: "{container_class}",
            div {
                "data-slot": "data-table-selection-summary",
                class: "flex-1 text-sm text-muted-foreground",
                if props.show_selection_count {
                    "{props.selected_count} of {props.total_filtered_rows} row(s) selected."
                } else {
                    "{props.total_filtered_rows} row(s) total."
                }
            }
            div {
                class: "flex items-center gap-2",
                div {
                    "data-slot": "data-table-page-indicator",
                    class: "text-sm font-medium",
                    "Page {current_page} of {safe_page_count}"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: !can_prev,
                    on_click: move |_| {
                        if let Some(handler) = on_prev_page {
                            handler.call(());
                        }
                    },
                    ChevronLeft { class: "cn-rtl-flip size-4" }
                    "Previous"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: !can_next,
                    on_click: move |_| {
                        if let Some(handler) = on_next_page {
                            handler.call(());
                        }
                    },
                    "Next"
                    ChevronRight { class: "cn-rtl-flip size-4" }
                }
            }
        }
    }
}

/// Properties for [`DataTable`].
#[derive(Clone, PartialEq, Props)]
pub struct DataTableProps<T: Clone + PartialEq + 'static> {
    /// Row data slice owned by the table.
    pub data: Vec<T>,
    /// Column definitions controlling headers, sorting, visibility, and cell rendering.
    pub columns: Vec<DataTableColumn<T>>,
    /// Stable row-identifier extractor function.
    #[props(into)]
    pub row_id: RowIdFn<T>,
    /// Optional external [`Signal<DataTableState>`] for controlled state management.
    #[props(default)]
    pub state: Option<Signal<DataTableState>>,
    /// Optional column ID targeted by the toolbar filter input.
    #[props(default, into)]
    pub filter_column: Option<String>,
    /// Optional placeholder for the toolbar filter input.
    #[props(default, into)]
    pub filter_placeholder: Option<String>,
    /// Renders row-selection checkboxes (including indeterminate select-all header) when `true`.
    #[props(default = false)]
    pub enable_row_selection: bool,
    /// Renders the column-visibility dropdown menu in the toolbar when `true`.
    #[props(default = false)]
    pub enable_column_visibility: bool,
    /// Paginates rows and renders [`DataTablePagination`] when `true`.
    #[props(default = true)]
    pub enable_pagination: bool,
    /// Initial page size when managing internal state (defaults to `10`).
    #[props(default = 10)]
    pub page_size: usize,
    /// Empty-state message displayed when zero rows match the current filter.
    #[props(default, into)]
    pub empty_message: Option<String>,
    /// Additional CSS classes merged onto the outer wrapper.
    #[props(default, into)]
    pub class: Option<String>,
    /// Callback fired whenever the selected row set changes.
    #[props(default)]
    pub on_row_selection_change: Option<EventHandler<RowSelectionState>>,
}

/// Pure-Rust interactive data table with sorting, filtering, column visibility,
/// multi-row selection, and pagination.
#[component]
pub fn DataTable<T: Clone + PartialEq + 'static>(props: DataTableProps<T>) -> Element {
    let internal_state = use_signal(|| DataTableState::with_page_size(props.page_size));
    let mut state_sig = props.state.unwrap_or(internal_state);

    let snapshot = state_sig.read().clone();
    let sorted = snapshot.sorted_indices(&props.data, &props.columns);
    let total_filtered = sorted.len();
    let page_count = snapshot.page_count(total_filtered);
    let visible_row_indices = if props.enable_pagination {
        snapshot.page_indices(&props.data, &props.columns)
    } else {
        sorted
    };

    let page_row_ids: Vec<String> = visible_row_indices
        .iter()
        .map(|&idx| props.row_id.call(&props.data[idx]))
        .collect();

    let all_page_selected = snapshot.all_page_rows_selected(&page_row_ids);
    let some_page_selected = snapshot.some_page_rows_selected(&page_row_ids);
    let header_checked_state = if all_page_selected {
        CheckedState::Checked
    } else if some_page_selected {
        CheckedState::Indeterminate
    } else {
        CheckedState::Unchecked
    };

    let filtered_selected =
        snapshot.filtered_selected_count(&props.data, &props.columns, props.row_id.0);

    let visible_columns: Vec<DataTableColumn<T>> = props
        .columns
        .iter()
        .filter(|col| snapshot.is_column_visible(&col.id))
        .cloned()
        .collect();

    let toolbar_columns: Vec<DataTableColumnVisibilityItem> = props
        .columns
        .iter()
        .filter(|col| col.hideable)
        .map(|col| DataTableColumnVisibilityItem {
            id: col.id.clone(),
            label: col.header.clone(),
            visible: snapshot.is_column_visible(&col.id),
        })
        .collect();

    let show_toolbar = props.filter_column.is_some()
        || (props.enable_column_visibility && !toolbar_columns.is_empty());

    let filter_value = props
        .filter_column
        .as_deref()
        .map(|col_id| snapshot.filter_value(col_id).to_string())
        .unwrap_or_default();

    let filter_col_for_cb = props.filter_column.clone();
    let on_row_selection_change = props.on_row_selection_change;
    let total_col_span = visible_columns
        .len()
        .saturating_add(usize::from(props.enable_row_selection))
        .max(1);
    let empty_message = props
        .empty_message
        .unwrap_or_else(|| String::from("No results."));
    let wrapper_class = cn2("w-full", props.class.as_deref());

    rsx! {
        div {
            "data-slot": "data-table",
            class: "{wrapper_class}",
            if show_toolbar {
                DataTableToolbar {
                    filter_value: filter_value,
                    filter_placeholder: props.filter_placeholder,
                    show_filter: props.filter_column.is_some(),
                    on_filter_change: move |next_value: String| {
                        if let Some(ref col_id) = filter_col_for_cb {
                            state_sig.write().set_filter(col_id.clone(), next_value);
                        }
                    },
                    show_column_visibility: props.enable_column_visibility,
                    columns: toolbar_columns,
                    on_toggle_column: move |col_id: String| {
                        state_sig.write().toggle_column_visibility(col_id);
                    },
                }
            }
            div {
                "data-slot": "data-table-frame",
                class: "overflow-hidden rounded-md border",
                Table {
                    TableHeader {
                        TableRow {
                            if props.enable_row_selection {
                                TableHead {
                                    has_checkbox: true,
                                    class: "w-10",
                                    {
                                        let ids_for_header = page_row_ids.clone();
                                        rsx! {
                                            Checkbox {
                                                checked: Some(header_checked_state),
                                                "aria-label": "Select all rows on page",
                                                on_checked_change: move |next_state: CheckedState| {
                                                    let select_all = next_state == CheckedState::Checked;
                                                    let selection_snapshot = {
                                                        let mut guard = state_sig.write();
                                                        guard.toggle_all_page_rows(&ids_for_header, select_all);
                                                        guard.row_selection.clone()
                                                    };
                                                    if let Some(handler) = on_row_selection_change {
                                                        handler.call(selection_snapshot);
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                            for col in visible_columns.iter() {
                                {
                                    let col_id = col.id.clone();
                                    let col_sort = snapshot.sorting.direction_for(&col.id);
                                    let aria_sort =
                                        data_table_head_aria_sort(col.sortable, col_sort);
                                    rsx! {
                                        TableHead {
                                            key: "{col.id}",
                                            class: col.align.text_class(),
                                            "aria-sort": aria_sort,
                                            DataTableColumnHeader {
                                                title: col.header.clone(),
                                                sortable: col.sortable,
                                                sort_direction: col_sort,
                                                align: col.align,
                                                on_toggle_sort: move |_| {
                                                    state_sig.write().toggle_sort(col_id.clone());
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    TableBody {
                        if visible_row_indices.is_empty() {
                            TableRow {
                                TableCell {
                                    colspan: "{total_col_span}",
                                    class: "h-24 text-center text-muted-foreground",
                                    "{empty_message}"
                                }
                            }
                        } else {
                            for (row_pos, &data_idx) in visible_row_indices.iter().enumerate() {
                                {
                                    let row = &props.data[data_idx];
                                    let row_key = page_row_ids[row_pos].clone();
                                    let is_selected = snapshot.row_selection.contains(&row_key);
                                    let row_state_attr = if is_selected { "selected" } else { "unselected" };
                                    rsx! {
                                        TableRow {
                                            key: "{row_key}",
                                            "data-state": "{row_state_attr}",
                                            if props.enable_row_selection {
                                                TableCell {
                                                    has_checkbox: true,
                                                    class: "w-10",
                                                    {
                                                        let row_id_cb = row_key.clone();
                                                        let row_checked = if is_selected {
                                                            CheckedState::Checked
                                                        } else {
                                                            CheckedState::Unchecked
                                                        };
                                                        rsx! {
                                                            Checkbox {
                                                                checked: Some(row_checked),
                                                                "aria-label": "Select row {row_key}",
                                                                on_checked_change: move |next_state: CheckedState| {
                                                                    let selected = next_state == CheckedState::Checked;
                                                                    let selection_snapshot = {
                                                                        let mut guard = state_sig.write();
                                                                        guard.set_row_selected(row_id_cb.clone(), selected);
                                                                        guard.row_selection.clone()
                                                                    };
                                                                    if let Some(handler) = on_row_selection_change {
                                                                        handler.call(selection_snapshot);
                                                                    }
                                                                },
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            for col in visible_columns.iter() {
                                                TableCell {
                                                    key: "{col.id}",
                                                    class: col.align.text_class(),
                                                    if let Some(ref renderer) = col.render_cell {
                                                        {renderer.call(row)}
                                                    } else {
                                                        "{(col.accessor_text)(row)}"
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
            }
            if props.enable_pagination {
                DataTablePagination {
                    page_index: snapshot.pagination.page_index,
                    page_count: page_count,
                    selected_count: filtered_selected,
                    total_filtered_rows: total_filtered,
                    show_selection_count: props.enable_row_selection,
                    on_prev_page: move |_| {
                        state_sig.write().prev_page();
                    },
                    on_next_page: move |_| {
                        state_sig.write().next_page(total_filtered);
                    },
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Payment {
        id: &'static str,
        email: &'static str,
        status: &'static str,
        amount_cents: u32,
    }

    fn payment_id(row: &Payment) -> String {
        row.id.to_string()
    }

    fn payment_email(row: &Payment) -> String {
        row.email.to_string()
    }

    fn payment_status(row: &Payment) -> String {
        row.status.to_string()
    }

    fn payment_amount_text(row: &Payment) -> String {
        format!("${}.{:02}", row.amount_cents / 100, row.amount_cents % 100)
    }

    fn compare_amount(a: &Payment, b: &Payment) -> Ordering {
        a.amount_cents.cmp(&b.amount_cents)
    }

    fn render_status_cell(row: &Payment) -> Element {
        rsx! {
            span { class: "capitalize", "{row.status}" }
        }
    }

    fn sample_payments() -> Vec<Payment> {
        vec![
            Payment {
                id: "pay-1",
                email: "ken99@example.com",
                status: "success",
                amount_cents: 31600,
            },
            Payment {
                id: "pay-2",
                email: "abe45@example.com",
                status: "success",
                amount_cents: 24200,
            },
            Payment {
                id: "pay-3",
                email: "monserrat44@example.com",
                status: "processing",
                amount_cents: 83700,
            },
            Payment {
                id: "pay-4",
                email: "silas22@example.com",
                status: "failed",
                amount_cents: 72100,
            },
            Payment {
                id: "pay-5",
                email: "carmella@example.com",
                status: "pending",
                amount_cents: 12500,
            },
        ]
    }

    fn sample_columns() -> Vec<DataTableColumn<Payment>> {
        vec![
            DataTableColumn::new("status", "Status", payment_status)
                .with_render_cell(render_status_cell),
            DataTableColumn::new("email", "Email", payment_email).with_sortable(true),
            DataTableColumn::new("amount", "Amount", payment_amount_text)
                .with_sortable(true)
                .with_align(DataTableAlign::Right)
                .with_comparator(compare_amount),
        ]
    }

    #[test]
    fn sort_direction_cycles_and_maps_aria_sort() {
        assert_eq!(SortDirection::None.aria_sort(), "none");
        assert_eq!(SortDirection::Asc.aria_sort(), "ascending");
        assert_eq!(SortDirection::Desc.aria_sort(), "descending");

        let d1 = SortDirection::None.next();
        assert_eq!(d1, SortDirection::Asc);
        let d2 = d1.next();
        assert_eq!(d2, SortDirection::Desc);
        let d3 = d2.next();
        assert_eq!(d3, SortDirection::None);
    }

    #[test]
    fn filtering_is_case_insensitive_and_resets_page_index() {
        let data = sample_payments();
        let cols = sample_columns();
        let mut state = DataTableState::with_page_size(2);
        state.set_page_index(2, data.len());
        assert_eq!(state.pagination.page_index, 2);

        state.set_filter("email", "MONSERRAT");
        assert_eq!(state.pagination.page_index, 0);
        assert_eq!(state.filter_value("email"), "MONSERRAT");
        assert_eq!(state.filtered_indices(&data, &cols), vec![2]);

        state.set_filter("email", "");
        assert_eq!(state.filter_value("email"), "");
        assert_eq!(state.filtered_indices(&data, &cols), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn sorting_handles_asc_desc_none_and_custom_comparator() {
        let data = sample_payments();
        let cols = sample_columns();
        let mut state = DataTableState::new();

        // Text sort on email
        state.toggle_sort("email");
        assert_eq!(state.sorting.direction_for("email"), SortDirection::Asc);
        assert_eq!(state.sorted_indices(&data, &cols), vec![1, 4, 0, 2, 3]);

        state.toggle_sort("email");
        assert_eq!(state.sorting.direction_for("email"), SortDirection::Desc);
        assert_eq!(state.sorted_indices(&data, &cols), vec![3, 2, 0, 4, 1]);

        state.toggle_sort("email");
        assert_eq!(state.sorting.direction_for("email"), SortDirection::None);
        assert_eq!(state.sorting.column_id, None);
        assert_eq!(state.sorted_indices(&data, &cols), vec![0, 1, 2, 3, 4]);

        // Custom numeric comparator on amount
        state.toggle_sort("amount");
        assert_eq!(state.sorted_indices(&data, &cols), vec![4, 1, 0, 3, 2]);
        state.toggle_sort("amount");
        assert_eq!(state.sorted_indices(&data, &cols), vec![2, 3, 0, 1, 4]);
    }

    #[test]
    fn pagination_clamps_page_index_and_handles_empty_data() {
        let data = sample_payments();
        let cols = sample_columns();
        let mut state = DataTableState::with_page_size(2);

        assert_eq!(state.page_count(data.len()), 3);
        assert_eq!(state.page_indices(&data, &cols), vec![0, 1]);

        state.next_page(data.len());
        assert_eq!(state.pagination.page_index, 1);
        assert_eq!(state.page_indices(&data, &cols), vec![2, 3]);

        state.next_page(data.len());
        assert_eq!(state.pagination.page_index, 2);
        assert_eq!(state.page_indices(&data, &cols), vec![4]);

        // Next page beyond last clamps cleanly
        state.next_page(data.len());
        assert_eq!(state.pagination.page_index, 2);

        state.prev_page();
        assert_eq!(state.pagination.page_index, 1);

        // Increasing page size clamps page_index
        state.set_page_size(10, data.len());
        assert_eq!(state.pagination.page_index, 0);
        assert_eq!(state.page_count(data.len()), 1);

        // Empty data still reports 1 page and empty page_indices
        let empty: Vec<Payment> = Vec::new();
        assert_eq!(state.page_count(0), 1);
        assert!(state.page_indices(&empty, &cols).is_empty());
    }

    #[test]
    fn row_selection_supports_single_page_all_and_indeterminate() {
        let data = sample_payments();
        let cols = sample_columns();
        let mut state = DataTableState::with_page_size(2);
        let page_ids = vec![String::from("pay-1"), String::from("pay-2")];

        assert!(!state.all_page_rows_selected(&page_ids));
        assert!(!state.some_page_rows_selected(&page_ids));
        assert_eq!(state.selected_count(), 0);

        state.toggle_row("pay-1");
        assert!(!state.all_page_rows_selected(&page_ids));
        assert!(state.some_page_rows_selected(&page_ids));
        assert_eq!(state.selected_count(), 1);

        state.set_row_selected("pay-2", true);
        assert!(state.all_page_rows_selected(&page_ids));
        assert!(!state.some_page_rows_selected(&page_ids));
        assert_eq!(state.filtered_selected_count(&data, &cols, payment_id), 2);

        // Filtering reduces filtered_selected_count while preserving full row_selection
        state.set_filter("email", "ken99");
        assert_eq!(state.selected_count(), 2);
        assert_eq!(state.filtered_selected_count(&data, &cols, payment_id), 1);

        state.toggle_all_page_rows(&page_ids, false);
        assert_eq!(state.selected_count(), 0);
        assert!(!state.all_page_rows_selected(&page_ids));
        assert!(!state.some_page_rows_selected(&page_ids));
    }

    #[test]
    fn column_visibility_defaults_visible_and_toggles() {
        let mut state = DataTableState::new();
        assert!(state.is_column_visible("email"));

        state.toggle_column_visibility("email");
        assert!(!state.is_column_visible("email"));

        state.toggle_column_visibility("email");
        assert!(state.is_column_visible("email"));

        state.set_column_visibility("amount", false);
        assert!(!state.is_column_visible("amount"));
    }

    #[test]
    fn data_table_column_partial_eq_compares_metadata() {
        let a = DataTableColumn::new("email", "Email", payment_email).with_sortable(true);
        let b = DataTableColumn::new("email", "Email", payment_status).with_sortable(true);
        let c = DataTableColumn::new("email", "Email", payment_email).with_sortable(false);

        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn data_table_mounts_in_virtual_dom_with_toolbar_selection_and_pagination() {
        let mut dom = VirtualDom::new(|| {
            let state = use_signal(|| {
                let mut s = DataTableState::with_page_size(2);
                s.toggle_row("pay-1");
                s
            });
            rsx! {
                DataTable::<Payment> {
                    data: sample_payments(),
                    columns: sample_columns(),
                    row_id: RowIdFn(payment_id),
                    state: Some(state),
                    filter_column: "email",
                    filter_placeholder: "Filter emails...",
                    enable_row_selection: true,
                    enable_column_visibility: true,
                    enable_pagination: true,
                    page_size: 2,
                    on_row_selection_change: move |_sel| {
                        let _ = state.read().selected_count();
                    },
                }
            }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn data_table_empty_state_and_subcomponents_mount_in_virtual_dom() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                div {
                    DataTable::<Payment> {
                        data: Vec::new(),
                        columns: sample_columns(),
                        row_id: RowIdFn(payment_id),
                        empty_message: "No payments found.",
                    }
                    DataTableColumnHeader {
                        title: "Status",
                        sortable: false,
                    }
                    DataTableColumnHeader {
                        title: "Email",
                        sortable: true,
                        sort_direction: SortDirection::Asc,
                    }
                    DataTableColumnHeader {
                        title: "Amount",
                        sortable: true,
                        sort_direction: SortDirection::Desc,
                        align: DataTableAlign::Right,
                    }
                    DataTableToolbar {
                        filter_value: "abc",
                        filter_placeholder: "Search...",
                        show_filter: true,
                        show_column_visibility: true,
                        columns: vec![DataTableColumnVisibilityItem {
                            id: String::from("email"),
                            label: String::from("Email"),
                            visible: true,
                        }],
                    }
                    DataTablePagination {
                        page_index: 0,
                        page_count: 3,
                        selected_count: 1,
                        total_filtered_rows: 5,
                        show_selection_count: true,
                    }
                }
            }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn cell_renderer_supports_closures_and_fn_pointers_with_ptr_eq_and_rtl_flip() {
        let prefix = String::from("Status: ");
        let closure_renderer = CellRenderer::new(move |row: &Payment| {
            let label = format!("{prefix}{}", row.status);
            rsx! { span { "{label}" } }
        });
        let cloned = closure_renderer.clone();
        assert_eq!(closure_renderer, cloned);

        let fn_ptr: fn(&Payment) -> Element = render_status_cell;
        let from_ptr = CellRenderer::from(fn_ptr);
        assert_ne!(closure_renderer, from_ptr);

        assert_eq!(DataTableAlign::Left.text_class(), "text-start");
        assert_eq!(DataTableAlign::Right.text_class(), "text-end");

        let left_btn = data_table_column_header_button_class(DataTableAlign::Left, None);
        assert!(left_btn.split_whitespace().any(|t| t == "-ms-3"));
        assert!(!left_btn.split_whitespace().any(|t| t == "-me-3"));

        let center_btn = data_table_column_header_button_class(DataTableAlign::Center, None);
        assert!(!center_btn.split_whitespace().any(|t| t == "-ms-3"));
        assert!(!center_btn.split_whitespace().any(|t| t == "-me-3"));

        let right_btn = data_table_column_header_button_class(DataTableAlign::Right, None);
        assert!(right_btn.split_whitespace().any(|t| t == "-me-3"));
        assert!(!right_btn.split_whitespace().any(|t| t == "-ms-3"));

        assert_eq!(data_table_head_aria_sort(false, SortDirection::None), None);
        assert_eq!(
            data_table_head_aria_sort(true, SortDirection::None),
            Some("none")
        );
        assert_eq!(
            data_table_head_aria_sort(true, SortDirection::Asc),
            Some("ascending")
        );
        assert_eq!(
            data_table_head_aria_sort(true, SortDirection::Desc),
            Some("descending")
        );

        let mut dom = VirtualDom::new_with_props(
            |renderer: CellRenderer<Payment>| {
                let cols = vec![
                    DataTableColumn::new("status", "Status", payment_status)
                        .with_render_cell(renderer),
                    DataTableColumn::new("email", "Email", payment_email)
                        .with_render_cell(render_status_cell),
                ];
                rsx! {
                    DataTable::<Payment> {
                        data: sample_payments(),
                        columns: cols,
                        row_id: RowIdFn(payment_id),
                        page_size: 2,
                    }
                }
            },
            closure_renderer,
        );
        let mut mutations = dioxus::core::Mutations::default();
        dom.rebuild(&mut mutations);

        assert!(
            mutations.edits.iter().any(|edit| matches!(
                edit,
                dioxus::core::Mutation::CreateText { value }
                | dioxus::core::Mutation::SetText { value }
                    if value == "Status: success"
            )),
            "expected closure CellRenderer output in rendered DataTable"
        );
        let rtl_flip_count = mutations
            .edits
            .iter()
            .filter(|edit| {
                matches!(
                    edit,
                    dioxus::core::Mutation::SetAttribute {
                        name,
                        value: dioxus::core::AttributeValue::Text(val),
                        ..
                    } if name == "class" && val.split_whitespace().any(|t| t == "cn-rtl-flip")
                )
            })
            .count();
        assert!(
            rtl_flip_count >= 2,
            "expected cn-rtl-flip on DataTable pagination chevrons, found {rtl_flip_count}"
        );
    }
}
