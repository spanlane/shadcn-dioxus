# Wave B6 Exhaustive Feature Ledger: External Domain Engines (`chart`, `data-table`, `/docs/forms` via `formoxus`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_b6_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4Q3938N1Z3ZMP93MJJX` (`Wave B6`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (`[runtime-proven]` on Blitz Native `usvg` + Taffy via `tests/native_b6_test.rs` 3/3 for `chart` & `data-table`; `/docs/forms` live `formoxus` demo compiled for both `site/` server & `wasm32`; audited by read-only `b6-auditor` & `b6-recheck` with all 3 doc defects resolved; decisions recorded in `docs/DECISION_LOG.md` `DEC-B6-01..03`)  
**Reference Baselines**:
- `reference/shadcn-ui/apps/v4/registry/bases/radix/ui/chart.tsx`
- `reference/shadcn-svelte/docs/src/lib/registry/ui/{chart,data-table}/`
- `crates/registry/styles/style-*.css` (`.cn-chart-tooltip`) & `crates/registry/assets/shadcn.css` (`--chart-1..5`)
- `/Volumes/SSD-512G-Mac/business/dioxus/form/{formcore,formoxus}` (`v0.1.0`, `MIT OR Apache-2.0`, `dioxus 0.8.0-alpha.4`)

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Pure-Rust Dual-Host SVG `chart` (`crates/registry/src/ui/chart.rs`, `DEC-B6-01`)
- **Explicit Exclusions**: Zero JS Recharts runtime, zero proprietary `dioxus/graphics`.
- **Config & Theme System**:
  - `ChartThemeColors { light, dark }`, `ChartColor { Static(String), Theme(ChartThemeColors) }`, `ChartSeriesConfig { label, color }`, `ChartConfig(BTreeMap<String, ChartSeriesConfig>)` with `.new()`, `.with_series(key, label, color)`, `.with_theme_series(key, label, light, dark)`, `.get(key)`, `.series_keys()`.
  - `ChartDatum { label: String, values: Vec<(String, f64)> }` with `.new(label)` and `.with_value(key, value)`.
  - `ChartContext` + `use_chart()` (`config`, `data`, `active_index`, `active_series`, `active_x_pct`, `active_y_pct`).
- **Container, Style, Tooltip & Legend**:
  - `ChartContainer` (`data-slot="chart"`, `data-chart="chart-{id}"`, injects CSS vars `--color-{key}` via inline style + `<style>` scoped to `[data-chart="chart-{id}"]` for `.dark` support).
  - `ChartTooltip`, `ChartTooltipContent` (`.cn-chart-tooltip`, `ChartTooltipIndicator::{Dot, Line, Dashed}`, `hide_label`, `hide_indicator`, pure-Rust thousands-formatted numbers).
  - `ChartLegend`, `ChartLegendContent` (`ChartLegendAlign::{Top, Bottom}`, interactive hover/focus highlight).
- **6 Dual-Host Blitz-usvg-Safe Pure RSX SVG Primitives**:
  - All SVG shapes use `style: "color: var(--color-{key}, var(--chart-{n}));"` + `fill="currentColor"` / `stroke="currentColor"` (resolved cleanly by Blitz `usvg 0.50.0` via Stylo `primary_styles().clone_color()`), zero hardcoded `width`/`height` attrs on `<svg>`, paired with percentage-aligned transparent HTML `<button type="button">` hit targets for Web + Blitz Native hover/click/Tab keyboard tooltip interactivity:
  1. `BarChart` (grouped & stacked bars, cartesian grid, X/Y ticks, `bar_radius`).
  2. `LineChart` (smooth cubic Bezier / linear polyline, dots, grid, axes).
  3. `AreaChart` (filled area + top stroke, stacked & smooth options).
  4. `PieChart` (pie & donut `inner_radius`, single-slice 360° guard, centroid hit buttons).
  5. `RadarChart` (concentric polar polygon grid, spokes, axis labels, series polygons).
  6. `RadialChart` (concentric background + foreground radial arcs).

