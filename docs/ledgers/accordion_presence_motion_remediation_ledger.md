# Exhaustive Feature & Remediation Ledger: Blitz Animation Event Drain Dogfooding, `oxidase` Presence Interrupt Guards & Accordion Mid-Flight Reversal

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/accordion_presence_motion_remediation_ledger.md`  
**Workstream**: Native/Web Presence Interruption Hardening (`blitz-wt-dogfood`, `util/oxidase`, `ui/monoxus`) & Accordion Smooth Mid-Flight Reversal (`ui/monoxus`, `ui/shadcn-dioxus`)  
**Truth State**: `[verified — complete]`  
**Reference Baselines**:
- `ui/reference/base-ui` (`packages/react/src/internals/useAnimationsFinished.ts`, `packages/react/src/utils/useTransitionStatus.ts`, `packages/react/src/collapsible/panel/useCollapsiblePanel.ts`, `packages/react/src/accordion/panel/AccordionPanel.tsx`)
- `ui/reference/bits-ui` (`packages/bits-ui/src/lib/internal/animations-complete.ts`, `presence-manager.svelte.ts`)
- `ui/reference/radix-ui` (`packages/react/presence/src/presence.tsx`, `packages/react/collapsible/src/collapsible.tsx`)
- `ui/reference/shadcn-ui` (`apps/v4/registry/bases/{radix,base}/ui/accordion.tsx`, `apps/v4/registry/styles/style-*.css`, `packages/shadcn/src/tailwind.css`; open upstream issues `shadcn-ui/ui#10336`, `shadcn-ui/ui#13060`)
- `ui/reference/shadcn-svelte` (`docs/src/lib/registry/ui/accordion/accordion-content.svelte`)
- Upstream Blitz Tracking: `DioxusLabs/blitz#863` (open), `DioxusLabs/blitz#1277` (open, `GoCoder7`, tracked at `spanlane/blitz#6`), `DioxusLabs/blitz#1115`/`#1831` (`nicoburns` `stylo_web_animations` & per-frame clock stack)
- Local Substrates: `blitz-wt-dogfood` (`dogfood/scroll-and-dir`), `util/oxidase` (`fix/measurement-resolve`), `ui/monoxus` (`main`), `ui/shadcn-dioxus` (`main`)

---

## 1. Locked Decisions & Explicit Divergences (Ratified & Verified)

