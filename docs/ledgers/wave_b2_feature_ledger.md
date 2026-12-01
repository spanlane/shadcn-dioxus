# Wave B2 Exhaustive Feature Ledger: Form Controls & D1 Pure HTML Composites (16 Components)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_b2_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4NDVS660BKZJJNKDGAG` (`Wave B2`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Truth State**: `[contract-implemented]` (Verified via workspace tests [93 passed], dual-target `wasm32` + `native` checks, 8-style `xtask build-registry` [41 items/style], `site/` server tests [6/6] + `wasm32` check, and read-only Conformance Audit PASS with 0 blocking defects; decisions recorded in `docs/DECISION_LOG.md` `DEC-B2-01..05`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui/apps/v4/registry/bases/radix/ui/{checkbox,radio-group,switch,slider,progress,avatar,input-otp,accordion,collapsible,tabs,toggle-group,field,input-group,button-group,item,attachment}.tsx`
- `ui/monoxus/src/{checkbox,radio_group,switch,slider,progress,avatar,pin_input,accordion,collapsible,tabs,toggle_group,field}`
- `ui/shadcn-dioxus/crates/registry/styles/style-{vega,nova,maia,lyra,mira,luma,sera,rhea}.css`
- Local substrate: `monoxus v0.2.3`, `dioxus 0.8.0-alpha.4`, `blitz techton-main-v0.3.13`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Form Controls & Media `monoxus` D0 Components (6 Components, Task B2.1)
1. **`ui/checkbox.rs`**: `Checkbox` (wraps `monoxus::checkbox::CheckboxRoot` + internal `monoxus::checkbox::CheckboxIndicator` rendering `crate::icons::Check`), re-exports `CheckedState`. Emits `data-slot="checkbox"` and `data-slot="checkbox-indicator"`, `.cn-checkbox` + `.cn-checkbox-indicator`, forwards `checked`, `default_checked`, `on_checked_change`, `disabled`, `required`, `read_only`, `invalid`, `name`, `value`, `form`, `aria_describedby`, `child`, `attributes`.
2. **`ui/radio_group.rs`**: `RadioGroup` (`monoxus::radio_group::RadioGroupRoot`), `RadioGroupItem` (`monoxus::radio_group::RadioGroupItem` + internal `RadioGroupIndicator` with `.cn-radio-group-indicator-icon` dot `<span>`), re-exports `RadioGroupOrientation`. Per `DEC-B2-01`, `RadioGroupItem` reads `monoxus::radio_group::try_use_radio_group_context()` and pushes `aria-invalid="true"` when invalid.
3. **`ui/switch.rs`**: `Switch` (`monoxus::switch::SwitchRoot` + internal `monoxus::switch::SwitchThumb`), `SwitchSize` (`Default`, `Sm`), emits `data-slot="switch"`, `data-size="default"|"sm"`, `data-slot="switch-thumb"`, `.cn-switch` + `.cn-switch-thumb`.
4. **`ui/slider.rs`**: `Slider` (`monoxus::slider::{SliderRoot, SliderTrack, SliderRange, SliderThumb}`), re-exports `SliderValue`, `Orientation as SliderOrientation`, `SliderThumbOrderPolicy`, `SliderThumbAlignment`. Computes thumb count from `value`/`default_value` (1 for single or default, `N` for multi-thumb values), emits `data-slot="slider"`, `"slider-track"`, `"slider-range"`, `"slider-thumb"`, `.cn-slider*`.
5. **`ui/progress.rs`**: `Progress` (`monoxus::progress::{ProgressRoot, ProgressIndicator}`), computes `translateX(-{100 - pct}%)` inline transform style on `ProgressIndicator` from `(value, min, max)`, emits `data-slot="progress"` & `"progress-indicator"`, `.cn-progress` & `.cn-progress-indicator`.
6. **`ui/avatar.rs`**: `Avatar` (`monoxus::avatar::AvatarRoot`, `AvatarSize::{Default, Sm, Lg}`, `data-size`), `AvatarImage` (`monoxus::avatar::AvatarImage`), `AvatarFallback` (`monoxus::avatar::AvatarFallback`), plus pure HTML parts `AvatarBadge`, `AvatarGroup`, `AvatarGroupCount` (with optional `size: Option<AvatarSize>` Blitz fallback per `DEC-B2-05`). Re-exports `AvatarImageLoadingStatus`.

