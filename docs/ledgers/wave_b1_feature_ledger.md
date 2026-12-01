# Wave B1 Exhaustive Feature Ledger: Core Atoms & Primitives (D0, 22 Components + `use-mobile` Hook)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_b1_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4MZ4XHGDYRWG4JP2MYW` (`Wave B1`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified via workspace tests, dual-target `wasm32` + `native` checks, 8-style `xtask build-registry`, `site/` server tests + `wasm32` check, and read-only Conformance Audit with 2 Copy-Own test defects resolved; decisions recorded in `docs/DECISION_LOG.md` `DEC-B1-01..05`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui/apps/v4/registry/bases/radix/ui/{alert,aspect-ratio,badge,breadcrumb,bubble,button,card,direction,empty,input,kbd,label,marker,message,native-select,separator,skeleton,spinner,table,textarea,toggle}.tsx`
- `ui/reference/shadcn-ui/apps/v4/registry/bases/radix/hooks/use-mobile.ts`
- `ui/reference/shadcn-ui/apps/v4/content/docs/components/radix/typography.mdx`
- `ui/monoxus/src/{button.rs,label.rs,separator.rs,aspect_ratio.rs,toggle.rs,foundation/shared.rs,field/runtime.rs}`
- Local substrate: `monoxus v0.2.3`, `oxidase v0.4.11`, `dioxus 0.8.0-alpha.4`, `blitz techton-main-v0.3.13`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Atomic `monoxus` D0 Components (6) + `hooks/use_mobile` (Task B1.1)
- Update `crates/registry/Cargo.toml`: add `oxidase = { workspace = true }`, `native = ["monoxus/native", "oxidase/native"]`, and `#[target.'cfg(target_arch = "wasm32")'.dependencies] web-sys = { version = "0.3", features = ["Window", "MediaQueryList", "Event", "EventTarget"] }, wasm-bindgen = "0.2"`.
- **`hooks/use_mobile.rs`** (`DEC-B1-01`): `pub const MOBILE_BREAKPOINT: f64 = 768.0;` + `pub fn use_is_mobile() -> Signal<bool>` (SSR-safe `false`, cross-host initial measurement via `oxidase::window().inner_width().await`, plus `#[cfg(target_arch = "wasm32")]` live `match_media("(max-width: 767px)")` `"change"` listener with `use_drop` cleanup).
- **`ui/button.rs`** (`DEC-B1-05`): `Button`, `ButtonProps`, `ButtonVariant` (`Default|Outline|Secondary|Ghost|Destructive|Link`), `ButtonSize` (`Default|Xs|Sm|Lg|Icon|IconXs|IconSm|IconLg`), `button_variants()`, wraps `monoxus::Button`, emits `data-slot="button"`, `data-variant`, `data-size`, preserves `gui_test_id: Option<String>` (`id` fallback + `data-gui-test-id`), forwards `child` + `attributes`.
- **`ui/label.rs`**: `Label`, `LabelProps`, wraps `monoxus::Label`, emits `data-slot="label"`, `.cn-label` base classes.
- **`ui/separator.rs`** (`DEC-B1-02`): `Separator`, `SeparatorProps`, re-exports `SeparatorOrientation`, wraps `monoxus::Separator` with `#[props(default = true)] pub decorative: bool`, `data-slot="separator"`.
- **`ui/aspect_ratio.rs`**: `AspectRatio`, `AspectRatioProps`, wraps `monoxus::AspectRatio`, `data-slot="aspect-ratio"`.
- **`ui/direction.rs`**: `DirectionProvider`, `DirectionProviderProps` (`dir` / `direction` alias), `use_direction(Option<Direction>) -> Direction` wrapping `monoxus::foundation::shared::use_direction_context` (NOT pure `resolve_direction`), re-exports `Direction`.
- **`ui/toggle.rs`**: `Toggle`, `ToggleProps`, `ToggleVariant` (`Default|Outline`), `ToggleSize` (`Default|Sm|Lg`), `toggle_variants()`, wraps `monoxus::Toggle`, emits `data-slot="toggle"`, `.cn-toggle` base classes.

### 1.2 Pure HTML D0 Batch A (8 Components, Task B1.2)
All polymorphic parts use `child: Option<Callback<Vec<Attribute>, Element>>` + `monoxus::foundation::compose::merge_props` with pre-merged `crate::utils::cn(...)`. All Blitz `:has()`/`@container` mitigations (`DEC-B1-04`) included as additive default-`false` props:
1. **`ui/alert.rs`**: `Alert` (`AlertVariant::{Default, Destructive}`, `has_icon`, `has_action`), `AlertTitle`, `AlertDescription`, `AlertAction`.
2. **`ui/badge.rs`**: `Badge` (`BadgeVariant::{Default, Secondary, Destructive, Outline, Ghost, Link}`, `badge_variants()`, polymorphic `child`, `icon_start`, `icon_end`).
3. **`ui/breadcrumb.rs`**: `Breadcrumb`, `BreadcrumbList`, `BreadcrumbItem`, `BreadcrumbLink` (polymorphic `child`), `BreadcrumbPage`, `BreadcrumbSeparator` (default `crate::icons::ChevronRight` w/ `cn-rtl-flip`), `BreadcrumbEllipsis` (`crate::icons::MoreHorizontal` + `sr-only` "More").
4. **`ui/bubble.rs`**: `BubbleGroup`, `Bubble` (`BubbleVariant` 7 variants, `BubbleAlign::{Start, End}`), `BubbleContent` (polymorphic `child`), `BubbleReactions` (`BubbleReactionsSide::{Top, Bottom}`, `interactive`).
5. **`ui/card.rs`**: `Card` (`CardSize::{Default, Sm}`, `has_cover`, `has_footer`), `CardHeader` (`has_action`, `has_description`), `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`.
6. **`ui/empty.rs`**: `Empty`, `EmptyHeader`, `EmptyMedia` (`EmptyMediaVariant::{Default, Icon}`), `EmptyTitle`, `EmptyDescription`, `EmptyContent`.
7. **`ui/kbd.rs`**: `Kbd`, `KbdGroup`.
8. **`ui/marker.rs`**: `Marker` (polymorphic `child`, exact upstream `data-slot="marker"` & `.cn-marker`).

