# Wave S0 Exhaustive Feature Ledger: Global Shell, CSS Tokens, Header/Footer & Shared Page Primitives (`ui/shadcn-dioxus/site/`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/site_wave_s0_shell_ledger.md`  
**Workstream**: `shadcn-dioxus/site` Layout Alignment to `ui.shadcn.com` (Wave S0 of S0–S4)  
**Truth State**: `[runtime-proven]` (Verified 2026-12-04: S0-A + Tracks P1–P3 + S0-B all verified — Worker 35/35, `site` host unit tests 13/13, `site` WASM check 0 errors/0 warnings, `dx build --web` client+server exit 0, `ego-browser` live proofs across `1280×800`, `1680×900`, `390×844` covering `MobileNav` true `Popover`, `CommandMenu` 413 items/34 groups/multi-query transitions/focus restore/Cmd+C guard/Style switch, `SiteHeader` symmetry & separator centering; read-only conformance audit `s0b-final-audit` PASS `0 Critical / 0 Major / 0 Minor`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui/apps/v4/` (`app/globals.css`, `app/layout.tsx`, `app/(app)/layout.tsx`, `components/site-header.tsx`, `components/main-nav.tsx`, `components/mobile-nav.tsx`, `components/command-menu.tsx`, `components/mode-switcher.tsx`, `components/github-link.tsx`, `components/site-footer.tsx`, `components/page-header.tsx`, `components/announcement.tsx`, `components/page-nav.tsx`, `lib/config.ts`, `hooks/use-meta-color.ts`, `hooks/use-layout.tsx`)
- `ui/reference/shadcn-svelte/docs/` (`src/app.css`, `src/app.html`, `src/routes/(app)/(layout)/+layout.svelte`, `src/lib/components/site-header.svelte`, `src/lib/components/main-nav.svelte`, `src/lib/components/mobile-nav.svelte`, `src/lib/components/layout-toggle.svelte`, `src/lib/components/site-footer.svelte`, `src/lib/components/page-header/*.svelte`, `src/lib/components/announcement.svelte`, `src/lib/components/page-nav.svelte`, `src/lib/navigation.ts`)
- Local Substrate: `ui/ui-sdk/src/foundation/overlay/floating.rs`, `ui/monoxus/src/dialog/components.rs`, `ui/monoxus/src/dialog/runtime.rs`, `ui/monoxus/src/foundation/compose.rs`, `ui/shadcn-dioxus/crates/registry/src/ui/{button,badge,separator}.rs`

---

## 1. Locked Decisions & Explicit Divergences

| ID | Decision / Divergence | Reference Basis | Locked Contract |
|---|---|---|---|
| **S0-DEC-01** | `MainNav` items & `/examples`·`/colors` reachability | `v4/lib/config.ts:11-44`, `svelte/src/lib/navigation.ts:325-347` | Logo-less desktop `MainNav` has 7 ghost `Button` links (`Home` `/`, `Docs` `/docs/installation`, `Components` `/docs/components`, `Blocks` `/blocks`, `Charts` `/charts/area`, `Typeset` `/typeset`, `Create` `/create`; local-absent `Directory` omitted). To avoid orphaning `/examples` and `/colors` before Wave S2, add a static `Pages` group (`Home`, `Blocks`, `Charts`, `Examples`, `Colors`, `Typeset`, `Create`) to `SearchDialog` (`CommandMenu`) and keep `Examples` + `Colors` in `MobileNav`. |
| **S0-DEC-02** | `MobileNav` overlay substrate (upgraded from S0-A Dialog workaround to true `Popover` via Track P1) | `v4/components/mobile-nav.tsx:77-187` (`Popover`), `svelte/components/mobile-nav.svelte:40-106` (`Popover` + `preventScroll`), Track P1 (`ui_sdk_monoxus_popover_command_remediation_ledger.md` Section 1) | After Track P1 fixes `compute_available_size` (`ui-sdk`), `Shift.cross_axis(false)` (`monoxus`), `Measuring` flash suppression, and non-modal independent `scroll_lock` on `Popover`, implement `MobileNav` directly with `monoxus::popover::{PopoverRoot, PopoverTrigger, PopoverPortal, PopoverContent}` (`side: PlacementSide::Bottom`, `align: PlacementAlign::Start`, `align_offset: Some(-24.0)` matching header `px-6`, `side_offset: Some(12.0)` matching `(56 - 32)/2` so panel starts flush at `--header-height`, `collision_padding: Some(0.0)`, `scroll_lock: Some(PopoverScrollLockPolicy::enabled())`, `class: "no-scrollbar h-(--monoxus-popover-content-available-height) w-(--monoxus-popover-content-available-width) overflow-y-auto rounded-none border-none bg-background/90 p-0 shadow-none backdrop-blur duration-100 outline-hidden"`). Zero Dialog workaround needed! |
| **S0-DEC-03** | Header controls (`LayoutToggle`, `ModeSwitcher`, mobile search, `GitHubLink`, visual style `<select>`) | `v4/components/site-header.tsx:31-56`, `v4/components/mode-switcher.tsx:13-97`, `svelte/.../layout-toggle.svelte:12-24` | Remove desktop & mobile `<select aria-label="Visual style">` (styles remain selectable via `/create`, `?preset=`, and `localStorage`). Add `LayoutToggle` (`hidden 3xl:flex`, `GalleryHorizontal` icon, toggles `.layout-fixed`/`.layout-full` + `localStorage["shadcn-dioxus-layout"]`). Upgrade `ModeSwitcher` to v4 6-path half-circle SVG (`BrightnessIcon`), global `D` key shortcut (ignoring editable elements), and `meta[name="theme-color"]` sync (`#ffffff`/`#09090b`). Hide mobile search icon button below `md` per v4/svelte (`Cmd/Ctrl+K`, `/` and `MobileNav` remain active). Keep `GitHubLink` as ghost `h-8` icon link with no external star-count API fetch. |
| **S0-DEC-04** | Local dev build profile (`site/Cargo.toml`) | `[No upstream precedent — local synthesis]`, `site/Cargo.toml:53-59` | Preserve `[profile.dev] debug = "line-tables-only"` and `[profile.dev.package."*"] opt-level = 3`, adding `opt-level = 0` overrides strictly for local path crates (`shadcn-dioxus`, `shadcn-dioxus-registry`, `shadcn-dioxus-primitives`) to cut iterative site rebuild times without sacrificing third-party/`monoxus` optimization. |
| **S0-DEC-05** | Transitional wrappers for un-overhauled pages (Waves S2–S4) | `site/src/components/docs_layout.rs:16-52`, `site/src/pages/{blocks,charts,examples,colors,create,typeset}.rs` | Unifying `AppLayout` to full-bleed removes old `SiteShellLayout`/`DocsLayout` outer padding from 6 gallery/studio pages. In Wave S0, wrap `blocks`, `charts`, `examples`, `colors` in `div.container-wrapper.py-8 > div.container` and wrap `create`, `typeset` in `div[data-slot="designer"].min-h-0.flex-1.overflow-y-auto > div.container-wrapper.py-8 > div.container` so footer auto-hides (`data-slot="designer"`) while keeping vertical scrolling functional until Wave S4 introduces the viewport-locked studio layout. |
| **S0-DEC-06** | Default typography (`Geist` / `Geist Mono`), `MainNav` link scale (`14px` / `h-8`), global token parity & hydration guard | `v4/lib/fonts.ts:1-24`, `v4/app/globals.css:100-184`, `svelte/docs/src/lib/components/main-nav.svelte:18-30` (`7da90a3`), `svelte/docs/src/routes/(app)/+layout.svelte` (`7da90a3`) | Load `Geist` (`100..900`) and `Geist Mono` (`400..700`) via Google Fonts in `site/index.html`, align `:root`/`.dark` tokens in `site/assets/input.css` to `v4`/`shadcn-svelte` (`oklch(0% 0 0)`, blue `--chart-1..5`, dark `--sidebar-ring: 0.439`), match `MainNav` classes to latest `shadcn-svelte` (`h-8 gap-1.5 rounded-md border-0 px-2.5 text-sm font-medium text-black dark:text-white active:translate-y-0`), and gate `DesignSystemProvider` DOM overrides on explicit `?preset=` / `localStorage` / user mutation so default loads keep `Geist` with zero post-hydration font flip. |

---

## 2. Exhaustive Feature Surface & Bounded Work Slices

### Slice S0.1 — CSS Tokens, Utilities, `index.html`, `Cargo.toml` & Theme/Layout Runtime
**Owned Files**:
- `site/Cargo.toml`
- `site/index.html`
- `site/assets/input.css`
- `site/src/theme.rs`
- `site/src/main.rs`

**Exact Requirements**:
1. **`site/Cargo.toml`** (`lines 53-59`):
   - Append `[profile.dev.package.shadcn-dioxus]`, `[profile.dev.package.shadcn-dioxus-registry]`, `[profile.dev.package.shadcn-dioxus-primitives]` with `opt-level = 0`.
2. **`site/index.html`** (`lines 1-59`):
   - Keep `<html lang="en" ...>` and `<div id="main"></div>` intact (`site/scripts/check_export.sh:87,92-98`).
   - Update `<html>` classes to: `style-nova layout-fixed [--header-height:calc(var(--spacing)*14)] lg:[--header-height:calc(var(--spacing)*16)]`.
   - Add `<meta name="theme-color" content="#ffffff">` in `<head>`.
   - Extend pre-paint IIFE `<script>` before `catch (_) {}`:
     - Sync `meta[name="theme-color"]` content to `'#09090b'` when `isDark`, else `'#ffffff'`.
     - Read `localStorage.getItem('shadcn-dioxus-layout')`: if `'full'`, swap `layout-fixed` -> `layout-full` on `document.documentElement`; otherwise ensure `layout-fixed`.
   - Update `<body>` class to: `group/body overscroll-none font-sans text-foreground antialiased [--footer-height:calc(var(--spacing)*14)] xl:[--footer-height:calc(var(--spacing)*24)]`.
3. **`site/assets/input.css`**:
   - Delete unlayered `--header-height: 71px;` at line 121 (prevents CSS Cascade Layer override of `<html>` Tailwind utilities).
   - Add `@custom-variant fixed (&:is(.layout-fixed *));` after `@custom-variant dark`.
   - In `@theme inline`: add `--breakpoint-3xl: 1600px;`, `--breakpoint-4xl: 2000px;`, `--color-surface: var(--surface);`, `--color-surface-foreground: var(--surface-foreground);`, `--color-code: var(--code);`, `--color-code-foreground: var(--code-foreground);`, `--color-code-highlight: var(--code-highlight);`, `--color-code-number: var(--code-number);`, `--color-selection: var(--selection);`, `--color-selection-foreground: var(--selection-foreground);`.
   - In `:root` (light): add `--surface: oklch(0.98 0 0);`, `--surface-foreground: var(--foreground);`, `--code: var(--surface);`, `--code-foreground: var(--surface-foreground);`, `--code-highlight: oklch(0.96 0 0);`, `--code-number: oklch(0.56 0 0);`, `--selection: oklch(0.145 0 0);`, `--selection-foreground: oklch(1 0 0);`.
   - In `.dark`: add `--surface: oklch(0.2 0 0);`, `--surface-foreground: oklch(0.708 0 0);`, `--code: var(--surface);`, `--code-foreground: var(--surface-foreground);`, `--code-highlight: oklch(0.27 0 0);`, `--code-number: oklch(0.72 0 0);`, `--selection: oklch(0.922 0 0);`, `--selection-foreground: oklch(0.205 0 0);`.
   - Add `@utility` definitions: `border-grid`, `border-ghost`, `section-soft`, `theme-container`, `container-wrapper`, `container`, `extend-touch-target` matching `v4/app/globals.css:234-280`.
   - Update `@layer base`: add `::selection { @apply bg-selection text-selection-foreground; }`, `html { scroll-padding-top: var(--header-height); @apply overscroll-y-none; }`, `body { position: relative; font-synthesis-weight: none; text-rendering: optimizeLegibility; }`, `a:active, button:active { @apply opacity-60 md:opacity-100; }`, `.cn-font-heading { @apply font-heading; }`, `[data-slot="layout"] { @apply overscroll-none; }`.
4. **`site/src/theme.rs` & `site/src/main.rs`**:
   - In `apply_theme_class_to_dom`: also update `document.query_selector("meta[name='theme-color']")` `content` to `"#09090b"` (dark) / `"#ffffff"` (light).
   - Register a global `keydown` listener in `ThemeProvider` (wasm32, with `use_drop` cleanup) for `d`/`D` without `meta`/`ctrl`/`alt` modifiers, ignoring `INPUT`/`TEXTAREA`/`SELECT`/`isContentEditable`, calling `theme.toggle()` and `evt.prevent_default()`.
   - Add hydration-safe `LayoutMode` (`Fixed` | `Full`), `LayoutContext(Signal<Option<LayoutMode>>)`, `LayoutProvider`, and `use_layout()` syncing `.layout-fixed`/`.layout-full` on `<html>` and `localStorage["shadcn-dioxus-layout"]`.
   - Mount `LayoutProvider` inside `App` (`site/src/main.rs`).

---

### Slice S0.2 — Shared Page Primitives (`PageHeader*`, `Announcement`, `PageNav`), `SiteFooter`, and `BrightnessIcon`
**Owned Files**:
- `site/src/components/icons.rs`
- `site/src/components/page_header.rs` (new)
- `site/src/components/site_footer.rs` (new)

**Exact Requirements**:
1. **`site/src/components/icons.rs`**:
   - Add `BrightnessIcon` (`#[props(default = "size-4.5".to_string())] class: String`) emitting the exact 6-path Tabler `IconBrightness` SVG from `v4/components/mode-switcher.tsx:38-56` with `"aria-hidden": "true"`.
2. **`site/src/components/page_header.rs`**:
   - Export `PageHeader`, `PageHeaderHeading`, `PageHeaderDescription`, `PageActions`, `Announcement`, `PageNav` using `shadcn_dioxus::cn`, `shadcn_dioxus::{BadgeVariant, badge_variants}`, and `dioxus_icons::lucide::ArrowRight`:
     - `PageHeader`: `<section class={cn(["border-grid", class])}><div class="container-wrapper"><div class="container flex flex-col items-center gap-2 px-6 py-8 text-center md:py-16 lg:py-20 xl:gap-4">{children}</div></div></section>`
     - `PageHeaderHeading`: `<h1 class={cn(["leading-tighter max-w-3xl text-3xl font-semibold tracking-tight text-balance text-primary lg:leading-[1.1] lg:font-semibold xl:text-5xl xl:tracking-tighter", class])}>{children}</h1>`
     - `PageHeaderDescription`: `<p class={cn(["max-w-4xl text-base text-balance text-foreground sm:text-lg", class])}>{children}</p>`
     - `PageActions`: `<div class={cn(["flex w-full items-center justify-center gap-2 pt-2 **:data-[slot=button]:shadow-none", class])}>{children}</div>`
     - `Announcement`: `Link` to `Route::DocPageView { slug: vec!["changelog".to_string()] }` with `badge_variants(BadgeVariant::Secondary, Some("bg-muted"))`, `"data-slot": "badge"`, `"data-variant": "secondary"`, optional text override (defaulting to current `SHADCN_DIOXUS_VERSION` announcement), and `ArrowRight { class: "size-3", "aria-hidden": "true" }`.
     - `PageNav`: `<div id={id} class={cn(["container-wrapper scroll-mt-24", class])}><div class="container flex items-center justify-between gap-4 py-4">{children}</div></div>`
3. **`site/src/components/site_footer.rs`**:
   - Mirror `v4/components/site-footer.tsx:3-41`:
     - `<footer class="group-has-[.docs-nav]/body:pb-20 group-has-[.section-soft]/body:bg-surface/40 group-has-[[data-slot=designer]]/body:hidden group-has-[[data-slot=docs]]/body:hidden group-has-[.docs-nav]/body:sm:pb-0 dark:bg-transparent dark:group-has-[.section-soft]/body:bg-surface/40 3xl:fixed:bg-transparent">`
     - `<div class="container-wrapper px-4 xl:px-6"><div class="flex h-(--footer-height) items-center justify-between"><div class="w-full px-1 text-center text-xs leading-loose text-muted-foreground sm:text-sm">...</div></div></div>`
     - Preserve shadcn-dioxus links (`/llms.txt`, `/r/index.json`, GitHub `https://github.com/techton7/shadcn-dioxus`).

---

### Slice S0.3 — `SiteHeader` (`MainNav`, `MobileNav`, `CommandMenu` Trigger + Pages, `ModeSwitcher`, `LayoutToggle`, `GitHubLink`, `+ New` CTA)
**Owned Files**:
- `site/src/components/site_header.rs`
- `site/src/components/search_dialog.rs`

**Exact Requirements**:
1. **`site/src/components/site_header.rs`**:
   - `<header class="sticky top-0 z-50 w-full bg-background">` (no `border-b`, no `backdrop-blur`, no `h-[71px]`).
   - Inner wrappers:
     - `<div class="container-wrapper px-6 group-has-data-[slot=designer]/layout:max-w-none 3xl:fixed:px-0">`
     - `<div class="flex h-(--header-height) items-center **:data-[slot=separator]:h-4! group-has-data-[slot=designer]/layout:fixed:max-w-none 3xl:fixed:container">`
   - **Left**:
     - `MobileNav` (`class: "flex lg:hidden"`): `DialogRoot` controlled by `mobile_open`:
       - `DialogTrigger` styled as ghost button (`extend-touch-target h-8 touch-manipulation items-center justify-start gap-2.5 p-0! hover:bg-transparent focus-visible:bg-transparent focus-visible:ring-0 active:bg-transparent dark:hover:bg-transparent inline-flex lg:hidden`), with `on_click: move |evt| { if mobile_open() { evt.prevent_default(); mobile_open.set(false); } }`, 2-line animated bars (`top-1`/`top-[0.4rem] -rotate-45` and `top-2.5`/`top-[0.4rem] rotate-45`), `<span class="sr-only">Toggle Menu</span>`, and `Menu` label (`flex h-8 items-center text-lg leading-none font-medium`).
       - `DialogPortal` -> `DialogContent` (NO `DialogOverlay`), `prevent_body_pointer_events: Some(false)`, `class: "no-scrollbar fixed inset-x-0 top-(--header-height) bottom-0 z-40 h-[calc(100dvh-var(--header-height))] w-full overflow-y-auto rounded-none border-none bg-background/90 p-0 shadow-none backdrop-blur duration-100 outline-hidden"`.
       - Inside `DialogContent`: `DialogTitle` (`sr-only`, "Navigation Menu"), `DialogDescription` (`sr-only`, "Navigate shadcn-dioxus pages, documentation sections, and components."), `<div class="flex flex-col gap-12 overflow-auto px-6 py-6">` with `Menu` section (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Examples`, `Colors`, `Typeset`, `Create` styled as `text-2xl font-medium` links closing menu on click) + `SidebarNavList { on_navigate: move |_| mobile_open.set(false) }`.
     - `MainNav` (`nav aria_label="Primary" class="hidden items-center gap-0 lg:flex"`):
       - 7 items (`Home` `/`, `Docs` `/docs/installation`, `Components` `/docs/components`, `Blocks` `/blocks`, `Charts` `/charts/area`, `Typeset` `/typeset`, `Create` `/create`).
       - Each item uses `Link` styled with `button_variants(ButtonVariant::Ghost, ButtonSize::Sm, Some("px-2.5 relative items-center data-[active=true]:text-primary"))`, `"data-slot": "button"`, `"data-active": if is_active { "true" } else { "false" }`.
       - Active matching: normalized `use_route::<Route>()` path (`Home`: exact `"/"`, `Docs`: `"/docs/installation"` or `"/docs"` or prefix `"/docs/"` excluding `"/docs/components"`, `Components`: `"/docs/components"` or prefix `"/docs/components/"`, `Blocks`: `"/blocks"` or prefix `"/blocks/"`, `Charts`: `"/charts"` or prefix `"/charts/"`, `Typeset`: `"/typeset"`, `Create`: `"/create"`).
   - **Right** (`div class="ml-auto flex items-center gap-2 md:flex-1 md:justify-end"`):
     - `<div class="hidden w-full flex-1 md:flex md:w-auto md:flex-none">` containing `CommandMenu` trigger `shadcn_dioxus::Button` (`variant: ButtonVariant::Outline`, `class: "relative h-8 w-full justify-start rounded-lg border-none bg-muted pl-3 text-foreground shadow-none transition-colors hover:bg-muted/50 md:w-48 lg:w-40 xl:w-64 dark:bg-card"`, `on_click: move |_| search_open.set(true)`, labels `<span class="hidden xl:inline-flex">Search documentation...</span>` + `<span class="inline-flex xl:hidden">Search...</span>`).
     - `Separator { orientation: SeparatorOrientation::Vertical, class: "ml-2 hidden lg:block" }`
     - `GitHubLink`: `a` with `button_variants(ButtonVariant::Ghost, ButtonSize::Sm, Some("h-8 shadow-none"))`, `"data-slot": "button"`, `href: "https://github.com/techton7/shadcn-dioxus"`, `target: "_blank"`, `rel: "noreferrer"`, `aria_label: "shadcn-dioxus on GitHub"`, `GithubIcon { class: "size-4" }`.
     - `Separator { orientation: SeparatorOrientation::Vertical, class: "hidden 3xl:flex" }`
     - `LayoutToggle`: `shadcn_dioxus::Button` (`variant: ButtonVariant::Ghost`, `size: ButtonSize::Icon`, `class: "hidden size-8 3xl:flex"`, `title: "Toggle layout"`, `on_click: move |_| layout.toggle()`, `span { class: "sr-only", "Toggle layout" }`, `GalleryHorizontal { class: "size-4", "aria-hidden": "true" }`).
     - `Separator { orientation: SeparatorOrientation::Vertical }`
     - `ModeSwitcher`: `shadcn_dioxus::Button` (`variant: ButtonVariant::Ghost`, `size: ButtonSize::Icon`, `class: "group/toggle extend-touch-target size-8"`, `title: "Toggle theme"`, `aria_label: if is_dark { "Switch to light mode" } else { "Switch to dark mode" }`, `on_click: move |_| theme.toggle()`, `BrightnessIcon { class: "size-4.5" }`, `span { class: "sr-only", "Toggle theme" }`).
     - `<div class="flex items-center gap-2 group-has-data-[slot=designer]/layout:hidden">` containing `Separator { orientation: SeparatorOrientation::Vertical }` + `Link` to `Route::Create {}` styled with `button_variants(ButtonVariant::Default, ButtonSize::Sm, Some("h-[31px] rounded-lg"))`, `"data-slot": "button"`, `Plus { class: "size-3.5", "aria-hidden": "true" }`, `"New"`.
   - Remove both `<select aria-label="Visual style">` instances, `ShadcnDioxusMark` wordmark, version badge `TooltipRoot`, and mobile `sm:hidden` search icon button.
2. **`site/src/components/search_dialog.rs`**:
   - Add static `PAGE_ENTRIES: &[SearchEntry]` covering `Home` (`/`), `Blocks` (`/blocks`), `Charts` (`/charts/area`), `Examples` (`/examples`), `Colors` (`/colors`), `Typeset` (`/typeset`), `Create` (`/create`) with section `"Pages"` and relevant keywords, included in `search_docs()` so `/examples` and `/colors` are immediately discoverable via `CommandMenu`.

---

### Slice S0.4 — Unified `AppLayout`, Route-Group Refactor, Sticky Offset Cleanup & Transitional Wrappers
**Owned Files**:
- `site/src/components/mod.rs`
- `site/src/components/docs_layout.rs`
- `site/src/components/sidebar_nav.rs`
- `site/src/routes.rs`
- `site/src/pages/home.rs`
- `site/src/pages/not_found.rs`
- `site/src/pages/colors.rs`
- `site/src/pages/create.rs`
- `site/src/pages/typeset.rs`
- `site/src/pages/blocks.rs`
- `site/src/pages/charts.rs`
- `site/src/pages/examples.rs`

**Exact Requirements**:
1. **`site/src/components/mod.rs`**:
   - Declare & re-export `page_header::{Announcement, PageActions, PageHeader, PageHeaderDescription, PageHeaderHeading, PageNav}`, `site_footer::SiteFooter`, and `docs_layout::{AppLayout, DocPageShell, DocsLayout, DocsPager}` (keep `SiteShellLayout` as a deprecated/pub alias if needed, or replace directly since `routes.rs` is the sole consumer).
2. **`site/src/components/docs_layout.rs`**:
   - Replace `SiteShellLayout` with `AppLayout`:
     ```rust
     div {
         "data-slot": "layout",
         class: "group/layout relative z-10 flex min-h-svh flex-col bg-background has-data-[slot=designer]:h-svh has-data-[slot=designer]:overflow-hidden",
         SiteHeader {}
         main {
             class: "flex min-h-0 flex-1 flex-col",
             Outlet::<Route> {}
         }
         SiteFooter {}
         // Workaround for dioxus 0.8.0-alpha.4 markerless hydration anchor bug.
         {()}
     }
     ```
   - Refactor `DocsLayout` to nest under `AppLayout`:
     - Remove duplicate `SiteHeader {}` and outer `min-h-screen`.
     - Replace inner `<main>` with `<div data-slot="docs" class="min-w-0 flex-1 py-8 lg:pl-8">` (single `<main>` landmark, emits `data-slot="docs"` so `SiteFooter` hides on `/docs*`).
     - Keep trailing `{()}` hydration anchors.
   - Update sticky TOC in `DocPageShell`: `top-[103px] max-h-[calc(100vh-120px)]` -> `top-[calc(var(--header-height)+2rem)] max-h-[calc(100svh-var(--header-height)-3rem)]`.
3. **`site/src/components/sidebar_nav.rs`**:
   - Update line 16: `sticky top-[71px] hidden h-[calc(100vh-71px)]` -> `sticky top-(--header-height) hidden h-[calc(100svh-var(--header-height))]`.
4. **`site/src/routes.rs`**:
   - Single `#[layout(AppLayout)]` wrapping `Home`, `BlocksIndex`, `BlocksCategory`, `ChartsIndex`, `ChartsCategory`, `ExamplesIndex`, `ExamplePage`, `Colors`, `Create`, `Typeset`, nested `#[layout(DocsLayout)]` (`DocsIndex`, `ComponentsIndex`, `DocPageView`), and `NotFound`.
   - Keep `Preview` (`/preview/:name`) and `View` (`/view/:style/:name`) outside `AppLayout`.
5. **Page wrappers**:
   - `pages/home.rs`: remove outer `min-h-screen`, duplicate `SiteHeader {}`, inner `<main>`, and inline `<footer>`; wrap existing hero/preview/cards sections in `<div class="container-wrapper"><div class="container pb-16">...</div></div>` (preserving Home content until Wave S2).
   - `pages/not_found.rs`: remove outer `min-h-screen`, duplicate `SiteHeader {}`, and inner `<main>` (use `<div class="container-wrapper flex-1"><div class="container flex max-w-xl flex-col items-center justify-center py-28 text-center">...</div></div>`).
   - `pages/colors.rs`: wrap root in `div.container-wrapper.py-8 > div.container` and update `sticky top-[71px]` (line 79) to `sticky top-(--header-height)`.
   - `pages/create.rs` & `pages/typeset.rs`: wrap root in `div { "data-slot": "designer", class: "min-h-0 flex-1 overflow-y-auto", div { class: "container-wrapper py-8", div { class: "container", ... } } }`.
   - `pages/blocks.rs`, `pages/charts.rs`, `pages/examples.rs`: wrap root in `div.container-wrapper.py-8 > div.container`.

---

## 3. Deferred Scope (Waves S1–S4)

- **Wave S1**: `/docs/*` & `/docs/components` layout overhaul (`DocsSidebar` 18rem borderless + `Sections`, centered `max-w-[40rem]` article, `DocsCopyPage`, `IntersectionObserver` TOC, `ComponentPreview` + `View Code` drawer + `<CodeTabs>`, `.prose-shadcn` contrast/typography, 2–3 col text grid on `/docs/components`).
- **Wave S2**: `/` Home full-bleed `CardsDemo` bento showcase + `/examples/*` `PageHeader`/`PageNav`/`ThemeSelector`/`.section-soft` frame.
- **Wave S3**: `/blocks/*` unboxed toolbar + dot-canvas `ResizablePanelGroup`, `/charts/*` Svelte-style inline `ChartDisplay`/`ChartToolbar`/`View Code` `Sheet`, `/colors` per-palette `ColorFormatSelector` + external-label swatches.
- **Wave S4**: `/create` & `/typeset` viewport-locked (`h-svh`) designer studio with floating `Customizer` and `/preview/:name` iframe bridge + optional header `Customizer` dropdown.

---

## 4. Failure-Mode Verification Plan & Live Proof Paths

### Automated Checks (Required Before Browser Proof)
1. **CSS Cascade & Token Compilation**: `dx build` / `dx serve` compiles `site/assets/input.css` -> `site/assets/tailwind.css` with zero Tailwind v4 warnings/errors; inspect generated `tailwind.css` for `--header-height`, `layout-fixed`, `container-wrapper`, `group-has-\[\[data-slot=docs\]\]\/body\:hidden`, `group-has-\[\[data-slot=designer\]\]\/body\:hidden`, and verify unlayered `--header-height: 71px` is absent.
2. **Rust Host & WASM Checks**:
   - `cargo test --manifest-path site/Cargo.toml --features server` (all existing unit tests + new `SearchDialog` Pages search unit tests pass).
   - `cargo check --manifest-path site/Cargo.toml --target wasm32-unknown-unknown --features web` (0 errors, 0 warnings).
3. **Worker Tests**: `node --test site/worker/*.test.ts` (all 35 tests pass).
4. **Static grep guard**: Zero remaining `top-[71px]`, `h-[71px]`, `top-[103px]`, or `aria-label="Visual style"` in `site/src/` and `site/assets/input.css`.

### Live Browser Runtime Proofs (`ego-browser` against `SHADCN_NO_SSG_CACHE=1 dx serve --port 8085`)
1. **Header Height & Cascade (`/` at `1280×800` and `390×844`)**:
   - Desktop (`lg+`): `getComputedStyle(document.querySelector('header')).height === '64px'`, no `border-bottom-width` (`0px`), logo-less `MainNav` shows 7 items (`Home`, `Docs`, `Components`, `Blocks`, `Charts`, `Typeset`, `Create`), `+ New` links to `/create`, zero `<select>` in header.
   - Mobile (`390×844`): header height `56px`, `Menu` trigger visible on left.
2. **`MobileNav` Open / Close / Re-toggle Failure Mode (`390×844`)**:
   - Click `Menu` -> `DialogContent` mounts at `top === 56px`, `bottom === 844px` (`height === 788px`, zero 56px bottom overflow), `aria-expanded="true"`, body scroll locked.
   - Click `Menu` trigger AGAIN while open -> closes cleanly (`aria-expanded="false"`, does NOT bounce back open).
   - Re-open and press `Escape` -> closes cleanly.
   - Re-open and click `Colors` -> navigates to `/colors` and closes menu.
3. **Single `AppLayout` & Route-Group Guarantees**:
   - `/`: exactly 1 `<header>`, 1 `<main>`, 1 visible `<footer>` (`getComputedStyle(footer).display !== 'none'`).
   - `/docs/installation`: 1 `<header>`, 1 `<main>`, `data-slot="docs"` present, `SiteFooter` hidden (`display === 'none'`), `SidebarNav` `top === 64px`.
   - `/colors`: **zero** `SidebarNav` (`aside[aria-label="Documentation navigation"]` absent), `SiteFooter` visible, sticky format bar `top === 64px`, padded inside `.container`.
   - `/create` & `/typeset`: **zero** `SidebarNav`, `data-slot="designer"` present, `SiteFooter` hidden, `+ New` header CTA hidden (`display === 'none'`), vertical scroll container (`scrollHeight > clientHeight` or `overflow-y: auto`) remains scrollable.
   - `/nonexistent-route-404`: 1 `<header>`, 1 `<main>`, `SiteFooter` visible.
4. **`ModeSwitcher` (`D` Shortcut + `meta[name="theme-color"]`)**:
   - Press `d` outside inputs -> toggles `.dark` on `<html>` and syncs `meta[name="theme-color"]` between `#ffffff` and `#09090b`.
   - Open `CommandMenu` (`Cmd/Ctrl+K`), type `d` inside search `<input>` -> does NOT toggle `.dark`; search `"Colors"` and `"Examples"` -> both appear in results and navigate cleanly.
5. **`LayoutToggle` (`1680×900` `>= 3xl`)**:
   - `LayoutToggle` visible at `1680px` (`hidden` at `1280px`), clicking toggles `<html>` class between `layout-fixed` and `layout-full` and persists `localStorage["shadcn-dioxus-layout"]`.


---

## 5. Phase S0-B Parity Completion (`CommandMenu`, `MobileNav`, `MainNav`, `SiteHeader` Modularization)

Deep 3-way scout (`reference/shadcn-ui/apps/v4`, `reference/shadcn-svelte/docs`, `ui/shadcn-dioxus/site` + `monoxus`/`registry` substrate) identified remaining S0 global shell gaps. Phase S0-B closes them before Wave S1.

### 5.1 Locked Decisions (`S0-DEC-06..10`)

| ID | Decision / Divergence | Reference Basis | Locked Contract |
|---|---|---|---|
| **S0-DEC-06** | `CommandMenu` backdrop & vertical placement | `v4/components/command-menu.tsx:439,629,633` vs `svelte/command-menu.svelte:160-163` + `dialog-content.svelte:26,31` | Adopt `v4` top-anchored `fixed top-[15%] left-1/2 z-50 w-[min(92vw,32rem)] -translate-x-1/2 sm:max-w-lg` + `rounded-xl border-none bg-clip-padding p-2 pb-11 shadow-2xl ring-4 ring-neutral-200/80 dark:bg-neutral-900 dark:ring-neutral-800` (no `X` close button), paired with subtle `DialogOverlay` (`fixed inset-0 z-50 bg-black/10 backdrop-blur-xs`). |
| **S0-DEC-07** | `CommandMenu` 5 groups & fixed `Command` substrate (via Tracks P2 + P3) | `v4/components/command-menu.tsx:182-376`, `svelte/command-menu.svelte:174-287`, Tracks P2 + P3 (`ui_sdk_monoxus_popover_command_remediation_ledger.md` Sections 2–3), `site/src/palette.rs:133` | After Track P2 fixes `ui-sdk`/`monoxus` `Command` O(N) batched registration, rank cache, flat DP scoring & `use_memo` isolation, and Track P3 fixes `shadcn_dioxus::CommandItem` conditional `Check` mount, mount ALL 5 groups (`Pages` 7, `Styles` 8 with v4 SVGs, `Docs`/`Components` from `nav_sections()`, `Blocks` 18 from `pub ALL_BLOCKS`, `Colors` 26 palettes / 286 swatches with normalized space-separated CSS Color 4 `oklch(...)`) directly in `CommandRoot { should_filter: true, loop_focus: true }` using `shadcn_dioxus::CommandItem` (or `CommandMenuItem` wrapping `shadcn_dioxus::CommandItem` with `h-9 rounded-md border border-transparent px-3! font-medium data-selected:border-input data-selected:bg-input/50`), with zero client-side workarounds and full `on_value_change` highlight sync! |
| **S0-DEC-08** | `CommandMenu` footer bar & `Cmd/Ctrl+C` copy guard | `v4/command-menu.tsx:148,169,394-417,479-500`, `svelte/command-menu.svelte:59,77,124-138,290-312` | Fixed bottom footer (`absolute inset-x-0 bottom-0 z-20 flex h-10 items-center gap-2 rounded-b-xl border-t border-t-neutral-100 bg-neutral-50 px-4 text-xs font-medium text-muted-foreground dark:border-t-neutral-700 dark:bg-neutral-800`): left `Kbd { CornerDownLeft }` + dynamic label (`Go to Page` / `Go to Block` / `Copy OKLCH` / `Open in shadcn/create`); right (when `copy_payload` non-empty) vertical `Separator` (`h-4! self-center!`) + `KbdGroup { Kbd "⌘", Kbd "C" }` + `{copy_payload}` (`shadcn-dioxus add <name>` for components/blocks; `{name}-{scale}` for colors). `Cmd/Ctrl+C` triggers only when `open() && !copy_payload.is_empty()` and search `<input>` has no active text selection (`selection_start == selection_end`). |
| **S0-DEC-09** | `MobileNav` internal sections & header modularization | `v4/components/mobile-nav.tsx:19-61,115-185`, `svelte/components/mobile-nav.svelte:48,81-104`, `svelte/lib/navigation.ts:25-70` | Split `site_header.rs` into `components/site_header.rs`, `components/main_nav.rs`, `components/mobile_nav.rs`, and `components/command_menu.rs` (keeping `SearchDialog` re-export or replacing directly). Fix `MobileNav` trigger artifacts (`aria-expanded:bg-transparent data-[state=open]:bg-transparent active:translate-y-0! active:opacity-100!`), close `mobile_open` whenever `CommandMenu` opens, and replace `SidebarNavList` inside `MobileNav` with `v4`/`svelte` `gap-12` > `Menu` + `Sections` (`Introduction`, `Components`, `Installation`, `Theming`, `CLI`, `Forms`, `Registry`, `Changelog`) + `gap-8` doc groups (`text-sm font-medium text-muted-foreground` headers + `flex items-center gap-2 text-2xl font-medium` links). |
| **S0-DEC-10** | `MainNav` button metrics, `GitHubLink` symmetry & `Customizer` deferral | `style-nova.css:181-183`, `svelte/customizer.svelte:30-138`, `v4/designer-actions.tsx:10-39` | Keep `MainNav` on `ButtonSize::Sm` (`h-7 text-[0.8rem]`, matching `shadcn-svelte` + active `style-nova`). Change `GitHubLink` from `ButtonSize::Sm` (`36×32`) to `ButtonSize::Icon` (`size-8` `32×32`) for symmetry with `LayoutToggle` and `ModeSwitcher`. Keep `Customizer`/`DesignerActions` deferred to Wave S4. |

### 5.2 Exact RSX Layout Blueprint & Bounded Work Slices

#### Slice S0.5 — `CommandMenu` (`command_menu.rs`), `StyleIcon` (`icons.rs`), `ALL_BLOCKS` Visibility & OKLCH Normalization
**Owned Files**:
- `site/src/components/icons.rs` (add `StyleIcon { name: String, class: String }` with exact 8 SVGs from `v4/registry/styles.tsx:1-188`)
- `site/src/palette.rs` (add `pub fn normalized_oklch(&self) -> String` converting legacy comma `oklch(0.99,0.00,0)` -> CSS Color 4 space `oklch(0.99 0.00 0)`, plus unit test)
- `site/src/pages/blocks.rs` (expose `pub struct BlockMeta` and `pub const ALL_BLOCKS: &[BlockMeta]`)
- `site/src/components/command_menu.rs` (new — replaces `search_dialog.rs`)

**RSX Blueprint (`CommandMenu`)**:
```rust
DialogRoot {
    open: Some(open()),
    on_open_change: move |next| {
        if next {
            if let Some(cb) = on_open { cb.call(()); }
        }
        open.set(next);
    },
    DialogTrigger {
        class: "{trigger_class}", // relative h-8 w-full justify-start rounded-lg border-none bg-muted pl-3 ...
        "data-slot": "button",
        span { class: "hidden xl:inline-flex", "Search documentation..." }
        span { class: "inline-flex xl:hidden", "Search..." }
    }
    DialogPortal {
        DialogOverlay {
            class: "fixed inset-0 z-50 bg-black/10 backdrop-blur-xs transition-opacity duration-150 ease-out data-[starting-style]:opacity-0 data-[ending-style]:opacity-0",
        }
        DialogContent {
            class: "fixed top-[15%] left-1/2 z-50 w-[min(92vw,32rem)] -translate-x-1/2 rounded-xl border-none bg-background bg-clip-padding p-2 pb-11 text-popover-foreground shadow-2xl ring-4 ring-neutral-200/80 outline-hidden sm:max-w-lg dark:bg-neutral-900 dark:ring-neutral-800",
            DialogTitle { class: "sr-only", "Search documentation..." }
            DialogDescription { class: "sr-only", "Search for a command to run..." }
            CommandRoot {
                should_filter: true,
                loop_focus: true,
                value: active_value(),
                on_value_change: move |val| active_value.set(Some(val)),
                class: "flex h-full w-full flex-col overflow-hidden rounded-none bg-transparent",
                // Input wrapper matching v4/svelte border-input bg-input/50 h-9 rounded-md
                div {
                    "data-slot": "command-input-wrapper",
                    class: "mb-0 flex h-9 items-center gap-2 rounded-md border border-input bg-input/50 px-3",
                    Search { class: "size-4 shrink-0 opacity-50", "aria-hidden": "true" }
                    CommandInput {
                        auto_focus: true,
                        value: query(),
                        on_value_change: move |q| query.set(q),
                        placeholder: "Search documentation...",
                        aria_label: "Search documentation",
                        class: "flex h-9 w-full bg-transparent py-0 text-sm outline-hidden placeholder:text-muted-foreground",
                    }
                }
                CommandList {
                    class: "no-scrollbar max-h-[300px] min-h-80 scroll-pt-2 scroll-pb-1.5 overflow-x-hidden overflow-y-auto",
                    // Empty state + 5 filtered groups (Pages, Styles, Docs/Components, Blocks, Colors)
                    // Each CommandGroupHeading: "scroll-mt-16 p-3 pb-1 text-xs font-medium text-muted-foreground"
                    // Each CommandItem: "relative flex h-9 cursor-default items-center gap-2 rounded-md border border-transparent px-3 text-sm font-medium outline-hidden select-none data-selected:border-input data-selected:bg-input/50"
                }
            }
            // Fixed bottom footer bar matching v4:479-500 / svelte:290-312
            div {
                class: "absolute inset-x-0 bottom-0 z-20 flex h-10 items-center gap-2 rounded-b-xl border-t border-t-neutral-100 bg-neutral-50 px-4 text-xs font-medium text-muted-foreground dark:border-t-neutral-700 dark:bg-neutral-800",
                div {
                    class: "flex items-center gap-2",
                    Kbd { class: "border bg-background", CornerDownLeft { class: "size-3", "aria-hidden": "true" } }
                    "{enter_action_label}"
                }
                if !copy_payload.is_empty() {
                    Separator { orientation: SeparatorOrientation::Vertical, class: "h-4! self-center!" }
                    div {
                        class: "flex items-center gap-1.5 truncate",
                        KbdGroup {
                            Kbd { class: "border bg-background", "⌘" }
                            Kbd { class: "border bg-background", "C" }
                        }
                        span { class: "truncate font-mono", "{copy_payload}" }
                    }
                }
            }
        }
    }
}
```

#### Slice S0.6 — `MobileNav` (`mobile_nav.rs`), `MainNav` (`main_nav.rs`), `SiteHeader` (`site_header.rs`) & `components/mod.rs`
**Owned Files**:
- `site/src/components/mobile_nav.rs` (new)
- `site/src/components/main_nav.rs` (new)
- `site/src/components/site_header.rs` (slimmed coordinator mounting `MobileNav`, `MainNav`, `CommandMenu`, `GitHubLink`, `LayoutToggle`, `ModeSwitcher`, `+ New`)
- `site/src/components/mod.rs` (export `command_menu::CommandMenu`, `main_nav::MainNav`, `mobile_nav::MobileNav`; remove old `search_dialog.rs`)

**RSX Blueprint (`MobileNav` internal panel)**:
```rust
div {
    class: "flex flex-col gap-12 overflow-auto px-6 py-6",
    // 1. Menu
    div {
        class: "flex flex-col gap-4",
        div { class: "text-sm font-medium text-muted-foreground", "Menu" }
        div {
            class: "flex flex-col gap-3",
            // Home, Docs, Components, Blocks, Charts, Examples, Colors, Typeset, Create
            // Link class: "flex items-center gap-2 text-2xl font-medium"
        }
    }
    // 2. Sections
    div {
        class: "flex flex-col gap-4",
        div { class: "text-sm font-medium text-muted-foreground", "Sections" }
        div {
            class: "flex flex-col gap-3",
            // Introduction, Components, Installation, Theming, CLI, Forms, Registry, Changelog
            // Link class: "flex items-center gap-2 text-2xl font-medium"
        }
    }
    // 3. Doc groups (nav_sections())
    div {
        class: "flex flex-col gap-8",
        for section in nav_sections().iter() {
            div {
                key: "{section.title}",
                class: "flex flex-col gap-4",
                div { class: "text-sm font-medium text-muted-foreground", "{section.title}" }
                div {
                    class: "flex flex-col gap-3",
                    for item in section.items.iter() {
                        Link {
                            key: "{item.path}",
                            to: item.path,
                            onclick: move |_| open.set(false),
                            class: "flex items-center gap-2 text-2xl font-medium",
                            "{item.title}"
                        }
                    }
                }
            }
        }
    }
}
```

### 5.3 Phase S0-B Failure-Mode Verification Assertions
1. **Unit tests (`cargo test --manifest-path site/Cargo.toml --features server`)**:
   - `palette::tests`: `normalized_oklch()` converts `"oklch(0.99,0.00,0)"` -> `"oklch(0.99 0.00 0)"` (0 commas).
   - `command_menu::tests`: filtering matches `Pages` (`/colors`, `/examples`), `Styles` (`nova`, `lyra`), `Docs`/`Components` (`button` -> copy payload `"shadcn-dioxus add button"`), `Blocks` (`sidebar-01` -> copy payload `"shadcn-dioxus add sidebar-01"`), and `Colors` (`slate-500` -> normalized OKLCH + copy payload `"slate-500"`), and empty-query item count stays bounded (`< 150`).
2. **Live `ego-browser` proofs (`1280×800` & `390×844`)**:
   - **Focus restore**: Click `CommandMenu` trigger -> press `Escape` -> `document.activeElement` returns to the header `CommandMenu` trigger button.
   - **Dynamic footer bar & highlight**: ArrowDown through `Pages` -> `Styles` -> `Components` -> `Blocks` -> search `"slate-500"` -> verify footer text transitions (`Go to Page` -> `Open in shadcn/create` -> `Go to Page` + `shadcn-dioxus add ...` -> `Go to Block` -> `Copy OKLCH` + `slate-500`) and highlighted item has computed `border-color !== transparent` (`data-selected` matched).
   - **Color swatch CSS validity**: Searching `"blue-500"` renders swatch element whose computed `backgroundColor` is non-transparent (`rgba(0, 0, 0, 0)` forbidden).
   - **Style selection**: Selecting a style (e.g. `Lyra`) updates `document.documentElement.classList.contains("style-lyra")`, navigates to `/create`, and closes `CommandMenu`.
   - **Input guards**: Typing `d` inside `CommandMenu` input does not toggle `.dark`; selecting text in input and pressing `Cmd/Ctrl+C` does not close the dialog or overwrite copy.
   - **`MobileNav` parity (`390×844`)**: Opening `MobileNav` leaves trigger `backgroundColor === 'rgba(0, 0, 0, 0)'` (no gray pill), renders `Menu` + `Sections` + doc groups all with computed `fontSize === '24px'` (`text-2xl`), and pressing `Cmd/Ctrl+K` while `MobileNav` is open closes `MobileNav` before opening `CommandMenu` (no stacked overlays).
