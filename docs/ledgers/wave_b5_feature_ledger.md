# Wave B5 Exhaustive Feature Ledger: Monoxus Promotion Candidates (5 Components)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_b5_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4PT0YNW1C2VNNVY3QHC` (`Wave B5`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`  
**Cross-Repo Tracking**: `/ui-sdk` `01M8DZ9TTM3X6H7KVRAS6Z0XKX` (`drawer`, `resizable`), `/monoxus` `01M7RQMTCQF7368P7RMG1YEFZT` (`resizable`)  
**Truth State**: `[runtime-proven]` (All 5 primitives verified in `ui/ui-sdk` + `ui/monoxus` + `ui/shadcn-dioxus`, proven live in both Web Chromium `ego-browser` and Blitz Native `tests/native_b5_test.rs`, and audited PASS by read-only `b5-auditor`; decisions recorded in `docs/DECISION_LOG.md` `DEC-B5-01..06`)  
**Reference Baselines**:
- `reference/ui-sdk/packages/core/src/components/{drawer,resizable,carousel}/`
- `reference/shadcn-ui/packages/react/src/{message-scroller,questionnaire}/`
- `reference/shadcn-ui/apps/v4/registry/bases/radix/ui/{drawer,resizable,carousel,message-scroller,questionnaire}.tsx`
- `reference/shadcn-svelte/docs/src/lib/registry/ui/{drawer,resizable,carousel}/`
- `crates/registry/styles/style-*.css` (all 8 styles)

---

## 1. Author-in-Core-First Pipeline (`DEC-B5-01`)

### Stage 1: Pure `#![no_std]` + `alloc` Headless Cores in `ui/ui-sdk` (5 New Cargo Features)
All 5 modules forbid `unsafe`, carry zero brand strings (`monoxus`/`radix`/`bits-ui`/`vaul`/`base-ui`/`blitz`), add per-primitive features (`drawer`, `resizable`, `carousel`, `message-scroller`, `questionnaire`) wired into `Cargo.toml` bundles + `full` + `scripts/verify.sh` isolation loop, and ship comprehensive white-box unit tests:

1. **`ui_sdk::drawer`** (feature `drawer = ["foundation", "foundation-overlay"]`):
   - `types.rs`: `DrawerDirection` (`Bottom`/`Top`/`Left`/`Right`, `is_vertical`, `is_horizontal`, `dismiss_sign`), `DrawerMode` (`Modal`/`NonModal`), `DrawerSnapPoint` (`Fraction`/`Pixels`/`Percent`/`Rem`/`Content`), `ResolvedSnapPoint`, `DrawerHandleAction`, `DrawerReleaseDecision` (`Dismiss`/`SnapTo`/`SpringBack`), `DrawerOpenChangeReason`, `DrawerSnapPointChangeReason`, `DrawerPart`.
   - `relationships.rs`: `DrawerRelationships` (deterministic IDs: `root_id`, `trigger_id`, `overlay_id`, `content_id`, `title_id`, `description_id`, `close_id`, `handle_id`, `focus_guard_before_id`, `focus_guard_after_id`).
   - `state.rs`: `resolve_snap_points`, `step_snap_index`, `evaluate_drag_release` (velocity + close threshold + nearest snap + rubber-band dampening), `DrawerDef` / `DrawerState` (open, direction, modal/interactive via `modal_above`, dismissible, nested/nested_open_count, should_scale_background, dragging, drag_offset_px, snap_points, active_snap_point).
   - `attrs.rs`: `DrawerContentAttributes` (`role="dialog"`, `aria-modal`, `aria-labelledby`, `aria-describedby`, `data-state`, `data-drawer-direction`, `data-side`, `data-dragging`, `data-snap-point`, `data-expanded`, `data-nested`, `data-nested-open`), `DrawerOverlayAttributes`, `DrawerHandleAttributes`.