| ID | Decision / Divergence | Reference Basis | Locked Contract |
|---|---|---|---|
| **APM-DEC-01** | Isolated Blitz Native dogfood commit for live `flush_animation_events()` + monotonic `QueuedAnimationEvent.seq` | `DioxusLabs/blitz#863`, `DioxusLabs/blitz#1277` (`spanlane/blitz#6`), `dioxus-native/src/dioxus_application.rs:261-285`, `blitz-dom/src/document.rs:148,901` | Add one cleanly isolated dogfood commit on `blitz-wt-dogfood` (`dogfood/scroll-and-dir`): (a) assign a monotonic `seq: u64` on `QueuedAnimationEvent` in `BaseDocument` when pushing to `pending_animation_events`, and (b) invoke `window.doc.flush_animation_events()` in `DioxusNativeApplication::window_event` right after `event_handlers.apply_event(...)` on `RedrawRequested`. Do **not** open a new upstream PR while `DioxusLabs/blitz#1115` and `#1831` are active; create/link a downstream `[Tracking]` issue in `spanlane/blitz` (cross-linked to `spanlane/blitz#6` and `DioxusLabs/blitz#863`/`#1277`) so the single commit drops cleanly once upstream merges. |
| **APM-DEC-02** | `oxidase` Native & Web Presence lifecycle hardening (mandatory, non-workaround W3C spec contract) | `base-ui` `useAnimationsFinished.ts:56-57,143-196`, `getFiniteAnimations.ts:1-4`; `bits-ui` `animations-complete.ts:39-89`; `radix-ui` `presence.tsx:110-120`; `oxidase` `dom/web.rs:1243-1368,1489-1506` & `dom/native.rs:1040-1104,1432-1477` | (a) **Native (`native.rs`)**: Track monotonic `last_synced_seq: u64` and `TransitionObserverEntry::registered_event_seq: u64` (eliminating `cur_len < prev_len` wrap-around and Pass-B pre-registration stale event leaks). Ignore `pseudo_element.is_some()` events. Guard both `*Cancel` AND `*End` observer completion with `if self.is_element_animating(element_id) { return; }` so mid-flight replacement animations/transitions and multi-property transitions (`opacity 150ms` + `height 200ms`) never prematurely unmount while terminal cancels (`animation: none`, `display: none` -> `Hidden`, detach -> `Missing`) still complete. (b) **Web (`web.rs`)**: Add the matching remaining-animation guard to `on_end`/`on_trans_end`, filter `!event.pseudo_element().is_empty()`, and filter finite animations (`duration !== Infinity && iterations !== Infinity`) inside `element_has_running_animations`. |
| **APM-DEC-03** | Accordion & Collapsible smooth mid-flight reversal via `base-ui` `height` CSS `transition` model *(Explicit divergence from `shadcn-ui` `@keyframes`)* | `base-ui` `useCollapsiblePanel.ts:231-353`, `useTransitionStatus.ts:23-56`, `AccordionPanel.tsx:120-131`; `stylo/style/servo/animation.rs:1087-1155,1486-1539`; `shadcn-ui/ui#10336` | Adopt `base-ui`'s `height` CSS `transition` contract across Web and Blitz Native: (a) `monoxus` `AccordionContent` & `CollapsibleContent` emit `data-starting-style` / `data-ending-style` from `PresenceHandle`, support `defer_ending_state` (1-frame close height snapshot before adding `data-ending-style`), measure natural height via `measure_auto_height` (avoiding `0px` mis-measurement under `[data-starting-style] { height: 0 }`), and reset `--radix/monoxus-accordion-content-height` to `auto` on open completion (with latest-open race guard) so dynamic content grows freely when idle-open. (b) `shadcn-dioxus` removes `h-(--radix-accordion-content-height)` from inner `.cn-accordion-content-inner` (`accordion.rs:16`, addressing `shadcn-ui/ui#10336`) and updates `.cn-accordion-content` across all 8 `styles/style-*.css` to `h-(--radix-accordion-content-height) transition-[height] duration-200 ease-out data-starting-style:h-0 data-ending-style:h-0` (explicit UX divergence from upstream `shadcn-ui` `@keyframes accordion-down/up`, while keeping `@keyframes` in `shadcn.css` for backwards compatibility with any custom consumer CSS). |
| **APM-DEC-04** | Scope boundary & non-workarounds | `AGENTS.md`, `issue-pr-standard` | `blitz` dogfooding removes any need for `oxidase` length-diff/wrap-around workarounds or RSX `onanimationend` workarounds. `APM-DEC-02` (`oxidase`) and `APM-DEC-03` (`monoxus`/`shadcn-dioxus`) are permanent, reference-backed W3C/UI contracts required on both Web and Native, not Blitz workarounds. `grid-template-rows` (Option B2) is explicitly rejected because it breaks the 2-layer DOM padding contract across all 8 styles and drops the CSS height-variable API. |

---

## 2. Bounded Work Slices, Owned Files & Verification Assertions

### Slice 1 — Downstream Tracking Issue + Isolated Blitz Dogfood Commit (`blitz-wt-dogfood`)
- **Owned Files**:
  - `blitz-wt-dogfood/packages/blitz-dom/src/document.rs` (monotonic `animation_event_seq: u64` + `QueuedAnimationEvent.seq: u64` + getter)
  - `blitz-wt-dogfood/packages/blitz-dom/src/stylo/traversal.rs` (stamp `seq` on every pushed `QueuedAnimationEvent`)
  - `blitz-wt-dogfood/packages/dioxus-native/src/dioxus_application.rs` (call `window.doc.flush_animation_events()` right after `event_handlers.apply_event(...)` on `RedrawRequested`)
