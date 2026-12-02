# `shadcn-dioxus` Option A Follow-Up Exhaustive Feature Ledger: `crates/primitives` (`message_scroller`, `questionnaire`) & Downstream Sync (`drawer`, `resizable`, `carousel`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_b5_primitives_migration_ledger.md`  
**Upstream Coordination**: Handoff DM `msg #140 -> #143 -> #144` with `26.12.02. shadcn-dioxus` (`agy:91c1a059-77a5-4b65-9a27-23b3f543747e`), following `ui/ui-sdk` `d76dc1a` and `ui/monoxus` `5b1d8f2`  
**Truth State**: `[verified-pass]` (All 5 decisions `PRIM-01`..`PRIM-05` ratified via `msg #146`; all 4 implementation slices verified and audited PASS via `shadcn-auditor` at board `#84`)  
**Authoritative References**:
- `ui/reference/shadcn-ui/packages/react/src/message-scroller/` (all modules)
- `ui/reference/shadcn-ui/packages/react/src/questionnaire/` (all modules)
- `ui/reference/shadcn-ui/packages/react/src/use-render/index.ts`
- `ui/reference/shadcn-ui/apps/v4/registry/bases/{radix,base}/ui/{message-scroller,questionnaire,drawer,resizable,carousel}.tsx`
- Prior baseline commits: `ui/ui-sdk@992295a` and `ui/monoxus@91ecf05` (with all audit defects enumerated below)

---

## 1. Proposed Architecture & Open Decisions (For User Ratification via `91c1a059`)

| ID | Scope | Proposed Decision | Reference Basis | Alternative / Trade-off |
| :--- | :--- | :--- | :--- | :--- |
| `PRIM-01` | `crates/primitives` (`shadcn-dioxus-primitives`) crate boundary | Depend on `dioxus`, `oxidase` (`native` feature forwarded), `ui-sdk` (`default-features = false, features = ["std", "foundation"]`), `futures-timer`, and `#[cfg(target_arch = "wasm32")] web-sys` (`Window`, `Document`, `Element`, `HtmlElement`, `CssStyleDeclaration`, `ScrollToOptions`, `ScrollBehavior`). **Zero `monoxus` dependency**; provide local `merge_props` + `use_stable_id` + `oxidase` DOM helpers (~120 LOC) and re-export `merge_props` from `shadcn_dioxus_primitives`. | `ui/monoxus/src/foundation/mod.rs:7` (`browser` is `pub(crate)` anyway); `xtask/src/dep_extractor.rs:41-88` auto-extracts `shadcn-dioxus-primitives@0.0.1` for emitted JSON when `message_scroller.rs` and `questionnaire.rs` use `shadcn_dioxus_primitives::merge_props`. | Depending on `monoxus` pulls 48+ primitives, `oxidase-floating-ui`, and couples release cadence + emitted JSON deps to `monoxus@0.2.3`. |
| `PRIM-02` | `message_scroller` config props & `on_pointer_down` | Accept all 5 config props (`auto_scroll`, `default_scroll_position`, `scroll_edge_threshold`, `scroll_previous_item_peek`, `scroll_margin`) + `on_visibility_change` on `MessageScrollerProvider` and `preserve_scroll_on_prepend` on `MessageScrollerViewport`, while retaining optional override props on `MessageScroller` (`Root`) and keeping `on_pointer_down` on `Viewport` as a pure pass-through user prop (zero scroll-intent side effect; internal user-scroll intent uses `onwheel`, `ontouchmove`, `onkeydown`). | `reference/shadcn-ui/.../message-scroller/types.ts:82-104`, `components.tsx:177-193,226-229`; preserves backward compatibility with `registry/src/ui/message_scroller.rs`, `message_scroller_demo.rs`, `playground`, and `native_b5_test.rs`. | Strict move to `Provider`/`Viewport` only would require breaking `Root` prop removals across 4 consumers. |
| `PRIM-03` | `message_scroller` `wasm32` visibility | Use unified layout-rect visibility (`compute_visibility_state(..., None)`) across both Web and Blitz Native. | `reference/shadcn-ui/.../message-scroller/geometry.ts:37-106`; ensures identical Web/Native visibility behavior without adding `IntersectionObserver` complexity unless large-list profiling needs it. | Wiring `web_sys::IntersectionObserver` with `rootMargin` on `wasm32` only introduces Web-vs-Native divergence. |
| `PRIM-04` | `questionnaire` multi-input payload & `no_validate = false` | Keep `input: String` (first selected filled input) AND add `inputs: Vec<String>` on `QuestionnaireItemValue` / `QuestionnaireValueChange`. Keep custom state validation cross-platform; document `no_validate = false` native HTML5 `reportValidity()` as browser-native (`wasm32`) only. | `reference/shadcn-ui/.../questionnaire/use-questionnaire-input.ts:15,41`, `use-questionnaire-item.ts:285-304`; preserves `questionnaire_demo.rs:86-87`. | Replacing `input: String` with `inputs: Vec<String>` would break existing demo/consumer code. |
| `PRIM-05` | Downstream sync for `drawer`, `resizable`, `carousel` | - `resizable`: update `tests/native_b5_test.rs:411,458` (`flex: 0 0` -> `flex: 0 1`), re-export `OptionalResizableSize`/`ResizableSize`/`ResizableStorageHandle`, expose `auto_save_id`/`storage`/`order`/`direction: Option<ResizableDirection>`/`ResizableSize` props backward-compatibly.<br>- `drawer`: forward `dir`, `on_dismiss_attempt`, `on_open_change_details`, add `DrawerOutlet` wrapper export, and **keep `should_scale_background = true`** default on shadcn `Drawer` (preserving existing `crates/registry/src/ui/drawer.rs:72` compatibility; only scales when `DrawerOutlet` is mounted).<br>- `carousel`: keep `disabled: effective_disabled` on `Button` (`carousel.rs:269,336`, already confirmed in `msg #144`) and keep upstream 5-export surface unchanged. | `reference/shadcn-ui/apps/v4/registry/bases/{radix,base}/ui/{drawer,resizable,carousel}.tsx`; `ui/monoxus` `5b1d8f2`. | Changing `Drawer.should_scale_background` default to `false` would diverge from upstream `shadcn-ui/drawer.tsx`. |