2. **`ui_sdk::resizable`** (feature `resizable = ["foundation"]`):
   - `types.rs`: `ResizableOrientation` (`Horizontal`/`Vertical`, perpendicular separator orientation), `ResizableDirection` (`Ltr`/`Rtl`), `ResizableSize`, `PanelConstraints`, `ResizableLayoutChangeReason`, `ResizableHandleInteractionState`, `ResizableKeyIntent`, `ResizablePart`.
   - `relationships.rs`: `ResizableRelationships` (`group_id`, `panel_id`, `handle_id`).
   - `layout.rs`: `initial_layout`, `fit_layout`, `carry_layout`, `settle`, `resize_at`, `resize_panel`, `handle_bounds`, `all_handle_bounds`, `toggle_target`, keyboard delta helpers (`Arrow`, `Shift+Arrow`, `Home`, `End`, `Enter` collapse/expand, `Escape` drag cancel).
   - `state.rs`: `ResizableState` (panels, layout, expanded_sizes, active drag snapshot with `base` layout for Escape cancel, hover/drag handle state, locked/disabled handles).
   - `attrs.rs`: `ResizableGroupAttributes` (`aria-orientation`, `data-orientation`, `data-panel-group-direction`, `data-disabled`, `data-dragging`), `ResizablePanelAttributes` (`id`, `data-orientation`, `data-panel-size`, `data-collapsed`, `inert`), `ResizableHandleAttributes` (`role="separator"`, `tabindex`, perpendicular `aria-orientation`, `aria-valuenow`/`min`/`max`, `aria-controls`, `aria-disabled`, `data-resize-handle-state`, `data-dragging`, `data-hovering`).
3. **`ui_sdk::carousel`** (feature `carousel = ["foundation"]`):
   - `types.rs`: `CarouselOrientation`, `CarouselAlign`, `CarouselOptions`, `CarouselKeyIntent`, `CarouselChangeReason`, `CarouselPart`, `CarouselSlideBox`, `CarouselPage`.
   - `relationships.rs`: `CarouselRelationships` (`root_id`, `content_id`, `slide_id(i)`, `indicator_id(i)`).
   - `state.rs`: `CarouselState` (`active_index`, `slide_count`, `options`, `playing`, `paused`, `dragging`), `selected_scroll_snap`, `snap_count`, `scroll_snap_list`, `can_scroll_prev`, `can_scroll_next`, `progress`, pure `track_translate_percent` (`translate3d` math for horizontal LTR/RTL & vertical), pure layout grouping helpers, `CarouselAction` reducer.
   - `attrs.rs`: `CarouselRootAttrs` (`role="region"`, `aria-roledescription="carousel"`), `CarouselViewportAttrs`, `CarouselContentAttrs`, `CarouselItemAttrs` (`role="group"`, `aria-roledescription="slide"`, `aria-label="N of M"`, `data-active`), `CarouselStepAttrs`, `CarouselIndicatorGroupAttrs`, `CarouselIndicatorAttrs`.
4. **`ui_sdk::message_scroller`** (feature `message-scroller = ["foundation"]`):
   - `types.rs`: `MessageScrollerMode` (`FollowingBottom`/`FreeScrolling`/`AnchoredToMessage`/`SettlingJump`), `DefaultScrollPosition` (`Start`/`End`/`LastAnchor`), `ButtonDirection` (`Start`/`End`), `ScrollAlign`, `ScrollBehavior`, `ScrollOptions`, `MessageScrollerScrollable`, `MessageScrollerVisibilityState`, `UserScrollKey`, `ViewportMetrics`, `BlockPadding`, `ItemGeometry`.
   - `geometry.rs`: `content_bottom`, `compute_scrollable`, `compute_visibility_state`, `element_scroll_top`, `tail_spacer_height`, `max_scroll_top`, `prepend_restore_delta`, anchor selectors.
   - `state.rs`: `MessageScrollerState` (`reconcile_follow_mode`, `published_scrollable`, `user_scroll_intent`, `handle_content_change`, `handle_resize`, `scroll_to_start`, `scroll_to_end`, `scroll_to_message`).
   - `attrs.rs`: `MessageScrollerRootAttrs` (`data-scrollable`, `data-autoscrolling`, `data-pending-scroll`), `MessageScrollerViewportAttrs` (`role="region"`, `aria-label="Messages"`, `tabindex="0"`), `MessageScrollerContentAttrs` (`role="log"`, `aria-relevant="additions"`), `MessageScrollerItemAttrs` (`data-message-id`, `data-scroll-anchor`), `MessageScrollerButtonAttrs` (`type="button"`, `inert`, `tabindex`, `data-active`, `data-direction`).