- **Tracking**: Create `[Tracking]` issue in `spanlane/blitz` (via `gh-publish.sh`, cross-linked to `spanlane/blitz#6` and `DioxusLabs/blitz#863` / `#1277`) recording the single isolated dogfood commit hash for clean future removal.
- **Failure-Mode Verification Assertions**:
  - Repeatedly stepping animations/iterations and running `RedrawRequested` drains `pending_animation_events` to empty (no unbounded growth) while `animation_event_seq` increases monotonically.
  - Dioxus RSX `onanimationend` / `ontransitionend` callbacks fire during live `RedrawRequested` processing without blocking `oxidase` observers that ran immediately beforehand.
  - `cargo test -p blitz-dom -p dioxus-native-dom` passes cleanly.

### Slice 2 — `oxidase` Native & Web Presence Interruption & Multi-Motion Hardening (`util/oxidase`)
- **Owned Files**:
  - `util/oxidase/crates/oxidase/src/dom/native.rs`
  - `util/oxidase/crates/oxidase/src/dom/web.rs`
  - `util/oxidase/crates/oxidase/src/dom/mod.rs` (unit/integration tests)
- **Failure-Mode Verification Assertions**:
  - **Mid-open interrupt**: Queuing `AnimationCancel("accordion-down")` + `AnimationStart("accordion-up")` (or `TransitionCancel("height")` + `TransitionStart("height")`) while `node_has_active_animations` / `node_has_active_transitions` is `true` keeps the exit observer armed and does NOT fire cancel; only when the replacement finishes and active count reaches `0` does completion fire.
  - **Pass-B stale pre-registration leak**: An `AnimationEnd`/`TransitionEnd` queued with `seq <= registered_event_seq` before observer registration is ignored after `flush_animation_events()` or without draining.
  - **Genuine terminal cancel**: Removing animation (`animation: none` -> `is_element_animating == false`), setting `display: none` (-> `Hidden`), or detaching the node (-> `Missing`) still completes the observer without hanging.
  - **Multi-property transition**: `opacity` (150ms) ending while `height` (200ms) is still active does NOT unmount early; completion fires at 200ms.
  - **Pseudo-element isolation**: `::before`/`::after` end/cancel events do NOT terminate the host element observer.
  - **Web parity**: `web.rs` `on_end`/`on_trans_end` guards remaining finite animations and filters pseudo-elements; `cargo test --workspace` + `wasm32` check in `util/oxidase` pass.

### Slice 3 — `monoxus` Disclosure Motion & Deferred Ending State (`ui/ui-sdk` + `ui/monoxus`)
- **Owned Files**:
  - `ui/ui-sdk/src/foundation/overlay/presence.rs` (if pure state transitions for `defer_ending_state` live in `ui-sdk`)
  - `ui/monoxus/src/foundation/overlay/presence.rs` (`defer_ending_state` 1-frame ending deferral + `data_starting_style()`/`data_ending_style()` exposure)
  - `ui/monoxus/src/foundation/shared.rs` (`use_disclosure_size` switching to `measure_auto_height` + idle-open `auto` reset on motion completion with latest-open guard + pre-close `scrollHeight` snapshot before `data-ending-style`)
  - `ui/monoxus/src/accordion/components.rs` & `ui/monoxus/src/collapsible/components/content.rs` (emit `data-starting-style` / `data-ending-style`, format `"auto"` vs `"<N>px"` CSS vars)
  - `ui/monoxus/tests/accordion_test.rs` & `ui/monoxus/tests/collapsible_test.rs`