---

## 2. Exhaustive Remediation Surface (`shadcn-dioxus-primitives`)

### 2.1 `shadcn_dioxus_primitives::message_scroller` (Fixes All 3 Core Major + 2 Runtime Critical + 6 Runtime Major Defects)

#### Pure Headless Core (`crates/primitives/src/message_scroller/{types,geometry,state,attrs}.rs`)
1. **`DefaultScrollPosition::Start` pending guard** (`use-message-scroller-refs.ts:125-131`):
   - Arm `pending_default_scroll = matches!(pos, Some(DefaultScrollPosition::End | DefaultScrollPosition::LastAnchor))` so `Start` never emits `data-pending-scroll=""` (`invisible`).
2. **Monotonic `ItemKey(u64)` identity** (`use-message-scroller-refs.ts:82,96-102,123`):
   - Add `pub struct ItemKey(pub u64)` to `ItemGeometry`.
   - Key `handled_scroll_anchors: BTreeSet<ItemKey>`, `anchored_item_key: Option<ItemKey>`, `previous_first_item_key: Option<ItemKey>`, and `PrependAnchor { item_key: ItemKey, message_id: Option<String>, viewport_top: f64 }` by `ItemKey`.
   - Eliminates infinite re-anchor & stuck `AnchoredToMessage` when `scroll_anchor: true` items have `message_id: None`, and enables `did_prepend` detection even when `items[0].message_id` is `None`.
3. **Post-command `CapturePrependAnchor`** (`use-message-scroller-controller.ts:280-281,491-492`):
   - Emit `MessageScrollerCommand::CapturePrependAnchor` at the end of `handle_content_change` instead of capturing pre-command stale geometry; runtime re-measures live DOM after executing `ScrollTo`/`AdjustScrollTop`/`SetTailSpacerHeight` and calls `state.capture_prepend_anchor(&post_items, &post_viewport)`.