5. **`ui_sdk::questionnaire`** (feature `questionnaire = ["foundation"]`):
   - `types.rs`: `QuestionnaireItemStatus` (`Unanswered`/`Answered`/`Skipped`), `QuestionnaireShortcutMode` (`Letters`/`Numbers`), `QuestionnaireChoiceDefinition`, `QuestionnaireItemDefinition`, `QuestionnaireInputType`, `ChoiceControlType`, `QuestionnaireRootState`, `QuestionnaireItemState`, `QuestionnaireChoiceState`, `QuestionnaireInputState`, `QuestionnaireNavigationState`, `QuestionnaireKeyIntent`.
   - `collection.rs`: `QuestionnaireCollection`, `initial_item_name`, `shortcut_by_choice_value`.
   - `relationships.rs`: `QuestionnaireRelationships` (`item_id`, `title_id`, `description_id`, `error_id`, `choice_input_id`, `text_input_id`).
   - `state.rs`: `QuestionnaireState` (controlled/uncontrolled active step, single/multi selection, free-text input answer, `skip_current`, `go_previous`, `go_next`, `confirm_current`, `validate_all_and_submit`, `reset`, keyboard shortcut & arrow resolution).
   - `attrs.rs`: Complete ARIA + `data-*` attribute structs for all 16 parts (`Root`, `Progress`, `Item`, `Title`, `Description`, `Choices`, `Choice`, `ChoiceInput`, `ChoiceLabel`, `ChoiceShortcut`, `Input`, `Error`, `Previous`, `Skip`, `Next`, `Submit`).

### Stage 2: Dioxus Headless Runtimes & Components in `ui/monoxus`
- Wire local `ui-sdk = { path = "../ui-sdk" }` in `monoxus/Cargo.toml` `[patch.crates-io]`.
- Author `src/drawer/` + `src/compat/drawer.rs` (`data-vaul-drawer-direction`, `DEC-B5-02`), `src/resizable/`, `src/carousel/`, `src/message_scroller/`, `src/questionnaire/`.
- Register public modules in `src/lib.rs` and namespace structs in `src/namespaces.rs`.
- Add black-box integration tests (`drawer_test.rs`, `resizable_test.rs`, `carousel_test.rs`, `message_scroller_test.rs`, `questionnaire_test.rs`) wired into `tests/all.rs`.
- Verify independently with `ui/ui-sdk/scripts/verify.sh` and `ui/monoxus/scripts/verify.sh`.

### Stage 3: Styled Wrappers, 74x8 Registry, Site Demos/Docs & Live Proofs in `ui/shadcn-dioxus`
- Wire local `ui-sdk` and `monoxus` in `shadcn-dioxus/Cargo.toml` and `shadcn-dioxus/site/Cargo.toml` `[patch.crates-io]`.
- Author 5 styled registry modules under `crates/registry/src/ui/`:
  1. `drawer.rs` (`Drawer`, `DrawerNestedRoot`, `DrawerTrigger`, `DrawerPortal`, `DrawerOverlay`, `DrawerContent`, `DrawerClose`, `DrawerHeader`, `DrawerFooter`, `DrawerTitle`, `DrawerDescription`; `.cn-drawer*` markers + Blitz direction context mitigation).
  2. `resizable.rs` (`ResizablePanelGroup`, `ResizablePanel`, `ResizableHandle` with `with_handle: bool`; `.cn-resizable*` markers + Blitz explicit flex/orientation mitigation).
  3. `carousel.rs` (`Carousel`, `CarouselContent`, `CarouselItem`, `CarouselPrevious`, `CarouselNext`, `CarouselApi`, `CarouselOptions`, `CarouselOrientation`, `use_carousel`; `.cn-carousel-previous`/`.cn-carousel-next` + `ChevronLeft`/`ChevronRight` + Blitz centering).
  4. `message_scroller.rs` (`MessageScrollerProvider`, `MessageScroller`, `MessageScrollerViewport`, `MessageScrollerContent`, `MessageScrollerItem`, `MessageScrollerButton` + 3 hooks; `.cn-message-scroller*` + `ArrowDown` + Blitz `left-1/2`).
  5. `questionnaire.rs` (15 exports matching all 17 `.cn-questionnaire*` style rules + `Check` icon + Blitz `min-h-4` / `translate-y-0.5` / `ml-auto` fallbacks).