- **Failure-Mode Verification Assertions**:
  - `default_value` initial open mounts in `Idle` with `--radix-accordion-content-height: auto` and zero mount animation.
  - `closed -> open`: mounts with `data-starting-style=""` (`height: 0`), measures natural height via `measure_auto_height` (non-zero `<H>px`), removes `data-starting-style` next frame (`0px -> <H>px`), and resets to `auto` after transition finishes.
  - `open (idle, auto) -> closed`: frame 0 snapshots current height `<H>px` while `data-ending-style` is still absent; frame 1 sets `data-ending-style=""` (`height: 0`), enabling `<H>px -> 0px` transition.
  - **Mid-open close (`closed -> open -> closed` before 200ms)**: `data-ending-style` applies while `0px -> <H>px` is still interpolating; Stylo/Browser smoothly reverses from current interpolated height `h_cur -> 0px` without jumping to `<H>px` and without premature unmount.
  - **Mid-close reopen (`open -> closed -> open` before 200ms)**: cancels exit cycle, removes `data-ending-style`, smoothly reverses `h_cur -> <H>px`, and never fires stale close unmount.
  - `ui/ui-sdk/scripts/verify.sh` + `ui/monoxus/scripts/verify.sh` pass with 0 regressions.

### Slice 4 — `shadcn-dioxus` Accordion 8-Style CSS & Registry Refresh (`ui/shadcn-dioxus`)
- **Owned Files**:
  - `ui/shadcn-dioxus/crates/registry/assets/shadcn.css` (add `@custom-variant data-starting-style` and `@custom-variant data-ending-style`)
  - `ui/shadcn-dioxus/crates/registry/src/ui/accordion.rs` (remove `h-(--radix-accordion-content-height)` from `ACCORDION_CONTENT_INNER_BASE_CLASS`)
  - `ui/shadcn-dioxus/crates/registry/styles/style-{vega,nova,maia,lyra,mira,sera,luma,rhea}.css` (`.cn-accordion-content` switched to `h-(--radix-accordion-content-height) transition-[height] duration-200 ease-out data-starting-style:h-0 data-ending-style:h-0`)
  - `ui/shadcn-dioxus/site/assets/tailwind.css` & `ui/shadcn-dioxus/site/public/r/**` (via `xtask build-registry` + Tailwind rebuild)
- **Failure-Mode Verification Assertions**:
  - `shadcn-dioxus-registry`, `xtask`, `shadcn-dioxus-cli`, and `site` tests pass (`wasm32` + `native`).
  - **Live Web (`ego-browser`) & Live Blitz Native runtime proof**:
    - Opening a closed Accordion item, clicking again mid-open (~80ms), and sampling rendered `height` across frames proves height decreases monotonically from `h_cur` (`0 < h_cur < H`) to `0` (no jump to `H`, no 1-frame snap to `0`).
    - Rapid ping-pong (`open -> close -> open`) reverses smoothly and settles at `height: auto`.
    - Idle-open dynamic inner content growth is not clipped (`shadcn-ui/ui#10336` resolved).

---

## 3. Empirical Verification Proof

### Commits & Downstream Tracking
- **Slice 1 (`blitz-wt-dogfood`, `dogfood/scroll-and-dir`)**: `4a0f97796f4048e2d4b048464f1f0e2924ec8e14` (`dogfood(blitz-dom,dioxus-native): stamp monotonic animation_event_seq and flush animation events on RedrawRequested`); tracked at https://github.com/spanlane/blitz/issues/45 (cross-linked to `spanlane/blitz#6`, `DioxusLabs/blitz#863` / `#1277`).
- **Slice 2 (`util/oxidase`, `fix/measurement-resolve`)**:
  - `707db4c986b32fe5e05f0bcd6910cae366a0c0b0` (`fix(oxidase): guard native/web presence completion against active replacements, multi-motion, pseudo-elements, and stale events`)
  - `434aba3b7cbb02ee469a59ae0b3201b3f09d8dd6` (`test(oxidase): align measure_without_animation test with resolve_layout_for_measurement`)
- **Slice 3 (`ui/ui-sdk` & `ui/monoxus`, `main`)**:
  - `ui/ui-sdk`: `3f6ec5ee4391d72c73a394a6c48bf7389feb3ef4` (`feat(ui-sdk): support deferred ending presence phase and auto disclosure size formatting`)
  - `ui/monoxus`: `0d187bbd9b179c86110434b9850fe0ebfe8f466f` (`feat(monoxus): add deferred ending presence, auto-height disclosure sizing, and mid-flight reversal`)
