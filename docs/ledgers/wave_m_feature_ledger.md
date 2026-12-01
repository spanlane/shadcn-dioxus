# Wave M Exhaustive Feature Ledger: Monoxus-Native Registry Extensions (7 Components)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_m_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4PGH3SYN8R43WSTEA99` (`Wave M`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified via serialized workspace/WASM/Native/xtask/site checks and read-only `m-auditor` PASS; decisions recorded in `docs/DECISION_LOG.md` `DEC-M-01..03`)  
**Reference Baselines**:
- `ui/monoxus/src/{meter.rs,toolbar,rating_group,date_field,date_range_field,time_field,time_range_field}`
- Local substrate: `monoxus v0.2.3`, `dioxus 0.8.0-alpha.4`, `blitz techton-main-v0.3.13`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Core Monoxus-Native Extensions (3 Components + Icons, Task M.1)
- **`crates/registry/src/icons.rs`** (`DEC-M-02`): Add Lucide v1.14.0 `Star` and `StarHalf` pure RSX SVG icons (`"aria-hidden": "true"`) and update icon tests (`20 -> 22`).
1. **`ui/meter.rs`** (`DEC-M-01`): `Meter` (wraps `monoxus::meter::MeterRoot`, forwards raw `min`/`value`/`max`, renders default styled `MeterIndicator` fill bar clamped `0..=100%` when `children` is omitted), `MeterIndicator`. Emits `data-slot="meter"` and `"meter-indicator"`.
2. **`ui/toolbar.rs`** (`DEC-M-01`): `Toolbar` (`monoxus::toolbar::ToolbarRoot`), `ToolbarButton`, `ToolbarLink`, `ToolbarSeparator`, `ToolbarToggleGroup`, `ToolbarToggleItem`, plus prefixed types `ToolbarOrientation`, `ToolbarDirection`, `ToolbarToggleGroupMode`. Emits `data-slot="toolbar*"`.
3. **`ui/rating_group.rs`** (`DEC-M-01`, `DEC-M-02`): `RatingGroup` (`monoxus::rating_group::RatingGroupRoot`), `RatingGroupItem` (`monoxus::rating_group::RatingGroupItem`, renders reactive `Star` / `StarHalf` default icon via `use_rating_group_item_context().state()` when `children` is empty), plus prefixed types `RatingGroupOrientation`, `RatingGroupDirection`, `RatingGroupItemState`, `RatingGroupItemData`, `RatingGroupAriaValuetext`. Emits `data-slot="rating-group"` and `"rating-group-item"`.

### 1.2 Date & Time Field Extensions (4 Components, Task M.2)
All 4 use canonical `Input`-aligned Tailwind v4 tokens (`DEC-M-01`), single-owner type re-exports (`DEC-M-03`), and auto-render styled segments via `render_children` (passing `index: Some(seg.index)`) when explicit children are omitted!
4. **`ui/date_field.rs`**: `DateField` (wraps `monoxus::date_field::DateFieldRoot` in a styled `div.flex.flex-col.gap-1.5` container), `DateFieldLabel`, `DateFieldInput` (auto-renders `DateFieldSegment`s by default), `DateFieldSegment`. Re-exports `DateValue`, `CalendarDateTime`, `Granularity`, `HourCycle`, `DayPeriod`, `SegmentKind`, `EditableSegmentKind`, `FieldInvalidEvent`, `FieldInvalidReason`, `DateFieldSegmentItem`, `DateFieldSnapshot`.
5. **`ui/date_range_field.rs`**: `DateRangeField` (`monoxus::date_range_field::DateRangeFieldRoot`), `DateRangeFieldLabel`, `DateRangeFieldInput` (`kind: RangeFieldInputKind`, auto-renders `DateRangeFieldSegment`s), `DateRangeFieldSegment`, plus convenience `DateRangeFieldStartInput` / `DateRangeFieldEndInput`. Re-exports `DateValueRange`, `RangeFieldInputKind`, `DateRangeFieldSnapshot`.
6. **`ui/time_field.rs`**: `TimeField` (wraps `monoxus::time_field::TimeFieldRoot` in a styled `div.flex.flex-col.gap-1.5`), `TimeFieldLabel`, `TimeFieldInput` (auto-renders `TimeFieldSegment`s), `TimeFieldSegment`. Re-exports `TimeValue`, `CalendarTime`, `TimeGranularity`, `TimeFieldSegmentItem`, `TimeFieldSnapshot`.
7. **`ui/time_range_field.rs`**: `TimeRangeField` (`monoxus::time_range_field::TimeRangeFieldRoot`), `TimeRangeFieldLabel`, `TimeRangeFieldInput` (`kind: RangeFieldInputKind`, auto-renders `TimeRangeFieldSegment`s), `TimeRangeFieldSegment`, plus convenience `TimeRangeFieldStartInput` / `TimeRangeFieldEndInput`. Re-exports `TimeRange`, `TimeRangeFieldSnapshot`.

### 1.3 Catalog Wiring, Site Demos & Docs (Task M.3)
- Wire all 7 modules into `crates/registry/src/ui/mod.rs` (65 UI modules total) and `crates/registry/registry.json` (69 items total).
- Author 7 live interactive demos under `site/src/demos/` (`meter_demo.rs`, `toolbar_demo.rs`, `rating_group_demo.rs`, `date_field_demo.rs`, `date_range_field_demo.rs`, `time_field_demo.rs`, `time_range_field_demo.rs` — passing deterministic `CalendarDate::new(2026, 4, 15)` / `CalendarTime::new(9, 30, 0, 0)` values!) and register in `site/src/demos/mod.rs` (66 demos total).
- Author 7 markdown doc pages under `site/content/components/` (66 docs total, verified with `verify-markdown.sh`).

### 1.4 Verification & Read-Only Conformance Audit (Task M.4)
- Serialized `cargo test --workspace`, `wasm32-unknown-unknown`, `--features native --example playground`, `xtask build-registry --output site/public/r` (69 items x 8 styles), `site/` server tests + `wasm32` check.
- Read-only `m-auditor` (`gemini-4-neon-high`) Conformance Audit against this ledger and `DEC-M-01..03`.

---

## 2. Explicit Scope Boundaries
- **Zero `.cn-*` style rules added to vendored `style-*.css`**: Wave M extensions adapt to all 8 styles exclusively via Tailwind v4 semantic CSS variables (`DEC-M-01`).
- **Live Browser/Native sweep**: Deferred to Wave E (`01M8S8HX9`); Wave M closes at `[contract-implemented]` after workspace/dual-target/registry/site verification and Conformance Audit.

---

## 3. Empirical Verification Evidence
- `cargo test --workspace`: 163 passed, 0 failed (`12` CLI unit + `5` CLI E2E + `126` registry + `8` schema + `12` xtask).
- `cargo check -p shadcn-dioxus-schema -p shadcn-dioxus-registry -p shadcn-dioxus --target wasm32-unknown-unknown`: exit 0.
- `cargo check -p shadcn-dioxus --features native --example playground`: exit 0.
- `cargo run -p xtask -- build-registry --output site/public/r`: exit 0 (`8 styles, 69 items/style, 7 base colors, 24 themes`; 0 leaked non-allowlisted `cn-*` tokens).
- `cargo test --manifest-path site/Cargo.toml --features server`: 6 passed, 0 failed; `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown`: exit 0.
- `verify-markdown.sh`: 7/7 Wave M component docs + ledger exit 0.
- Read-only Conformance Audit (`m-auditor`, `gemini-4-neon-high`, board `#132`): `PASS` (0 blocking defects).