### 1.2 Pure-Rust `data-table` (`crates/registry/src/ui/data_table.rs`, `DEC-B6-02`)
- **Headless State Engine**:
  - `SortDirection` (`None`, `Asc`, `Desc`, `.next()`, `.aria_sort()`), `SortingState`, `ColumnFilter`, `PaginationState`, `RowSelectionState`, `ColumnVisibilityState`, `DataTableAlign` (`Left`, `Center`, `Right`).
  - `DataTableColumn<T>` (`id`, `header`, `sortable`, `hideable`, `align`, `accessor_text`, `comparator`, `render_cell`; manual metadata `PartialEq`).
  - `DataTableState`: `filtered_indices`, `sorted_indices`, `page_indices`, `page_count`, `selected_count`, `filtered_selected_count`, `all_page_rows_selected`, `some_page_rows_selected`, `is_column_visible`, `filter_value`, `toggle_sort`, `set_filter`, `toggle_row`, `set_row_selected`, `toggle_all_page_rows`, `toggle_column_visibility`, `set_page_index`, `set_page_size`, `prev_page`, `next_page`.
- **Styled Components** (composing `Table`, `Input`, `Button`, `Checkbox`, `DropdownMenu`, `icons`):
  - `DataTable<T>`, `DataTableColumnHeader`, `DataTableToolbar`, `DataTablePagination`.

### 1.3 Catalog Wiring, `/docs/forms` (`formoxus`), Site Demos/Docs & Native Proof
- Wire `chart` and `data_table` into `crates/registry/src/ui/mod.rs` (72 UI modules) and `crates/registry/registry.json` (76 items -> 76x8 `xtask build-registry`).
- Add `formoxus = { path = "../../../form/formoxus" }` (`DEC-B6-03`) to `site/Cargo.toml`.
- Author 3 interactive site demos in `site/src/demos/` (74 demos total):
  - `chart_demo.rs` (`ChartDemo`: interactive Bar/Line/Area/Pie/Radar/Radial switcher + Stacked toggle + `ChartTooltip` + `ChartLegend`).
  - `data_table_demo.rs` (`DataTableDemo`: payments dataset with filter input, sortable columns, column visibility dropdown, multi-row checkbox selection, pagination).
  - `forms_demo.rs` (`FormsDemo`: `#[derive(formoxus::Form)] ProfileForm` with sync validators wired to `Field`/`FieldLabel`/`FieldDescription`/`FieldError` + `Input`, `Select`, `Switch`, `Checkbox`, `Button`).
- Author 3 markdown docs (verified via `verify-markdown.sh`):
  - `site/content/components/chart.md` (`/docs/components/chart`)
  - `site/content/components/data-table.md` (`/docs/components/data-table`)
  - `site/content/docs/forms.md` (`/docs/forms`)
- Add `tests/native_b6_test.rs` (Blitz Native `blitz-test-harness` proof verifying `ChartContainer` + `BarChart` / `PieChart` SVG rendering + hit-target tooltip update AND `DataTable` sorting/filtering/selection/pagination in real Blitz `DioxusDocument`!).
- Read-only Conformance Audit (`b6-auditor`, `gemini-4-neon-high`).

---

## 2. Empirical Verification Evidence
- `cargo test --workspace`: 190 passed, 0 failed (`12` CLI unit + `5` CLI E2E + `153` registry including 8 `chart` + 9 `data_table` tests + `8` schema + `12` xtask).
- `cargo check -p shadcn-dioxus-schema -p shadcn-dioxus-registry -p shadcn-dioxus --target wasm32-unknown-unknown`: exit 0.
- `cargo run -p xtask -- build-registry --output site/public/r`: exit 0 (`8 styles, 76 items/style, 7 base colors, 24 themes`).
- `cargo test -p shadcn-dioxus --features native --test native_b6_test -- --test-threads=1`: 3 passed, 0 failed in 0.73s (real Blitz `usvg` + Stylo + Taffy proving `BarChart` + hit-target tooltip, `PieChart` donut + `LineChart`, and `DataTable` sort/select/paginate).
- `site/` (with `formoxus v0.1.0` + `formcore v0.1.0`): `cargo test --manifest-path site/Cargo.toml --features server` 6/6 passed; `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown` exit 0 (74 demos, `/docs/components/chart`, `/docs/components/data-table`, `/docs/forms`).
- Read-only Conformance Audit (`b6-auditor` `#178` + `b6-recheck` `#180`): all 3 doc-snippet API mismatches resolved and regenerated into `site/public/docs/`.