### 1.2 Disclosure, Navigation, OTP & Field `monoxus` Components (6 Components, Task B2.2)
7. **`ui/input_otp.rs`**: `InputOTP` (`monoxus::pin_input::PinInputRoot`), `InputOTPGroup` (`<div>`, reads `try_use_pin_input_context()` for Blitz-safe invalid border/ring), `InputOTPSlot` (`monoxus::pin_input::PinInputCell`, per `DEC-B2-01` reads `use_pin_input_context()` to push `data-active="true"|"false"` + `aria-invalid="true"` and render cell char + animated fake caret `.cn-input-otp-caret`/`.cn-input-otp-caret-line`), `InputOTPSeparator` (`<div role="separator">` + `crate::icons::Minus`). Re-exports `PinInputPattern`, `PinInputMode`, `PinInputAutoComplete`, `PinInputTextAlign`.
8. **`ui/accordion.rs`**: `Accordion` (`monoxus::accordion::AccordionRoot`), `AccordionItem`, `AccordionTrigger` (wraps `AccordionHeader { class: "flex" }` + `monoxus::accordion::AccordionTrigger` + `ChevronDown` & `ChevronUp` `.cn-accordion-trigger-icon`), `AccordionContent` (wraps `monoxus::accordion::AccordionContent` + inner `.cn-accordion-content-inner` div). Re-exports `AccordionMode`, `AccordionOrientation`, `AccordionDirection`.
9. **`ui/collapsible.rs`**: `Collapsible` (`monoxus::collapsible::CollapsibleRoot`), `CollapsibleTrigger`, `CollapsibleContent`. Thin `data-slot="collapsible*"` wrappers preserving `child` and all `monoxus` props.
10. **`ui/tabs.rs`**: `Tabs` (`monoxus::tabs::TabsRoot`), `TabsList` (`monoxus::tabs::TabsList`, `TabsListVariant::{Default, Line}`, `tabs_list_variants()`, `data-variant`), `TabsTrigger` (`monoxus::tabs::TabsTrigger`), `TabsContent` (`monoxus::tabs::TabsContent`). Re-exports `TabsOrientation`, `TabsDirection`, `TabsActivationMode`.
11. **`ui/toggle_group.rs`**: `ToggleGroup` (`monoxus::toggle_group::ToggleGroupRoot` + `ToggleGroupContext` carrying `variant`, `size`, `spacing`, `orientation`, default `spacing = 2` per `DEC-B2-04`, emits `data-variant`, `data-size`, `data-spacing`, `--gap` + Blitz gap fallback), `ToggleGroupItem` (`monoxus::toggle_group::ToggleGroupItem`, composes `crate::ui::toggle::toggle_variants`). Re-exports `ToggleGroupMode`, `ToggleGroupOrientation`.
12. **`ui/field.rs`**: `FieldSet` (`monoxus::field::FieldSet`), `FieldLegend` (`monoxus::field::FieldLegend`), `FieldGroup` (`<div>`), `Field` (`monoxus::field::FieldRoot`, per `DEC-B2-01` pushes `data-invalid="true"`/`data-disabled="true"` when set, `FieldOrientation::{Vertical, Horizontal, Responsive}`), `FieldContent` (`<div>`), `FieldLabel` (`monoxus::field::FieldLabel`), `FieldTitle` (`<div data-slot="field-label">`), `FieldDescription` (`monoxus::field::FieldDescription`), `FieldSeparator` (`<div>` + `crate::ui::separator::Separator` + optional label span), `FieldError` (`monoxus::field::FieldError` with built-in dedupe + `[&_ul]` styling per `DEC-B2-03`). Re-exports `FieldOrientation`, `FieldLegendVariant`, `FieldErrorLiveMode`, `FieldControl`, `use_field_control`.