- Wire into `crates/registry/src/ui/mod.rs` (70 UI modules) and `crates/registry/registry.json` (74 items).
- Author 5 interactive demos under `site/src/demos/` (71 total) and 5 component docs under `site/content/components/` (71 total, verified via `verify-markdown.sh`).
- **Live Interaction Proofs (`AC-2`)**:
  - Live Blitz Native integration proof (`tests/native_b5_test.rs` via `blitz-test-harness`) exercising all 5 components in real Blitz Stylo + Taffy + `DioxusDocument` (drawer open/direction/snap/drag-release, resizable keyboard+pointer splitter, carousel next/prev/transform, message-scroller stick-to-bottom/jump button, questionnaire keyboard shortcut + next/submit).
  - Live Web `ego-browser` proof on `examples/playground` exercising all 5 interactive flows in live Chromium DOM (`document.activeElement`, bounding rects, real keyboard/click/pointer transitions).
- Read-only Conformance Audit (`b5-auditor`, `gemini-4-neon-high`) across all 3 repos.

---

## 2. Empirical Verification Evidence
- `ui/ui-sdk` (commit `992295a`): `./scripts/verify.sh` exited 0 (brand-leak guard PASS, `#![no_std]`+`alloc` zero-features & `full,serde` PASS, `wasm32` PASS, 52 isolated feature checks PASS, 33/33 `no_std` + 471/471 all-features unit tests + 4/4 doc tests PASS).
- `ui/monoxus` (commit `91ecf05`): `./scripts/verify.sh` exited 0 (host + `wasm32` + `--features native` checks PASS, 846/846 `nextest` PASS including 50-primitive GUI manifest guard).
- `ui/shadcn-dioxus`:
  - `cargo test --workspace`: 173 passed, 0 failed (`12` CLI unit + `5` CLI E2E + `136` registry + `8` schema + `12` xtask).
  - `cargo run -p xtask -- build-registry --output site/public/r`: exit 0 (`8 styles, 74 items/style, 7 base colors, 24 themes`).
  - `cargo test -p shadcn-dioxus --features native --test native_b5_test -- --test-threads=1`: 5 passed, 0 failed in 0.78s (real Blitz Stylo + Taffy + `DioxusDocument`).
  - Live Web `ego-browser` Chromium proof on `examples/playground` (`target/dx/playground/debug/web/public`):
    - `Drawer`: `#b5-drawer-content` mounted with `data-state="open"`, `data-vaul-drawer-direction="bottom"`, `data-drawer-direction="bottom"`, `2560x142px`, closes cleanly (`drawerClosed: true`), restores focus to `#b5-drawer-trigger`.
    - `Resizable`: `#b5-resizable-handle` (`role="separator"`, `aria-orientation="vertical"`, `tabindex="0"`) `ArrowRight` + `Shift+ArrowRight` shifts `aria-valuenow` `40 -> 51` and live panel width `370px -> 471px`.
    - `Carousel`: `#b5-carousel-next` click advances `data-index` `0 -> 1` and updates live track transform to `translate3d(-100%, 0%, 0)`.
    - `MessageScroller`: `role="log"`, `#b5-scroller-append` increases items `3 -> 4`, `#b5-scroller-jump` mounted.
    - `Questionnaire`: keyboard shortcut `b` (Step 1 `leptos`) -> Next -> keyboard shortcut `a` (Step 2 `native`) -> Submit emits `data-submitted="true"`, `data-answer="framework=leptos, target=native"`.
  - `site/`: `cargo test --manifest-path site/Cargo.toml --features server` 6/6 passed; `cargo check --manifest-path site/Cargo.toml --features web --target wasm32-unknown-unknown` exit 0 (71 demos, 71 docs).
  - Read-only Conformance Audit (`b5-auditor`, `gemini-4-neon-high`, board `#162`): `PASS` (0 blocking defects).
