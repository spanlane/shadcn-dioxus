# Wave B3 Exhaustive Feature Ledger: Overlays, Menus & Notifications (14 Components incl. Sonner `01M7BTR87`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/wave_b3_feature_ledger.md`  
**Parent Spec**: `ah:01M8S8H4NSJ7XQ0WZ87HYTVGSY` (`Wave B3`) under Master Anchor `01M83Z4FZSDZH7VPFG4NAQS3TP`; cross-references preserved Sonner spec `ah:01M7BTR87GMCWVGDH8YQZB1FY3` / task `ah:01M7BTR8FNX62N461B3Q6837YJ` and `docs/shadcn_toast_styling_capability_ledger.md`  
**Truth State**: `[contract-implemented]` (catalog-wide; `[runtime-proven]` for `sonner` + `navigation-menu` dual-host `AC-4` transitions via live Web `ego-browser` and Blitz Native `tests/native_ac4_test.rs`; verified via 126 workspace tests, dual-target `wasm32`/`native`, 55x8 `xtask build-registry`, `site/` 6/6 + `wasm32`, and read-only Conformance Audit PASS with 0 blocking defects; decisions recorded in `docs/DECISION_LOG.md` `DEC-B3-01..06`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui/apps/v4/registry/bases/radix/ui/{popover,tooltip,hover-card,dialog,alert-dialog,sheet,select,dropdown-menu,context-menu,menubar,navigation-menu,scroll-area,sonner}.tsx`
- `ui/reference/shadcn-ui/apps/v4/registry/bases/base/ui/toast.tsx`
- `ui/monoxus/src/{popover,tooltip,hover_card,dialog,alert_dialog.rs,select,dropdown_menu,context_menu,menubar,navigation_menu,scroll_area,toast}`
- `ui/shadcn-dioxus/docs/shadcn_toast_styling_capability_ledger.md`
- `ui/shadcn-dioxus/crates/registry/styles/style-{vega,nova,maia,lyra,mira,luma,sera,rhea}.css`
- Local substrate: `monoxus v0.2.3`, `dioxus 0.8.0-alpha.4`, `oxidase 0.4.11`, `blitz techton-main-v0.3.13`

---

## 1. Exhaustive Feature Surface & Implementation Plan

### 1.1 Overlays & Modal Dialogs (6 Components, Task B3.1)
All floating `*Content` wrappers preserve `monoxus::foundation::compose::FloatingContentChildProps` (`DEC-B3-01`) and use component-prefixed placement aliases (`DEC-B3-05`).
1. **`ui/popover.rs`**: `Popover` (`monoxus::popover::PopoverRoot`), `PopoverTrigger`, `PopoverContent` (wraps `PopoverPortal`, default `align = Center`, `side_offset = 4.0`, `.cn-popover-content`), `PopoverAnchor`, `PopoverHeader` (`<div>`), `PopoverTitle` (`<div data-slot="popover-title">`), `PopoverDescription` (`<p data-slot="popover-description">`), `PopoverSide`/`PopoverAlign` type aliases.
2. **`ui/tooltip.rs`**: `TooltipProvider` (default `delay_duration = 0` per `DEC-B3-01`), `Tooltip` (`TooltipRoot`), `TooltipTrigger`, `TooltipContent` (wraps `TooltipPortal`, default `side_offset = 0.0`, renders `TooltipArrow` with `.cn-tooltip-arrow`, `.cn-tooltip-content`), `TooltipSide`/`TooltipAlign`.
3. **`ui/hover_card.rs`**: `HoverCard` (`HoverCardRoot`), `HoverCardTrigger`, `HoverCardContent` (wraps `HoverCardPortal`, default `align = Center`, `side_offset = 4.0`, `.cn-hover-card-content`), `HoverCardSide`/`HoverCardAlign`.
4. **`ui/dialog.rs`**: `Dialog` (`DialogRoot`), `DialogTrigger`, `DialogPortal`, `DialogClose`, `DialogOverlay` (`.cn-dialog-overlay`), `DialogContent` (`show_close_button: bool = true`, wraps `DialogPortal` + `DialogOverlay` + `monoxus::dialog::DialogContent` + optional `DialogClose` with `Button(Ghost, IconSm, class="cn-dialog-close")` + `icons::X` + `sr-only`), `DialogHeader`, `DialogFooter` (`show_close_button: bool = false`), `DialogTitle` (`.cn-dialog-title cn-font-heading`), `DialogDescription`, re-export `DialogMode`.
5. **`ui/alert_dialog.rs`**: `AlertDialog` (`monoxus::alert_dialog::Root`), `AlertDialogTrigger`, `AlertDialogPortal`, `AlertDialogOverlay` (`.cn-alert-dialog-overlay`), `AlertDialogContent` (`AlertDialogSize::{Default, Sm}` -> `data-size`, wraps `Portal` + `Overlay` + `Content`), `AlertDialogHeader`, `AlertDialogFooter`, `AlertDialogMedia`, `AlertDialogTitle` (`.cn-alert-dialog-title cn-font-heading`), `AlertDialogDescription`, `AlertDialogAction` (wraps `monoxus::alert_dialog::Action` + `ButtonVariant`/`ButtonSize` styling), `AlertDialogCancel` (wraps `monoxus::alert_dialog::Cancel` + default `ButtonVariant::Outline`).
6. **`ui/sheet.rs`**: Composes atop `monoxus::dialog::*`: `Sheet`, `SheetTrigger`, `SheetClose`, `SheetPortal`, `SheetOverlay` (`.cn-sheet-overlay`), `SheetContent` (`SheetSide::{Top, Right [default], Bottom, Left}`, `show_close_button: bool = true`, emits `data-side={side.as_str()}`, `.cn-sheet-content` + slide animations + optional `DialogClose` with `Button(Ghost, IconSm, class="cn-sheet-close")` + `icons::X`), `SheetHeader`, `SheetFooter`, `SheetTitle` (`.cn-sheet-title cn-font-heading`), `SheetDescription`.

### 1.2 Menus, Select & ScrollArea (6 Components, Task B3.2)
All 3 menu families + `SelectContent` preserve allowlisted CLI markers (`cn-menu-target`, `cn-menu-translucent`, `cn-rtl-flip`) and omit `data-inset` when `inset == false` (`DEC-B3-02`).
7. **`ui/select.rs`**: `Select` (`SelectRoot`), `SelectGroup`, `SelectValue` (uses `data-placeholder:` custom variant, never raw `data-[placeholder]:`), `SelectTrigger` (`SelectTriggerSize::{Default, Sm}`, internal `SelectIcon` > `icons::ChevronDown`), `SelectContent` (`SelectPosition::{ItemAligned, Popper}`, `align = Center`, `side_offset = 4.0`, wraps `SelectPortal` + `SelectScrollUpButton` + `SelectViewport` + `SelectScrollDownButton`, `cn-menu-target cn-menu-translucent`), `SelectLabel`, `SelectItem` (adds `data-highlighted:bg-accent data-highlighted:text-accent-foreground` per `DEC-B3-02`, internal `SelectItemIndicator` > `icons::Check` + `SelectItemText`), `SelectSeparator`, `SelectScrollUpButton` (`icons::ChevronUp`), `SelectScrollDownButton` (`icons::ChevronDown`). Prefixed aliases `SelectSide`/`SelectAlign`/`SelectMode`.
8. **`ui/dropdown_menu.rs`**: All 15 parts (`DropdownMenu`, `DropdownMenuPortal`, `DropdownMenuTrigger`, `DropdownMenuContent` [default `align = Start`, `side_offset = 4.0`, `cn-menu-target cn-menu-translucent`], `DropdownMenuGroup`, `DropdownMenuLabel` [`inset`], `DropdownMenuItem` [`inset`, `DropdownMenuItemVariant::{Default, Destructive}`], `DropdownMenuCheckboxItem` [`icons::Check`], `DropdownMenuRadioGroup`, `DropdownMenuRadioItem` [`icons::Check`], `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuSub`, `DropdownMenuSubTrigger` [`inset`, `icons::ChevronRight` + `cn-rtl-flip`], `DropdownMenuSubContent` [`cn-menu-target cn-menu-translucent`]).
9. **`ui/context_menu.rs`**: All 15 parts mirroring `dropdown_menu` atop `monoxus::context_menu::*` (`ContextMenu`, `ContextMenuTrigger`, `ContextMenuContent`, `ContextMenuItem` [`ContextMenuItemVariant`], `ContextMenuCheckboxItem`, `ContextMenuRadioItem`, `ContextMenuLabel`, `ContextMenuSeparator`, `ContextMenuShortcut`, `ContextMenuGroup`, `ContextMenuPortal`, `ContextMenuSub`, `ContextMenuSubContent`, `ContextMenuSubTrigger`, `ContextMenuRadioGroup`).
10. **`ui/menubar.rs`**: All 16 parts atop `monoxus::menubar::*` (`Menubar`, `MenubarMenu`, `MenubarGroup`, `MenubarPortal`, `MenubarRadioGroup`, `MenubarTrigger`, `MenubarContent` [default `align = Start`, `align_offset = -4.0`, `side_offset = 8.0`, `cn-menu-target cn-menu-translucent`], `MenubarItem` [`MenubarItemVariant`], `MenubarCheckboxItem`, `MenubarRadioItem`, `MenubarLabel`, `MenubarSeparator`, `MenubarShortcut`, `MenubarSub`, `MenubarSubTrigger`, `MenubarSubContent`).
11. **`ui/navigation_menu.rs`**: All 8 parts + `navigation_menu_trigger_style()` (`NavigationMenu` [`viewport: bool = true`, emits `data-viewport`, conditionally renders `NavigationMenuViewport`], `NavigationMenuList`, `NavigationMenuItem`, `NavigationMenuTrigger` [`icons::ChevronDown` `.cn-navigation-menu-trigger-icon`], `NavigationMenuContent`, `NavigationMenuViewport` [wrapped in `.cn-navigation-menu-viewport-wrapper`], `NavigationMenuLink` [explicit `data-active="true"` when `active` per `DEC-B3-02`], `NavigationMenuIndicator` [inner `.cn-navigation-menu-indicator-arrow`]).
12. **`ui/scroll_area.rs`**: `ScrollArea` (wraps `ScrollAreaRoot` > `ScrollAreaViewport` > `ScrollBar` > `ScrollAreaCorner`) and `ScrollBar` (wraps `ScrollAreaScrollbar` > `ScrollAreaThumb`, default `orientation = ScrollAreaOrientation::Vertical` per `DEC-B3-01`). Re-exports `ScrollAreaType`, `ScrollAreaOrientation`, `ScrollAreaDirection`.

### 1.3 Notifications (`sonner` + Base UI `toast`) & CSS Assets (2 Components + CSS + Wiring, Task B3.3)
13. **`crates/registry/assets/shadcn.css`** (`DEC-B3-03`): Append Sonner/toast CSS layer (preserving `styles.rs` Blitz guardrails — ZERO `@starting-style`, ZERO `:has()`):
    - `[data-sonner-toaster]` positioning, `--width`, `--gap`, `--normal-bg/text/border`, `--border-radius`, and `[data-sonner-toaster]:focus, [data-sonner-toaster]:focus-visible { outline: none; }` (`AC-4` / `01M7BTR8F`).
    - `[data-sonner-toast]` stack transforms (`--lift`, `--y`, positive `scale(var(--scale, 1))`, collapsed `--front-toast-height` clamp, expanded `::after` `calc(var(--gap, 14px) + 1px)` hover gap-bridge), entrance `[data-mounted="false" -> "true"]` CSS transition, non-swipe exit `[data-state="closed"][data-swipe-out="false"]` `200ms` transition, swipe exit `[data-swipe-out="true"][data-swipe-direction="..."]` `200ms ease-out forwards` `@keyframes swipe-out-{left,right,up,down}`.
    - `data-rich-colors="true"`, `data-invert="true"`, `data-sonner-theme="dark"|"light"`, `@media (max-width: 600px)`, and `[dir="rtl"]` rules.
14. **`ui/sonner.rs`** (`01M7BTR87` / `01M7BTR8F` / `DEC-B3-03`):
    - `SonnerTheme` (`Light`, `Dark`, `System` [default]), `SonnerIcons` (optional override slots defaulting to `icons::CircleCheck`, `icons::Info`, `icons::TriangleAlert`, `icons::OctagonX`, `icons::Loader2`), `Toaster` (`ToasterProps`: `theme`, `position`, `expand`, `visible_toasts`, `close_button`, `rich_colors`, `invert`, `duration`, `gap`, `offset`, `mobile_offset`, `dir`, `icons`, `class`, `toast_class`, `style`).
    - Renders `ToastProvider` > `ToastViewport` with custom `children` iterating `TOAST_STORE.read()`, computing `ToastStackLayout::compute(&heights, gap, expanded)`, rendering each `ToastRoot` with `.cn-toast`, `data-styled="true"`, `data-rich-colors`, `data-invert`, `data-sonner-theme`, computed stack vars/attrs, `[data-icon]` status icon, `[data-content]` (`ToastTitle` + `ToastDescription`), `ToastAction` / cancel button, optional `ToastClose` (`icons::X`), and `content_generation` height re-measurement hook for `toast::promise`.
    - Re-export `monoxus::toast::{toast, ToastActionData, ToastActionEvent, ToastConfig, ToastDirection, ToastId, ToastItem, ToastOffset, ToastOptions, ToastPhase, ToastPosition, ToastRuntime, ToastType, use_toast_runtime}`.
15. **`ui/toast.rs`** (Base UI `toast` surface, `DEC-B3-04`):
    - `ToastToaster` (Base UI pre-wired toaster, distinct from `sonner::Toaster`), `ToastProvider`, `ToastViewport`, `ToastPortal`, `Toast` (`.cn-toast`), `ToastContent`, `ToastTitle`, `ToastDescription`, `ToastAction` (uses `Button` `Outline`/`Sm`), `ToastClose` (uses `Button` `Ghost`/`IconSm` + `icons::X`), `ToastManager`, `create_toast_manager()`, `use_toast_manager()`.
16. **Catalog Wiring**: Update `crates/registry/src/ui/mod.rs` (51 UI modules total) and `crates/registry/registry.json` (55 items total: 3 core + 1 hook + 21 B1 + 16 B2 + 14 B3).

### 1.4 Site Demos & Docs (14 Components, Task B3.4)
- Author 14 interactive demos under `site/src/demos/` (`alert_dialog_demo.rs`, `context_menu_demo.rs`, `dialog_demo.rs`, `dropdown_menu_demo.rs`, `hover_card_demo.rs`, `menubar_demo.rs`, `navigation_menu_demo.rs`, `popover_demo.rs`, `scroll_area_demo.rs`, `select_demo.rs`, `sheet_demo.rs`, `sonner_demo.rs`, `toast_demo.rs`, `tooltip_demo.rs`) and register all 14 in `site/src/demos/mod.rs` (52 demos total).
- Author 14 markdown doc pages under `site/content/components/<slug>.md` (52 docs total, verified with `verify-markdown.sh`).

### 1.5 Verification, Live `sonner` + `navigation-menu` Proof & Conformance Audit (Task B3.5)
- Serialized `cargo test --workspace`, `wasm32-unknown-unknown`, `--features native --example playground`, `xtask build-registry --output site/public/r` (55 items x 8 styles), `site/` server tests + `wasm32` check.
- Read-only `b3-auditor` (`gemini-4-neon-high`) Conformance Audit against this ledger and `docs/shadcn_toast_styling_capability_ledger.md`.
- Live dual-host verification for `AC-4` (`sonner` + `navigation-menu` live Web check via `ego-browser` and Blitz Native check via `blitz-host` / `playground`, confirming `[data-mounted="true"]` transition without `@starting-style` and `outline: none` on 0px-height `<ol data-sonner-toaster>`).

---

## 2. Explicit Scope Boundaries (Approved Divergences / Deferred)
- **Zero `monoxus v0.2.3` fork**: All attribute alignments (`DEC-B3-02`) and custom `ToastViewport` child rendering (`DEC-B3-03`) live inside `shadcn-dioxus`.
- **Multi-toaster isolation (`createToastManager()`)**: Scoped multi-toaster registries remain tracked by `monoxus` `01M7RQMTA`; MVP `ToastManager` / `use_toast_manager()` wraps `monoxus::toast::TOAST_STORE`.
- **Full catalog Web <-> Blitz Native parity sweep**: Deferred to Wave E (`01M8S8HX9`); Wave B3 runs targeted live checks for `AC-4` (`sonner` + `navigation-menu`) and closes other B3 overlays/menus at `[contract-implemented]`.

---

## 3. Verification & Proof Matrix
| Gate | Command / Tool | Pass Criterion |
|---|---|---|
| Workspace tests | `cargo test --workspace` | All unit + CLI E2E tests pass, 0 warnings |
| Dual-target WASM & Native | `cargo check` (`wasm32-unknown-unknown` & `--features native --example playground`) | Exit 0, 0 warnings |
| 8-style registry build | `cargo run -p xtask -- build-registry --output site/public/r` | 8 styles x 55 items/style, 0 leaked `cn-*` tokens |
| Site server + WASM | `cargo test --manifest-path site/Cargo.toml --features server` + `wasm32` check | All tests pass, exit 0 |
| Live `AC-4` transition check | `ego-browser` (Web) + `blitz-host` (Blitz Native) on `sonner` + `navigation-menu` | Mounted transition without `@starting-style`, `outline: none` on `<ol>` |
| Conformance Audit | Read-only `b3-auditor` (`gemini-4-neon-high`) | PASS (0 blocking defects) |