### 1.3 Depth-1 Pure HTML Composites (4 Components + Wiring, Task B2.3)
13. **`ui/input_group.rs`**: `InputGroup` (provides `InputGroupContext { control: Signal<Option<Rc<MountedData>>> }` per `DEC-B2-02`, Blitz fallback props `has_block_addon`, `has_textarea`, `disabled`, `invalid`), `InputGroupAddon` (`InputGroupAddonAlign::{InlineStart, InlineEnd, BlockStart, BlockEnd}`, `has_button`, clicks call `mounted.set_focus(true)`), `InputGroupButton` (`InputGroupButtonSize::{Xs, Sm, IconXs, IconSm}`, wraps `crate::ui::button::Button`, calls `evt.stop_propagation()`), `InputGroupText` (`<span>`), `InputGroupInput` (wraps `crate::ui::input::Input`, attaches `onmounted` + `data-slot="input-group-control"`), `InputGroupTextarea` (wraps `crate::ui::textarea::Textarea`, attaches `onmounted` + `data-slot="input-group-control"`).
14. **`ui/button_group.rs`**: `ButtonGroup` (`ButtonGroupOrientation::{Horizontal, Vertical}`, `button_group_variants()`, `nested: bool`), `ButtonGroupText` (polymorphic `child`, `outlined: bool`), `ButtonGroupSeparator` (wraps `crate::ui::separator::Separator`, default `Vertical`).
15. **`ui/item.rs`**: `ItemGroup` (`role="list"`, `size: Option<ItemSize>`), `ItemSeparator` (wraps `Separator`, default `Horizontal`), `Item` (`ItemVariant::{Default, Outline, Muted}`, `ItemSize::{Default, Sm, Xs}`, `item_variants()`, polymorphic `child`), `ItemMedia` (`ItemMediaVariant::{Default, Icon, Image}`, `item_media_variants()`, `has_description: bool`), `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemHeader`, `ItemFooter`.
16. **`ui/attachment.rs`**: `Attachment` (`AttachmentState::{Idle, Uploading, Processing, Error, Done}`, `AttachmentSize::{Default, Sm, Xs}`, `AttachmentOrientation::{Horizontal, Vertical}`, `attachment_variants()`, Blitz fallbacks `interactive`, `has_content`, `has_media`), `AttachmentMedia` (`AttachmentMediaVariant::{Icon, Image}`, `attachment_media_variants()`), `AttachmentContent`, `AttachmentTitle`, `AttachmentDescription`, `AttachmentActions`, `AttachmentAction` (wraps `Button`, default `Ghost` + `IconXs`), `AttachmentTrigger` (polymorphic `child`), `AttachmentGroup` (`no-scrollbar` per `DEC-B2-04`).
17. **Catalog & Crate Wiring**: Register all 16 new modules in `crates/registry/src/ui/mod.rs` (preserving zero symbol collisions across all 37 UI modules) and add all 16 `registry:ui` entries to `crates/registry/registry.json` (total 41 items: 3 core + 1 hook + 21 B1 + 16 B2). Note: every Copy-Own `#[cfg(test)]` MUST use per-token assertions (never raw `.cn-*` single-token equality or colliding `tw_merge` overrides) so consumer tests pass across all 8 expanded styles!

### 1.4 Site Demos & Docs (16 Components, Task B2.4)
- Author 16 interactive demos under `site/src/demos/` (`accordion_demo.rs`, `attachment_demo.rs`, `avatar_demo.rs`, `button_group_demo.rs`, `checkbox_demo.rs`, `collapsible_demo.rs`, `field_demo.rs`, `input_group_demo.rs`, `input_otp_demo.rs`, `item_demo.rs`, `progress_demo.rs`, `radio_group_demo.rs`, `slider_demo.rs`, `switch_demo.rs`, `tabs_demo.rs`, `toggle_group_demo.rs`) and register all 16 in `site/src/demos/mod.rs` (38 demos total).
- Author 16 markdown doc pages under `site/content/components/<slug>.md` with `<ComponentPreview>`, `<Steps>`, `<ComponentSource>`, usage, and accessibility/Blitz notes (38 component doc pages total).

---

## 2. Explicit Scope Boundaries (Approved Divergences / Deferred)
- **Copy-Own `#[cfg(test)]` hygiene**: All Wave B2 unit tests verify per-token class membership or `VirtualDom` behavior so expanded 8-style registry JSON passes consumer `cargo test` cleanly.
- **No `monoxus` fork**: Attribute-value differences (`data-invalid="true"`, `data-active="true"`, `aria-invalid="true"`) are resolved inside `shadcn-dioxus` wrappers via `merge_props` (`DEC-B2-01`).
- **Live Browser + Blitz Native `[runtime-proven]`**: Deferred to Wave E (`01M8S8HX9`); Wave B2 closes at `[contract-implemented]` after dual-target compilation, workspace/site tests, 8-style `xtask build-registry`, and read-only Conformance Audit.

---

## 3. Verification & Proof Matrix
| Gate | Command | Pass Criterion |
|---|---|---|
| Workspace tests | `cargo test --workspace` | All unit & CLI E2E tests pass, 0 warnings |
| Dual-target WASM | `cargo check -p shadcn-dioxus-schema -p shadcn-dioxus-registry -p shadcn-dioxus --target wasm32-unknown-unknown` | Exit 0, 0 warnings |
| Dual-target Native | `cargo check -p shadcn-dioxus --features native --example playground` | Exit 0, 0 warnings |
| 8-style registry build | `cargo run -p xtask -- build-registry --output site/public/r` | 8 styles x 41 items/style, 0 leaked `cn-*` tokens |
| Site server + WASM | `cargo test --manifest-path site/Cargo.toml --features server` + `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown` | All tests pass, exit 0 |
| Conformance Audit | Read-only `b2-auditor` (`gemini-4-neon-high`) | PASS (0 blocking defects) |