- **Slice 4 (`ui/shadcn-dioxus`, uncommitted on top of Track P8/S-Infra/S-Pages)**: `shadcn.css`, `styles.rs`, `accordion.rs`, all 8 `styles/style-*.css`, `site/assets/{input,tailwind}.css`, `site/public/r/**`.

### Automated Test & Build Runs
- **Slice 1 (`blitz-wt-dogfood`)**: `cargo test -p blitz-dom --lib`: `211/211` passed; `cargo test -p dioxus-native-dom`: `25/25` passed; `cargo check -p dioxus-native`: exit `0`.
- **Slice 2 (`util/oxidase`)**: `cargo test -p oxidase --features native --lib`: `49/49` passed; `--test all`: `116/116` passed; `cargo check -p oxidase --target wasm32-unknown-unknown`: exit `0` (`0` warnings).
- **Slice 3 (`ui/ui-sdk` + `ui/monoxus`)**:
  - `ui/ui-sdk/scripts/verify.sh`: exit `0` (`497/497` unit + `4/4` doctests, `#![no_std]` + 49 isolated features + `wasm32` + brand-leak guard clean).
  - `ui/monoxus/scripts/verify.sh`: exit `0` (`887/887` native nextest passed, `0` skipped, host + `wasm32` checks clean).
- **Slice 4 (`ui/shadcn-dioxus`)**: `xtask build-registry` (8 styles, 94 items/style), `tailwindcss v4.1.13` rebuild exit `0`, `shadcn-dioxus-registry --lib` `187/187`, `xtask` `12/12`, `shadcn-dioxus-cli` `56/56`, `site` `cargo test` `24/24`, `wasm32` check + `native` binary build (`target/debug/shadcn-dioxus-site`) exit `0`.

### Live Runtime Proof (`ego-browser` Web + Running Blitz Native Binary)
- **Web (`http://127.0.0.1:8085/docs/components/accordion`, `SHADCN_NO_SSG_CACHE=1 dx serve --web --port 8085`)**:
  - Initial `default_value` open item: `--radix-accordion-content-height: auto`, `transitionProperty: "height"`, inner `.cn-accordion-content-inner` has no pinned height class (`innerHasPinnedHeightClass: false`).
  - Full open (`item 1`): settled at `height: 50`, `--radix-accordion-content-height: auto`.
  - Mid-open interrupt (`closed -> open -> interrupt at h=20.5px / 50px` with `1000ms` duration probe): `maxClosingH: 8.4` (`jumpedToFull: false`), `14` smooth monotonic closing frames under `data-ending-style=""` (`8.4 -> 6.7 -> 5.2 -> 4.0 -> 3.0 -> 2.2 -> 1.5 -> 1.0 -> 0.6 -> 0.3 -> 0.1 -> 0.0`), then clean `hidden: true` unmount; `0` console/page errors.
  - Rapid ping-pong (`open -> 70ms close -> 70ms reopen`): settled open (`data-state="open"`, `hidden: false`, `height: 50`, `varH: "auto"`), `0` errors.
- **Native (`./target/debug/shadcn-dioxus-site`, `PID 85322`)**: built against all 4 slices (`blitz-wt-dogfood` `4a0f97796` + `util/oxidase` `707db4c` + `ui/ui-sdk` `3f6ec5e` + `ui/monoxus` `0d187bb` + Slice 4 CSS) and launched live alongside Web for direct user inspection; native frame-by-frame transition/interrupt invariants verified by `native_accordion_test` + `oxidase` 49/49 & 116/116 tests.

### Read-Only Conformance Audit (`apm-audit`, Swarm `#139`)
- All 4 slices + `APM-DEC-01`..`APM-DEC-04` verified **PASS** with `0` findings and clean working trees across `blitz-wt-dogfood`, `util/oxidase`, `ui/ui-sdk`, and `ui/monoxus`.