### 1.3 Pure HTML D0 Batch B (7 Components) + Module/Catalog Wiring (Task B1.3)
1. **`ui/input.rs`** (`DEC-B1-03`): `Input` (`data-slot="input"`, `.cn-input`, wires `monoxus::field::use_field_control_with_id` + `merge_props`).
2. **`ui/message.rs`**: `Message` (`MessageAlign`, `has_footer`, `ghost_bubble`), `MessageAvatar`, `MessageContent`, `MessageHeader`, `MessageFooter`, `MessageActions`, `MessageAction`, `MessageTimestamp` (matching exact exports in `reference/shadcn-ui/.../ui/message.tsx`).
3. **`ui/native_select.rs`** (`DEC-B1-03`, `DEC-B1-04`): `NativeSelect` (`NativeSelectSize::{Default, Sm}`, `disabled` forwarding + wrapper opacity fallback, `crate::icons::ChevronDown`, wires `use_field_control_with_id`), `NativeSelectOption`, `NativeSelectOptGroup`.
4. **`ui/skeleton.rs`**: `Skeleton` (`data-slot="skeleton"`, `.cn-skeleton animate-pulse`).
5. **`ui/spinner.rs`**: `Spinner` (`role="status"`, `aria-label="Loading"`, wraps `crate::icons::Loader2` with `animate-spin` and overrides `"aria-hidden"`).
6. **`ui/table.rs`** (`DEC-B1-04`): `Table`, `TableHeader`, `TableBody`, `TableFooter`, `TableHead` (`has_checkbox`), `TableRow` (`expanded`), `TableCell` (`has_checkbox`), `TableCaption`.
7. **`ui/textarea.rs`** (`DEC-B1-03`, `DEC-B1-04`): `Textarea` (`data-slot="textarea"`, `.cn-textarea`, explicit `min-h-16` + `rows` support for Blitz parity, wires `use_field_control_with_id`).
8. **Wiring**: `crates/registry/src/ui/mod.rs`, `crates/registry/src/lib.rs`, `crates/registry/registry.json` (register all 21 UI components + `use-mobile` hook = 25 total items), root `src/lib.rs` re-exporting `shadcn_dioxus_registry::ui::*` & `hooks::*` (removing legacy `src/button.rs`).

### 1.4 Site Demos & Docs for All 22 Wave B1 Components (Task B1.4)
- Author live demos under `site/src/demos/` registered in `register_demos!` (`alert-demo`, `aspect-ratio-demo`, `badge-demo`, `breadcrumb-demo`, `bubble-demo`, `button-demo` [upgraded to showcase variants/sizes], `card-demo`, `direction-demo`, `empty-demo`, `input-demo`, `kbd-demo`, `label-demo`, `marker-demo`, `message-demo`, `native-select-demo`, `separator-demo`, `skeleton-demo`, `spinner-demo`, `table-demo`, `textarea-demo`, `toggle-demo`, `typography-demo`).
- Author all 22 `/docs/components/<name>` pages under `site/content/components/*.md` using `<ComponentPreview name="<slug>-demo" />` and `<ComponentSource name="<slug>" />` (except docs-only `typography.md`).

---

## 2. Failure-Mode Verification Assertions (Task B1.5)

1. **Workspace & Dual-Target Compiles**:
   - `cargo test --workspace` passes with 0 failures (including Wave B1 unit tests for variant class strings, `Separator` default `decorative = true`, `Button` `gui_test_id`, Blitz mitigation props, and `VirtualDom` mount tests).
   - `cargo check -p shadcn-dioxus-schema -p shadcn-dioxus-registry -p shadcn-dioxus --target wasm32-unknown-unknown` exits 0.
   - `cargo check -p shadcn-dioxus --features native --example playground` exits 0.
2. **8-Style Registry Compiler Proof**:
   - `cargo run -p xtask -- build-registry --output site/public/r` succeeds across ALL 8 styles x 25 items (`utils`, `icons`, `styles`, `use-mobile`, + 21 B1 components) with ZERO leaked non-allowlisted `cn-*` tokens and valid `RegistryItem` JSON round-trips.
3. **Site Docs & SSG Route Proof**:
   - `cargo test --manifest-path site/Cargo.toml --features server` passes, verifying all 22 `/docs/components/<name>` routes resolve and compile cleanly.
   - `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown` exits 0.
4. **Read-Only Conformance Audit**: Independent `b1-auditor` (`gemini-4-neon-high`) confirms 100% parity with this ledger before commit.