4. **Unclamped `target_top`, flex-gap spacer, `scroll_to_end`, & `MessageScrollerSpacerAttrs`**:
   - Pass unclamped `raw_target_top = element_scroll_top(...)` into `tail_spacer_height(...)`, clamping `raw_target_top.max(0.0)` only for `ScrollTo`.
   - Store `spacer_gap: f64` (`set_spacer_gap`); add `MessageScrollerSpacerAttrs` (`aria_hidden: "true"`, `data_message_scroller_spacer: ""`, `hidden`, `height_px`, `margin_top_px: (height_px > 0.0 && spacer_gap > 0.0).then_some(-spacer_gap)`, `inline_style()`).
   - In `scroll_to_end`: compute target from pre-spacer `effective_scroll_height = (viewport.scroll_height - cleared_spacer).max(0.0)` (or `content_bottom`), sync `self.autoscrolling` with emitted `ScrollTo { autoscrolling }`, and emit `CommitState` from `scroll_to_start`, `scroll_to_end`, and `scroll_to_item`.
5. **UserScrollKey `"Spacebar"` alias**:
   - Accept `" "`, `"Space"`, and `"Spacebar"` in `UserScrollKey::from_key_str`.

#### Dioxus Runtime & Components (`crates/primitives/src/message_scroller/{runtime,components}.rs`)
1. **Reactive `handle_content_change()`** (fixes Critical #1):
   - Maintain `items_rev: Signal<u64>` incremented in `register_item`/`unregister_item`; in `MessageScrollerContent`, `use_effect` subscribes to `(content_id, mounted_rev(), items_rev())`, awaits `oxidase::frame::next_frame()`, and invokes `runtime.handle_content_change()`.
2. **True document-order item measurement** (fixes Critical #2):
   - Order registered items via `oxidase::dom::Document::current().query_descendant_order(&content_id, &dom_ids)` (cross-host Web + Blitz Native) before measuring rects; fallback to `rect.y` / explicit headless `item_geometries` order only when DOM is absent.
3. **Real `BlockPadding` & flex-gap measurement + zero synthetic `40.0px` fabrication**:
   - `wasm32`: read `padding-block-start`/`padding-top`, `padding-block-end`/`padding-bottom`, and `row-gap`/`gap` via `web_sys::Window::get_computed_style`.
   - Native (`feature = "native"`): derive vertical inset via `measure_rect_with_box(BorderBox)` vs `ContentBox` where available (`BlockPadding::ZERO` fallback).
   - Remove hardcoded `(idx as f64) * 40.0` fabrication; use real `oxidase` `measure_rect` and `Element::{scroll_y_sync, scroll_height_sync, client_height_sync}`.
4. **Honor `ScrollBehavior::Smooth`**:
   - `wasm32`: `web_sys::Element::scroll_to_with_scroll_to_options` (`ScrollToOptions` + `ScrollBehavior::Smooth | Instant | Auto`).
   - Native: `el.scroll_to_sync(0.0, clamped_top)`.
5. **User scroll intent, scroll dedup, & ResizeObserver rAF coalescing**:
   - Replace internal `onpointerdown` scroll-intent hook with `ontouchmove` (alongside `onwheel` and `onkeydown`); preserve `on_pointer_down` as pure user passthrough (`PRIM-02`).
   - Deduplicate scroll listeners (`onscroll` on `wasm32`, `observe_element_scroll` on `native`).
   - Coalesce `ResizeObserver` callbacks with an in-flight flag + `oxidase::frame::next_frame().await`.
6. **Component parity**:
   - `MessageScrollerButton`: guard `if !is_active { return; }`, call `el.blur_sync()` before scrolling.
   - `MessageScrollerContent`: render `data-message-scroller-spacer=""` using `MessageScrollerSpacerAttrs` (preserving spacer cleanly and exposing `spacer_class_name: Option<String>`).
   - `MessageScrollerProvider`: accept all 5 config props + `on_visibility_change`; `configure()` syncs ALL config fields live; `MessageScrollerViewport` accepts `preserve_scroll_on_prepend: Option<bool>`.

---

### 2.2 `shadcn_dioxus_primitives::questionnaire` (Fixes All 1 Core Major + 3 Runtime Critical + 4 Runtime Major Defects)

#### Pure Headless Core (`crates/primitives/src/questionnaire/{types,collection,relationships,state,attrs}.rs`)
1. **Short-circuit `validate_all_and_submit`** (`use-questionnaire-root.ts:342-344`):
   - Stop immediately on the first `!self.validate_item(name)` so later unanswered items remain `validation_attempted = false`.
2. **Enabled-only active item gating** (`use-questionnaire-root.ts:142-161`):
   - Gate `skip_navigation_state` and `active_item_status` on `collection.enabled_index_of(name).is_some()`.
3. **Complete `data-*` attribute parity** (`use-render/index.ts:137-169`, `components.tsx:62,98,237,268`):
   - `QuestionnaireProgressAttrs`: add `data-current`, `data-total`, `data-first`, `data-last`.
   - `QuestionnaireChoiceInputAttrs`: add `data-shortcut`, `data-type`.
   - `QuestionnaireRootAttrs`: expose and emit `data-current`, `data-total`.
   - `QuestionnaireChoiceShortcutAttrs`: emit `data-shortcut`.
4. **Per-input `disabled` & multiple `Input` entries per item** (`use-questionnaire-input.ts:15,33,41`):
   - Track ordered `QuestionnaireInputEntry { id, disabled, input_type, value, default_value, selected }` per item (auto-creating `"default"` slot when `def.has_input` without explicit inputs).
   - Generalize `QuestionnaireAnswerTarget::Input(String)` and `QuestionnaireFocusTarget::Input { item_name, input_id }`; compute `has_input_answer` over enabled inputs only.
   - Preserve `QuestionnaireItemValue.input: String` and add `inputs: Vec<String>` (`PRIM-04`).
5. **`ArrowRight` on last item & `QuestionnaireFocusOrigin`**:
   - Map `ArrowRight` `go_next() -> Ignored` to `QuestionnaireKeyOutcome::Consumed` (prevents default).
   - Pass `QuestionnaireFocusOrigin { Fieldset, Answer(QuestionnaireAnswerTarget), Other }` into `resolve_key_intent`/`move_answer_focus`; return `Ignored` when `Other` (buttons outside fieldset).
6. **In-place definition sync (`sync_definitions`)**:
   - Add `QuestionnaireState::sync_definitions(&mut self, defs)` + `sync_config(...)` updating `collection` in place without resetting `has_description`, `has_error`, `default_choices`, `default_input_value`, `skipped`, `validation_attempted`, `externally_invalid`, or single-answer selection ownership (clamping to first selected answer if `multiple` flips `true -> false`).

#### Dioxus Runtime & Components (`crates/primitives/src/questionnaire/{runtime,components}.rs`)
1. **Bind `onkeydown` on `QuestionnaireRoot` (`<form>`)** (fixes Critical #1, `use-questionnaire-root.ts:516`):
   - Shortcuts (`A-Z`/`1-9`, `Meta/Ctrl+Enter`, `ArrowLeft`/`ArrowRight`) work even when focus is on `Previous`/`Skip`/`Next`/`Submit`.
2. **Lifecycle-safe focus tracking** (fixes Critical #2):
   - Track `QuestionnaireFocusOrigin`, `is_text_entry`, `is_radio`, and `input_type` across `ChoiceInput`/`Input` `onfocus` & guarded `onblur`, `Item` (`<fieldset>`) `onfocus`, nav buttons `onfocus`, and step transitions so focusing `Input` never permanently locks out shortcuts on subsequent steps.
3. **In-place registration + `use_drop` unregistration** (fixes Critical #3):
   - Replace destructive `rebuild_state_preserving_answers` with `sync_definitions` + unique token refcounting (`use_drop` cleanup for `Item`, `Choice`, `Input`, `Description`, `Error`) and equality-guarded updates.
4. **Modifier guards & `event.repeat` gating** (fixes Major #1):
   - `ConfirmShortcut`: `(meta || ctrl) && !alt && !shift`; `Arrow*`: `!meta && !ctrl && !alt`; suppress execution (while still `prevent_default`) on `evt.is_auto_repeating()` for `ConfirmShortcut`, `ArrowLeft`, `ArrowRight`, `Enter`, and `Shortcut` (allow repeat on `ArrowUp`/`ArrowDown`).
5. **Volatile `<input>` bindings & `evt.checked()`** (fixes Major #2):
   - Emit volatile `Attribute::new("checked", attrs.checked, None, true)` on `ChoiceInput` and volatile `Attribute::new("value", current_value, None, true)` on `Input`; sync `evt.checked()` in `ChoiceInput` `onchange`.
6. **Controlled/default props, custom `id` focus map, & invalid focus priority** (fixes Major #3):
   - Add `checked`/`default_checked`/`on_change` on `QuestionnaireChoice`, `value`/`default_value`/`disabled` on `QuestionnaireInput`, `on_status_change` on `QuestionnaireItem`.
   - Register custom DOM `id` overrides for focus targeting and prefer first enabled filled & selected `Input` -> first enabled answer control -> `<fieldset>` on invalid submit.

---

## 3. Bounded Implementation Slices & Failure-Mode Verification Criteria (Post-Approval)

1. **Slice S1 (`crates/primitives` scaffold + shared helpers)**: Create `crates/primitives/Cargo.toml` + `src/lib.rs` + `src/compose.rs` + `src/dom.rs`, wire into root `Cargo.toml`, `crates/registry/Cargo.toml`, and `crates/registry/registry.json`.
2. **Slice S2 (`crates/primitives/src/message_scroller/`)**: Full core + Dioxus runtime + unit & `#[cfg(feature = "native")]` tests covering:
   - `DefaultScrollPosition::Start` emits no `data-pending-scroll`.
   - `message_id: None` + `scroll_anchor: true` anchors once (no infinite loop, `handle_resize` does not stick).
   - Dynamic append/prepend triggers `handle_content_change` in true document order and preserves scroll position without overwriting `prepend_anchor`.
   - `onpointerdown` does NOT release `FollowingBottom`; `onwheel`/`ontouchmove`/`onkeydown` (`"Spacebar"`) do.
   - `MessageScrollerButton` ignores click when inactive, blurs, and renders `data-message-scroller-spacer=""` with negative flex-gap `margin-top`.
3. **Slice S3 (`crates/primitives/src/questionnaire/`)**: Full core + Dioxus runtime + unit & `#[cfg(feature = "native")]` tests covering:
   - `validate_all_and_submit` short-circuits at first invalid item (later unanswered items stay `aria-invalid` unset).
   - Shortcuts (`A-Z`/`1-9`, `Meta/Ctrl+Enter`) fire when focus is on `<form>` nav buttons (`Previous`/`Next`/`Submit`).
   - Focusing `Input` then advancing step clears `focused_is_text_entry` so shortcuts work on step 2.
   - Dynamic `Choice`/`Input`/`Description` mount preserves `aria-describedby`, `default_choices`, `reset()`, and single-answer choice selection.
   - `Alt`/`Cmd+ArrowLeft` ignored; `Progress` emits `data-current`/`total`/`first`/`last`; `ChoiceInput` emits volatile `checked` + `data-shortcut`/`data-type`.
4. **Slice S4 (Downstream registry, tests, docs, `DECISION_LOG.md`, & `xtask build-registry`)**:
   - Re-wire `crates/registry/src/ui/{message_scroller,questionnaire}.rs` to `shadcn_dioxus_primitives::*`.
   - Sync `crates/registry/src/ui/{drawer,resizable,carousel}.rs` per `PRIM-05`.
   - Update `tests/native_b5_test.rs:411,458` (`flex: 0 0` -> `flex: 0 1`), `site/content/components/{message-scroller,questionnaire}.md`, and `docs/DECISION_LOG.md` (superseding `DEC-B5-01/05/06` with `DEC-B5-07`).
   - Rebuild 8-style × 94-item registry via `cargo run -p xtask -- build-registry --output site/public/r` and verify emitted `message-scroller.json` / `questionnaire.json` dependencies list `shadcn-dioxus-primitives@0.0.1`.
5. **Verification & Conformance Audit Gate**:
   - `cargo test --workspace` (including `shadcn-dioxus-primitives` unit tests, CLI unit/E2E, MCP E2E, registry, schema, xtask)
   - `cargo test --features native --test native_ac4_test --test native_b4_test --test native_b5_test --test native_b6_test --test native_parity_test` + `cargo test -p shadcn-dioxus-primitives --features native`
   - `site/` `cargo test --features server` + `node --test worker/*.test.ts` + `cargo check --features web --target wasm32-unknown-unknown`
   - Independent read-only conformance audit (`gemini-4-neon-high`) before local `main` commit.

---

## 4. Empirical Verification Results

| Gate | Command | Result |
| :--- | :--- | :--- |
| Primitives unit + native | `cargo test -p shadcn-dioxus-primitives --features native` | Exit `0` (`29/29` passed: `24` unit + `2` `message_scroller_test` + `3` `questionnaire_test`) |
| Workspace tests | `cargo test --workspace` | Exit `0` (`264/264` passed: `38` CLI unit + `14` `cli_e2e` + `2` `mcp_e2e` + `24` `primitives` + `158` `registry` + `16` `schema` + `12` `xtask`) |
| Registry rebuild | `cargo run -p xtask -- build-registry --output site/public/r` | Exit `0` (`8` styles, `94` items/style, `7` base colors, `24` themes; all 8 styles emit `dependencies: ["shadcn-dioxus-primitives@0.0.1"]` and zero `monoxus` for `message-scroller.json` and `questionnaire.json`) |
| Blitz Native suites | `cargo test --features native --test native_ac4_test --test native_b4_test --test native_b5_test --test native_b6_test --test native_parity_test -- --test-threads=1` | Exit `0` (`18/18` passed: `1 + 3 + 5 + 3 + 6`) |
| Site server tests | `cd site && cargo test --features server` | Exit `0` (`9/9` passed) |
| Site worker tests | `cd site && node --test worker/*.test.ts` | Exit `0` (`35/35` passed) |
| Site WASM check | `cd site && cargo check --features web --target wasm32-unknown-unknown` | Exit `0` (zero warnings across `shadcn-dioxus-primitives`, `shadcn-dioxus-registry`, `shadcn-dioxus`, `shadcn-dioxus-site`) |
| Conformance audit | Independent read-only swarm worker `shadcn-auditor` (`gemini-4-neon-high`, board `#84`) | **Verdict: PASS** (`0 Critical`, `0 Major`, `4 Minor` non-blocking notes) |

### Non-Blocking `[Minor]` Audit Notes (Recorded for Future Follow-Up)
1. `crates/primitives/src/message_scroller/state.rs:137-142` & `runtime.rs:231-265`: When `<MessageScrollerProvider>` (`auto_scroll: None`) wraps `<MessageScrollerRoot auto_scroll: Some(true)>`, `Provider` initializes `configured = true` in `FreeScrolling`; `Root`'s `set_auto_scroll(true)` defers switching to `FollowingBottom` until the first `handle_content_change`/`commit_scroll_state`.
2. `crates/primitives/src/message_scroller/components.rs:188-190`: Dynamically clearing `Viewport.preserve_scroll_on_prepend` from `Some(false)` back to `None` retains the prior override because of the `is_some()` guard.
3. `crates/primitives/src/questionnaire/components.rs:614,1212` vs `state.rs:1189,1192`: Custom `id` props on `QuestionnaireDescription`/`QuestionnaireError` override the rendered `<p id>` while `aria-describedby` continues using the deterministic `QuestionnaireRelationships` ID (focus targets `root`/`item`/`choice`/`input` are mapped via `CustomIdRegistry`).
4. `crates/primitives/src/questionnaire/components.rs:719-727`: `QuestionnaireChoice.default_checked` initializes selection via `sync_controlled_choice` without adding to `ItemRuntimeState.default_choices` for `reset()`.
