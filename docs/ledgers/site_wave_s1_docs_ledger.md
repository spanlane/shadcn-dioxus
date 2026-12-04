# Wave S1 Exhaustive Feature Ledger: Docs 3-Column Shell, `typeset.css`, Code Blocks, `ComponentPreview` & `/docs/components` (`ui/ui-sdk`, `ui/monoxus`, `ui/shadcn-dioxus/site/`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/site_wave_s1_docs_ledger.md`  
**Workstream**: `shadcn-dioxus/site` Layout Alignment to `ui.shadcn.com` & `shadcn-svelte` (Wave S1 of S0–S4)  
**Truth State**: `[runtime-proven]` (Verified 2026-12-04: Track P4 `ui-sdk/scripts/verify.sh` 492/492 + 4/4 doctests pass, `monoxus` full `verify.sh` 864/864 pass including `collapsible_test` 21/21 + `disclosure_dimensions_test` 14/14 + `menu` 58/58 + WASM check pass; `site` Worker 35/35 pass, host tests 14/14 pass, WASM check 0 errors/0 warnings; `ego-browser` live proofs on `http://127.0.0.1:8085` across `1280×800` & `390×844` verifying 3-column `DocsLayout` + `DocsSidebar` (`288px`, `Sections -> Components -> Get Started -> Registry` order with `EXCLUDED_SECTIONS`/`EXCLUDED_PAGES`, single in-viewport active highlight on `/docs/theming`, `sessionStorage` scroll restore, 9 `PAGES_NEW` dots), `.typeset` (`640px`, 0 `.prose-shadcn`, `Geist` post-hydration), `IntersectionObserver` TOC scroll-spy, `ComponentPreview` inline `View Code` + `CopyButton` Tooltip (`Copied`), `CodeTabs` `localStorage` reload persistence, `.steps > h3` `counter(step)` badge, Track P4 `CodeCollapsibleWrapper` visible closed `256px` preview (no `hidden`) + distinct dual trigger IDs + expand to `5437px` + vertical `Separator` centered at `808.3px` matching `Expand`/`Copy` (`0.0px` delta), 17 file-backed docs code blocks with `title="..." showLineNumbers` + `figcaption[data-not-typeset]` (`marginTop: 0px`), `DocsCopyPage` desktop `DropdownMenu` (`163px` `w-max!`, BOTH mouse click and keyboard `Enter` firing link click via `monoxus` `click_sync`) + mobile `Popover`, `/docs/components` 2–3 col plain link grid (82 links, 0 bordered cards) + synthesized `public/docs/components.md`, and `/docs/changelog` pager suppression; read-only conformance audit `s1-final-audit` PASS + Minor #1 `build.rs:345` resolved -> `0 Critical / 0 Major / 0 Minor`)  
**Reference Baselines**:
- `ui/reference/shadcn-ui` (`4057453`, `#12957`): `apps/v4/app/(app)/docs/layout.tsx`, `apps/v4/app/(app)/docs/[[...slug]]/page.tsx`, `apps/v4/app/(app)/(typeset)/typeset.css`, `apps/v4/app/globals.css`, `apps/v4/mdx-components.tsx`, `apps/v4/components/{docs-sidebar,docs-toc,docs-copy-page,components-list,component-preview,component-preview-tabs,component-source,code-tabs,code-collapsible-wrapper,code-block-command,copy-button,callout}.tsx`, `apps/v4/content/docs/components/radix/button.mdx`, `packages/shadcn/src/tailwind.css`
- `ui/reference/shadcn-svelte` (`7da90a3`, `#2995`): `docs/src/routes/(app)/(layout)/docs/+layout.svelte`, `docs/src/routes/(app)/(layout)/docs/[...slug]/+page.svelte`, `docs/src/app.css`, `docs/src/lib/styles/typeset.css`, `docs/src/lib/components/{docs-sidebar,docs-toc,docs-copy-page,components-list,component-preview,component-preview-tabs,component-source,code-tabs,code-collapsible-wrapper,pm-block,copy-button,callout}.svelte`, `docs/src/lib/components/mdsx/*`, `docs/content/components/button.md`
- Primitive References: `ui/reference/radix-ui/packages/react/collapsible/src/collapsible.tsx`, `ui/reference/bits-ui/packages/bits-ui/src/lib/bits/collapsible/collapsible.svelte.ts`
- Local Substrates: `ui/ui-sdk/src/collapsible/`, `ui/monoxus/src/collapsible/`, `ui/shadcn-dioxus/crates/registry/src/ui/{sidebar,dropdown_menu,popover,tabs,collapsible,tooltip,alert,button,badge,separator}.rs`, `ui/shadcn-dioxus/site/{build.rs,Cargo.toml,assets/input.css,src/**,content/**}`

---

## 1. Locked Decisions & Explicit Divergences

| ID | Decision / Divergence | Reference Basis | Locked Contract |
|---|---|---|---|
| **S1-DEC-01** | Track P4 `ui-sdk` + `monoxus` `Collapsible` remediation (`force_mount` & multi-trigger IDs) | `radix-ui/.../collapsible.tsx:136,167,213,222`, `bits-ui/.../collapsible.svelte.ts:106-109,173-205`, `monoxus/src/collapsible/components/{content.rs:73,103-117,trigger.rs:38}`, `monoxus/tests/auto_id_test.rs:868-947` | Fix both primitive bugs upstream in `ui-sdk` + `monoxus` (no site workaround). (a) Add `ui_sdk::collapsible::resolve_collapsible_content_mount(is_open, is_presence_mounted, force_mount, hidden_until_found)` returning `(should_render, hidden_attr)`: omit `hidden` when `force_mount && !hidden_until_found`, keep `hidden="until-found"` precedence when `hidden_until_found == true`, keep `Collapsible::content().hidden == !self.open` intact. (b) Add `CollapsibleRelationships::trigger_id_for_ordinal(ordinal)` (`0 => scope.qualify("trigger")`, `n => scope.qualify("trigger-{n}")`) + `trigger_ordinal_counter: Rc<Cell<usize>>` on `CollapsibleContext` (NOT `CollapsibleRuntime`, preserving L-2 unchanged-rerender guard and `auto_id_test.rs` reactive `CollapsibleRoot.id` assertions). |
| **S1-DEC-02** | Prose typography (`typeset.css`), `scroll-fade`, `step` & `input.css` hygiene | `v4/app/(app)/(typeset)/typeset.css`, `svelte/docs/src/lib/styles/typeset.css` (0 semantic diff), `v4/app/globals.css:279-468`, `shadcn/tailwind.css:98-519` | Port upstream `typeset.css` into `site/assets/typeset.css` (`@import "./typeset.css";` in `site/assets/input.css`) + `.typeset a[data-slot]` reset and retire `.prose-shadcn`. Add `@utility step` (RTL-safe logical properties matching `svelte` & `typeset.css`), `.steps`, `[data-rehype-pretty-code-figure]` / `[data-rehype-pretty-code-title]` / `[data-line-numbers]` / `[data-line]` / `[data-highlighted-line]` CSS, web-only `@utility scroll-fade*` (`crates/registry` Blitz-safe CSS untouched), and `@utility scrollbar-none` alias alongside `no-scrollbar` (Tailwind v4.1.5 lacks v4.3 `scrollbar-none`). Wrap unlayered `[dir="rtl"] .cn-rtl-flip` in `@layer components` and guard `html { scroll-behavior: smooth }` with `@media (prefers-reduced-motion: no-preference)`. |
| **S1-DEC-03** | First-class `DocBlock::CodeBlock`, `DocBlock::CodeTabs`, `DocBlock::StepHeading` & 72-component corpus migration | `v4/content/docs/components/radix/button.mdx:11-51`, `svelte/docs/content/components/button.md:28-48`, `site/build.rs:531-946`, `site/content/components/*.md` (72/73 identical template + `typography.md` doc-only) | Promote fenced code blocks out of `DocBlock::Html` into `DocBlock::CodeBlock` with info-string metadata (`lang`, `title`, `showLineNumbers`, `{1,3-5}`, `collapsible`), per-line `<span data-line>` wrapping, `<figure data-rehype-pretty-code-figure>`, and interactive `CopyButton`. Add `DocBlock::CodeTabs` (`cli` / `manual` persisted in `localStorage`) and `DocBlock::StepHeading` (direct `<h3>` child of `.steps` so `[&>h3]:step` matches; support both `<Step>` and `###` inside `<Steps>`). Migrate all 72 component docs' `## Installation` to `<CodeTabs>` (`Command` / `Manual` + `<Steps>`), fixing `navigation-menu.md`'s `navigation-menu.rs` -> `navigation_menu.rs` typo. Update `expand_clean_markdown` (`public/docs/*.md`) and `docs_data::contains_block` recursion into `CodeTabs`. |
| **S1-DEC-04** | `ComponentPreview` inline `View Code` (no tabs), `CodeBlockCommand` & `CopyButton` | `v4/components/{component-preview-tabs,code-block-command,copy-button}.tsx`, `svelte/docs/src/lib/components/{component-preview-tabs,pm-block,copy-button}.svelte` | Replace legacy 4-tab `ComponentPreview` with `rounded-2xl border` stacked preview (`min-h-72`) + inline `View Code` collapsible drawer using `shadcn-svelte`'s single-DOM CSS clip (`data-code-visible="false"` -> `max-h-28 overflow-hidden` + gradient + centered `View Code` outline `sm` button -> click reveals full code + `CopyButton`, avoiding fragile HTML slice splitting). Render `CodeBlockCommand` as a single terminal card (Terminal icon + command + `CopyButton`, no fake JS `pnpm/npm/yarn/bun` tabs; optional Rust tool tabs e.g. `cargo-binstall | cargo` when multiple commands exist). Implement shared `CopyButton` with `shadcn-svelte` `Tooltip` (`close_on_trigger_click: Some(false)`, `"Copy to Clipboard"` / `"Copied"`, `2000ms` generation-guarded reset, clipboard API + `textarea`/`execCommand` fallback). |
| **S1-DEC-05** | 3-column Docs Shell, `DocsSidebar`, `DocsTableOfContents`, `DocsCopyPage`, `DocPageHeader` & `DocsPager` | `v4/app/(app)/docs/{layout.tsx,[[...slug]]/page.tsx}`, `v4/components/{docs-sidebar,docs-toc,docs-copy-page}.tsx`, `svelte/docs/src/routes/(app)/(layout)/docs/{+layout,[...slug]/+page}.svelte`, `svelte/docs/src/lib/components/{docs-sidebar,docs-toc,docs-copy-page}.svelte` | Use registry `SidebarProvider` (`--sidebar-width: calc(var(--spacing) * 72)`, `lg:grid-cols-[var(--sidebar-width)_minmax(0,1fr)]`, `3xl:fixed:container`), `DocsSidebar` (`SidebarCollapsible::None`, fading hairline divider, top `Sections` group, `PAGES_NEW` blue dot, `sessionStorage["docs-sidebar-scroll"]` scroll restoration), center `max-w-160` (`640px`), and right sticky `DocsTableOfContents` (`xl:flex`, typed `web-sys` `IntersectionObserver` with `rootMargin: "0% 0% -80% 0%"`, no right-rail ad/v0 CTA). `DocPageHeader` renders `h1` + right `.docs-nav` (`DocsCopyPage` + prev/next secondary icon buttons) + muted description; omit `DocsBaseSwitcher` (single `monoxus` base) and omit external `Docs`/`API Reference` badges (matching `v4@4057453`). `DocsCopyPage` split button includes `Copy Page` + desktop `DropdownMenu` (`w-max!`) + mobile `Popover` (`PopoverAnchor {}` with `id: None`) with items: `View as Markdown` (`/docs/{slug}.md`), `Open in ChatGPT`, `Open in Claude` (omitting React-only `v0`/`Scira`). Bottom pager uses compact secondary `sm` buttons (`h-8 gap-1.5 rounded-md border-0 px-3 text-sm shadow-none`), suppressed on `/docs/changelog`. |
| **S1-DEC-06** | `/docs/components` index & `/docs/components.md` synthesis | `v4/components/components-list.tsx`, `v4/content/docs/components/index.mdx`, `v4/lib/llm.ts:41-72`, `svelte/docs/src/lib/components/components-list.svelte` | Render `/docs/components` inside the 3-column docs shell with `DocPageHeader` (`DocsCopyPage` + prev/next), TOC, plain 2–3 column text link grid (`ComponentsList`: `mt-8 grid grid-cols-2 gap-4 md:grid-cols-3 md:gap-x-8 lg:gap-x-16 lg:gap-y-6 xl:gap-x-20`, `text-lg font-medium underline-offset-4 hover:underline md:text-base` + `PAGES_NEW` dot), and bottom pager. Synthesize `public/docs/components.md` + static const in `build.rs` and include `/docs/components` in `prev_next_for_path` (at start of `Components`), keeping `/docs` -> `/docs/installation` redirect intact so existing Worker/route tests remain green. |
| **S1-DEC-07** | `Callout` alignment | `v4/components/callout.tsx:9-36`, `svelte/docs/src/lib/components/callout.svelte:19-36` | Rewrite `site/src/components/callout.rs` on registry `Alert` + `AlertTitle` + `AlertDescription` with `not-typeset mt-6 w-auto rounded-2xl border-surface bg-surface text-surface-foreground md:-mx-1 **:[a]:font-medium **:[a]:underline **:[a]:decoration-current/30 **:[a]:hover:decoration-current **:[code]:border` (monochrome surface style across all variants). |
| **S1-DEC-08** | Registry composition & `monoxus::menu` activation guard | `monoxus/src/menu/components/item.rs:115-155,188-202`, `monoxus/src/foundation/compose.rs:217-220`, `crates/registry/src/ui/{button,tooltip,dropdown_menu,popover}.rs` | Never put utility classes on `TooltipTrigger`, `DropdownMenuTrigger`, or `PopoverTrigger` when composing with `Button` (pass classes directly on `Button` so `tw_merge` resolves conflicts like `inline-flex` vs `hidden sm:flex`). Merge `data-slot="copy-button"` AFTER `TooltipTrigger` attrs. On `DocsCopyPage` `DropdownMenuItem`s, provide explicit `text_value` AND verify both mouse click and keyboard `Enter` open target URLs in live `ego-browser` (if `monoxus::menu::MenuItem`'s `pointerup` unmount or `Enter` `prevent_default` blocks `<a target="_blank">` activation, escalate & fix in `monoxus` rather than shipping broken menu links). |

---

## 2. Bounded Work Slices & Owned Files

### Track P4 — `ui-sdk` + `monoxus` `Collapsible` Remediation (Prerequisite)
**Owned Files**:
- `ui/ui-sdk/src/collapsible/{attrs.rs,relationships.rs,mod.rs,tests.rs}` (or inline unit tests)
- `ui/monoxus/src/collapsible/components/{mod.rs,root.rs,trigger.rs,content.rs}`
- `ui/monoxus/tests/collapsible_test.rs`

**Exact Requirements**:
1. **`ui/ui-sdk/src/collapsible/attrs.rs`** (re-exported via `ui_sdk::collapsible::*`):
   - Add `pub const fn resolve_collapsible_content_mount(is_open: bool, is_presence_mounted: bool, force_mount: bool, hidden_until_found: bool) -> (bool, Option<&'static str>)`:
     - `should_render = is_open || is_presence_mounted || force_mount || hidden_until_found`
     - `hidden_attr`: `None` if `is_open || is_presence_mounted`; else `Some("until-found")` if `hidden_until_found`; else `None` (reached only when `force_mount && !hidden_until_found`).
   - Keep `Collapsible::content().hidden == !self.open` untouched.
2. **`ui/ui-sdk/src/collapsible/relationships.rs`**:
   - Keep `trigger_id(&self) -> &str` unchanged (`scope.qualify("trigger")`).
   - Add `pub fn trigger_id_for_ordinal(&self, ordinal: usize) -> String`: `0 => self.trigger_id.clone()`, `n => self.scope.qualify(&format!("trigger-{n}"))`.
3. **`ui/monoxus/src/collapsible/components/`**:
   - `content.rs`: Use `resolve_collapsible_content_mount(is_open, is_presence_mounted, props.force_mount, props.hidden_until_found)` for `should_render` and `hidden_attr`.
   - `mod.rs` / `root.rs`: Add `pub trigger_ordinal_counter: Rc<Cell<usize>>` + `pub fn allocate_trigger_ordinal(&self) -> usize` on `CollapsibleContext` (NOT on `CollapsibleRuntime`).
   - `trigger.rs`: Claim `let ordinal = use_hook(|| ctx.allocate_trigger_ordinal());` and compute `let trigger_id = props.id.unwrap_or_else(|| runtime.relationships().trigger_id_for_ordinal(ordinal));`.
4. **Tests**:
   - `ui-sdk` unit tests covering all 16 truth-table rows of `resolve_collapsible_content_mount` and `trigger_id_for_ordinal(0..=2)`.
   - `monoxus/tests/collapsible_test.rs`: assert (a) `force_mount: true, hidden_until_found: false` closed renders DOM with `data-state="closed"` and NO `hidden` attribute; (b) `force_mount: true, hidden_until_found: true` closed keeps `hidden="until-found"`; (c) 2 `CollapsibleTrigger`s inside 1 `CollapsibleRoot` emit distinct IDs (`*-trigger` and `*-trigger-1`), both with `aria-controls` pointing to `content_id`, and both update reactively when `CollapsibleRoot.id` changes.

---

### Slice S1.1 — CSS Foundation (`typeset.css`, `input.css`) & `site/Cargo.toml` `web-sys` Features
**Owned Files**:
- `site/Cargo.toml`
- `site/assets/typeset.css` (new — ported 1:1 from `reference/shadcn-ui/apps/v4/app/(app)/(typeset)/typeset.css`)
- `site/assets/input.css`

**Exact Requirements**:
1. **`site/Cargo.toml`**: Add `web-sys` features: `"IntersectionObserver"`, `"IntersectionObserverEntry"`, `"IntersectionObserverInit"`, `"DomRect"`, `"NodeList"`, `"AddEventListenerOptions"`.
2. **`site/assets/typeset.css`**: Exact upstream `.typeset` stylesheet inside `@layer components`.
3. **`site/assets/input.css`**:
   - Import `@import "./typeset.css";` after Tailwind / style imports.
   - Add `.typeset a[data-slot] { font-weight: inherit; text-decoration-line: none; }`.
   - Retire `.prose-shadcn` rules (`523-593`) and legacy `.prose-shadcn pre` hover scrollbars (`623-661`).
   - Add `@utility step` (logical `me-2`, `md:ms-[-50px]`), `.steps` rules (`v4/app/globals.css:303-319`), `@utility scrollbar-none` alias, and web-only `@utility scroll-fade*` + `@property --scroll-fade-*` + `@keyframes scroll-fade-reveal-*` (`shadcn/tailwind.css:98-519`).
   - Add `[data-rehype-pretty-code-figure]`, `[data-rehype-pretty-code-title]`, `[data-line-numbers]`, `[data-line]`, `[data-highlighted-line]`, `[data-highlighted-chars]`, and code ligature disable rules (`v4/app/globals.css:321-467`). Preserve `.hl-{kw,ty,str,cm,fn,mac,num,attr}` color rules for build-time syntax spans.
   - Move unlayered `[dir="rtl"] .cn-rtl-flip` (`664-666`) into `@layer components`; guard `html { scroll-behavior: smooth }` with `@media (prefers-reduced-motion: no-preference)`.

---

### Slice S1.2 — `build.rs` AST Pipeline, `docs_data.rs` & 72-Component Markdown Migration
**Owned Files**:
- `site/build.rs`
- `site/src/docs_data.rs`
- `site/content/components/*.md` (72 component docs migrated to `<CodeTabs>`; `navigation-menu.md` filename typo fixed)

**Exact Requirements**:
1. **`site/build.rs` & `site/src/docs_data.rs`**:
   - Extend `DocBlock`:
     - `CodeBlock { lang: &'static str, title: Option<&'static str>, show_line_numbers: bool, collapsible: bool, raw: &'static str, highlighted: &'static str }`
     - `CodeTabs { tabs: &'static [CodeTab] }` (`CodeTab { value: &'static str, label: &'static str, blocks: &'static [DocBlock] }`)
     - `StepHeading { id: &'static str, html: &'static str }` (emitted for `<Step>...</Step>` and `### ...` inside `<Steps>` so `DocRenderer` renders direct `<h3>` children under `.steps`)
     - Extend `ComponentPreview` (`align`, `hide_code`, `chrome_less_on_mobile`, `caption`), `ComponentSource` (`collapsible` default `true`, `language`), and `Callout` (`title: Option<&'static str>`, `kind`, `html`).
   - Lift fenced code blocks out of `DocBlock::Html` into `DocBlock::CodeBlock`, parsing info-string metadata (`lang`, `title="..."`, `showLineNumbers`, `collapsible`, `{1,3-5}`), wrapping each rendered line in `<span data-line>` (and `data-highlighted-line=""` when matched), while keeping fenced shortcodes (`ignored-in-fence`) raw code.
   - Support multi-line self-closing `<ComponentPreview ... />` / `<ComponentSource ... />`.
   - In `compile_markdown_segment`: emit `id` on `h1`–`h6` (keep TOC to `h2`/`h3`), wrap heading content in `HeadingAnchor` (`<a class="group no-underline" href="#{id}"><span class="underline-offset-4 group-hover:underline">...</span><span aria-hidden="true" class="ml-2 text-muted-foreground opacity-0 group-hover:opacity-100">#</span></a>`), and wrap `<table>...</table>` in `<div class="typeset-scroll no-scrollbar scroll-fade-x *:[table]:w-full">`.
   - In `expand_clean_markdown`: strip `<CodeTabs>`/`<TabsList>`/`<TabsContent>` tags and convert `<Step>...</Step>` to `### ...`.
   - Synthesize `public/docs/components.md` and `pub const COMPONENTS_INDEX_RAW_MD: &str` in `build.rs`.
   - Add `pub const PAGES_NEW: &[&str]` in `docs_data.rs`, update `contains_block` to recurse into `DocBlock::CodeTabs`, and update `prev_next_for_path` to include `/docs/components` at start of `Components` and return `(None, None)` for `/docs/changelog` (also excluding `/docs/changelog` from neighbor stepping).
2. **72 `site/content/components/*.md` files**:
   - Convert `## Installation` `<Steps>` blocks to `<CodeTabs>` (`Command` / `Manual`) + `<Steps><Step>Copy and paste the following code into your project.</Step><ComponentSource ... /></Steps>`.
   - Fix `navigation-menu.md`: `title="src/components/ui/navigation_menu.rs"`.
   - Preserve `button.md` test fixtures (`<Callout type="note">`, duplicate `### Notes`, fenced `<ComponentPreview name="ignored-in-fence" />`).

---

### Slice S1.3 — `CopyButton`, `CodeBlock`, `CodeBlockCommand`, `CodeTabs`, `CodeCollapsibleWrapper`, `ComponentSource`, `ComponentPreview`, `Callout` & `DocRenderer`
**Owned Files**:
- `site/src/components/icons.rs` (language file icons: Rust, TOML, CSS, Terminal/Bash, JSON, Markdown, Check, Copy, ArrowLeft, ArrowRight, ChevronDown, Sparkles/Markdown/Claude/ChatGPT icons)
- `site/src/components/copy_button.rs` (new)
- `site/src/components/code_block.rs` (new — `CodeBlock`, `CodeBlockCommand`, `CodeTabs`, `CodeCollapsibleWrapper`)
- `site/src/components/component_preview.rs` (overhaul to inline `View Code` card)
- `site/src/components/component_source.rs` (overhaul to `<figure data-rehype-pretty-code-figure>` + `CodeCollapsibleWrapper`)
- `site/src/components/callout.rs` (overhaul to registry `Alert` + `not-typeset`)
- `site/src/components/doc_renderer.rs` (render `.typeset` blocks, `CodeBlock`, `CodeTabs`, direct `<h3>` `StepHeading` inside `.steps`, no `.prose-shadcn` wrapper)
- `site/src/components/mod.rs`

**Exact Requirements**:
1. **`CopyButton`** (`copy_button.rs`):
   - `Tooltip { close_on_trigger_click: Some(false) }` + `TooltipTrigger { child: move |attrs| ... }` (no `class` on `TooltipTrigger`) wrapping registry `Button` (`variant: Ghost`, `size: Icon`, `class: cn(["absolute top-3 right-2 z-10 size-7 bg-code hover:opacity-100 focus-visible:opacity-100", extra])`, `attributes: merge_props(attrs, vec![data-slot="copy-button", data-copied])`).
   - `TooltipContent`: `{if copied() { "Copied" } else { "Copy to Clipboard" }}`.
   - Generation-counter guarded `2000ms` reset (via `gloo_timers` or `futures_timer` / `set_timeout` with generation check so rapid clicks don't prematurely reset), clipboard API with hidden `<textarea>` + `execCommand("copy")` fallback.
2. **`CodeBlock` & `CodeBlockCommand`** (`code_block.rs`):
   - Renders `<figure data-rehype-pretty-code-figure="">` with optional `<figcaption data-rehype-pretty-code-title="" data-language="{lang}">` (language icon + title), `<CopyButton value="{raw}" />`, and `<pre data-not-typeset="" class="no-scrollbar min-w-0 overflow-x-auto overflow-y-auto overscroll-x-contain overscroll-y-auto px-4 py-3.5 outline-none has-data-highlighted-line:px-0 has-data-line-numbers:px-0">` -> `<code data-line-numbers={...} dangerous_inner_html="{highlighted}" />`.
   - Single-line bash/CLI commands (`shadcn-dioxus add ...`, `cargo install ...`) render with the terminal header (`Terminal` icon + `bash`/command label + `CopyButton`) matching `CodeBlockCommand` aesthetic without fake JS PM tabs.
   - When `collapsible == true`, wraps `<figure>` in `CodeCollapsibleWrapper`.
3. **`CodeCollapsibleWrapper`** (`code_block.rs`):
   - Uses Track P4 fixed registry `Collapsible` (`open`, `on_open_change`, `class: "group/collapsible relative md:-mx-1"`), top-right `CollapsibleTrigger` (`Button` `ghost` `sm` `h-7 rounded-md px-2 text-muted-foreground` + vertical `Separator`), `CollapsibleContent { force_mount: true, class: "relative mt-6 overflow-hidden data-[state=closed]:max-h-64 data-[state=closed]:[content-visibility:auto] [&>figure]:mt-0 [&>figure]:md:mx-0!" }`, and bottom gradient `CollapsibleTrigger` (`group-data-[state=open]/collapsible:hidden`).
4. **`CodeTabs`** (`code_block.rs`):
   - Persists active tab (`"cli"` | `"manual"`, default `"cli"`) via `localStorage["shadcn-dioxus-install-type"]` (hydration-safe `use_effect` read).
   - Uses registry `Tabs`, `TabsList`, `TabsTrigger`, `TabsContent` with `data-active:*` overrides (NOT `data-[state=active]:*`, per `tw_merge` contract) matching `v4/mdx-components.tsx:292-330`.
5. **`ComponentPreview`** (`component_preview.rs`):
   - Outer `<div data-slot="component-preview" data-not-typeset="" class="group relative mt-4 mb-12 flex flex-col overflow-hidden rounded-2xl border">`.
   - Preview pane: `data-slot="preview"` -> `data-align={align}` `min-h-72 w-full justify-center p-10 ...`.
   - Code pane (`!hide_code`): `data-slot="code"` `data-code-visible={code_visible}` clipping the single rendered `CodeBlock` (`data-[code-visible=false]:**:data-rehype-pretty-code-figure:max-h-28 data-[code-visible=false]:**:data-rehype-pretty-code-figure:overflow-hidden`, `**:data-[slot=copy-button]:right-4 **:data-[slot=copy-button]:hidden data-[code-visible=true]:**:data-[slot=copy-button]:flex`), with collapsed bottom gradient overlay + centered `Button` (`variant: Outline`, `size: Sm`, `"View Code"`).
6. **`ComponentSource`** (`component_source.rs`) & **`Callout`** (`callout.rs`) & **`DocRenderer`** (`doc_renderer.rs`):
   - `ComponentSource` delegates to `CodeBlock` + `CodeCollapsibleWrapper` (`collapsible` default `true`).
   - `Callout` uses registry `Alert` + `AlertTitle` + `AlertDescription` (`not-typeset rounded-2xl border-surface bg-surface`).
   - `DocRenderer` renders directly inside the page's single `.typeset` wrapper without per-block `.prose-shadcn` or extra `Steps` child `<div>`s (`StepHeading` renders as direct `<h3>` child of `.steps`).

---

### Slice S1.4 — 3-Column `DocsLayout`, `DocsSidebar`, `DocsTableOfContents`, `DocsCopyPage`, `DocPageHeader`, `DocsPager`, `DocPage` & `ComponentsIndex`
**Owned Files**:
- `site/src/components/docs_layout.rs`
- `site/src/components/sidebar_nav.rs` (overhaul to `DocsSidebar` on registry `Sidebar*` + `sessionStorage` scroll restoration)
- `site/src/components/docs_toc.rs` (new — `DocsTableOfContents` with typed `web-sys` `IntersectionObserver` scroll-spy)
- `site/src/components/docs_copy_page.rs` (new — split button + desktop `DropdownMenu` + mobile `Popover`)
- `site/src/components/doc_page_header.rs` (overhaul to `v4`/`svelte` header + `.docs-nav` + prev/next icon buttons)
- `site/src/components/mod.rs`
- `site/src/pages/doc_page.rs`
- `site/src/pages/components_index.rs`

**Exact Requirements**:
1. **`DocsLayout`** (`docs_layout.rs`):
   - Outer `div.container-wrapper.flex.flex-1.flex-col.px-2` -> registry `SidebarProvider` (`class: "min-h-min flex-1 items-start px-0 [--top-spacing:0] lg:grid lg:grid-cols-[var(--sidebar-width)_minmax(0,1fr)] lg:[--top-spacing:calc(var(--spacing)*4)] 3xl:fixed:container 3xl:fixed:px-3"`, `style: "--sidebar-width: calc(var(--spacing) * 72);"`).
   - Mounts `DocsSidebar {}` + `<div class="h-full w-full"><Outlet::<Route> /></div>`.
   - `DocsPageShell` (replacing `DocsPageFrame`): `div[data-slot="docs"].flex.scroll-mt-24.items-stretch.pb-8.text-[1.05rem].sm:text-[15px].xl:w-full` with center column (`mx-auto flex w-full max-w-160 min-w-0 flex-1 flex-col gap-6 px-4 py-6 text-foreground md:px-0 lg:py-8`) containing `DocPageHeader`, `div.typeset.w-full.flex-1.pb-16.*:data-[slot=alert]:first:mt-0.sm:pb-0`, bottom `DocsPager` (`hidden h-16 w-full items-center gap-2 px-4 sm:flex sm:px-0`, suppressed on `/docs/changelog`), and right sticky TOC rail (`sticky top-[calc(var(--header-height)+1px)] z-30 ml-auto hidden h-[90svh] w-(--sidebar-width) flex-col gap-4 overflow-hidden overscroll-none pb-8 xl:flex`, `scroll-fade no-scrollbar`).
2. **`DocsSidebar`** (`sidebar_nav.rs`):
   - Registry `Sidebar { collapsible: SidebarCollapsible::None, class: "sticky top-[calc(var(--header-height)+0.6rem)] z-30 hidden h-[calc(100svh-10rem)] overflow-hidden overscroll-none bg-transparent [--sidebar-menu-width:--spacing(56)] lg:flex" }`.
   - Vertical fading hairline divider (`bg-[linear-gradient(to_bottom,transparent_0%,var(--border)_10%,var(--border)_90%,transparent_100%)]`).
   - `SidebarContent` (`data-docs-sidebar-content=""`, `class: "w-(--sidebar-menu-width) scroll-fade no-scrollbar overflow-x-hidden pl-2.5"`).
   - Top `Sections` `SidebarGroup` (`pt-12`) + lower `nav_sections()` groups (using `sidebar_menu_button_variants` + `Link`, `data-active="true"|"false"`, full-width hit overlay, `PAGES_NEW` blue dot).
   - Passive scroll listener + `sessionStorage["docs-sidebar-scroll"]` restoration (with `use_drop` cleanup).
3. **`DocsTableOfContents`** (`docs_toc.rs`):
   - Typed `web-sys` `IntersectionObserver` (`rootMargin: "0% 0% -80% 0%"`) observing all `toc` heading IDs, updating `active_id` signal, disconnecting in `use_drop` / effect cleanup.
   - Renders `"On This Page"` header + `a[data-active][data-depth]` links (`data-[active=true]:font-medium data-[active=true]:text-foreground data-[depth=3]:pl-4 data-[depth=4]:pl-6`).
4. **`DocsCopyPage`** (`docs_copy_page.rs`):
   - `Popover` -> `div.group/buttons.relative.flex.rounded-lg.bg-secondary...` -> `PopoverAnchor {}` (`id: None`) -> `Copy Page` secondary `sm` button -> `DropdownMenu` (desktop `Button` `class: "peer -ml-0.5 hidden sm:flex ..."`, `DropdownMenuContent` `class: "w-max! animate-none! rounded-lg shadow-none"`, 3 items: `View as Markdown`, `Open in ChatGPT`, `Open in Claude` with explicit `text_value`) -> vertical `Separator` -> `PopoverTrigger` (mobile `Button` `class: "peer -ml-0.5 flex sm:hidden ..."`) -> `PopoverContent`.
5. **`DocPage` & `ComponentsIndex`** (`doc_page.rs`, `components_index.rs`):
   - `ComponentsIndex` renders inside `DocsPageShell` with `DocPageHeader` (using `COMPONENTS_INDEX_RAW_MD` for `DocsCopyPage`, `/docs/components.md`), `ComponentsList` 2–3 column text grid (`data-not-typeset=""`), TOC (`New Components` / `All Components` if `PAGES_NEW` non-empty), and `DocsPager`.

---

## 3. Failure-Mode Verification Assertions

1. **Track P4 (`ui-sdk` + `monoxus`)**:
   - `ui/ui-sdk/scripts/verify.sh` (all unit + doctests + `#![no_std]` + WASM + brand-leak): exit 0.
   - `ui/monoxus/scripts/verify.sh`: exit 0, including new `collapsible_test.rs` assertions for `force_mount: true` closed visibility (no `hidden`), `force_mount: true, hidden_until_found: true` (`hidden="until-found"`), and dual `CollapsibleTrigger` distinct reactive IDs.
2. **Site Build & Unit/Worker Tests (`ui/shadcn-dioxus/site`)**:
   - `cargo test --manifest-path site/Cargo.toml --features server`: exit 0 (verifying `CodeTabs` recursion in `contains_block`, `CodeBlock` `[data-line]` emission, `StepHeading`, `COMPONENTS_INDEX_RAW_MD`, `public/docs/components.md`, `prev_next_for_path` including `/docs/components` and suppressing `/docs/changelog`).
   - `cargo check --manifest-path site/Cargo.toml --target wasm32-unknown-unknown --features web`: exit 0, 0 warnings.
   - `node --test worker/*.test.ts` (from `site/`): exit 0.
   - `dx build --web` (or `dx serve --hot-patch` rebuild): exit 0.
3. **Live `ego-browser` Runtime Proofs (`http://127.0.0.1:8085/`)**:
   - **3-column Docs Shell (`/docs/components/button`, `1280×800` & `1680×900`)**:
     - Left sidebar visible (`width: 288px` grid track, fading divider, `Sections` group, active `Button` has `data-active="true"`, scroll persists across doc navigation via `sessionStorage`).
     - Center column bounded (`max-width: 640px`), `.typeset` active (`body` text `text-foreground`, NOT muted), zero `.prose-shadcn` classes in DOM.
     - Right TOC rail visible at `1280px+`; scrolling down to `## Installation` / `## Usage` updates `a[data-active="true"]` via real `IntersectionObserver`.
   - **`ComponentPreview` & `CodeCollapsibleWrapper` & `CodeTabs` (`/docs/components/button`)**:
     - `ComponentPreview` renders preview pane + collapsed code preview (`data-code-visible="false"`, `CopyButton` hidden, `View Code` button visible); clicking `View Code` flips `data-code-visible="true"`, reveals full highlighted `[data-line]` code + `CopyButton` (`Tooltip` `"Copy to Clipboard"` -> click -> `"Copied"` and stays open).
     - `CodeTabs` switches between `Command` (`cli`) and `Manual` (`manual`), persists across page reload via `localStorage`.
     - Inside `Manual` tab: `.steps` renders direct `<h3>` with visible CSS `counter(step)` badge (`::before` content `"1"`), and `ComponentSource` `CodeCollapsibleWrapper` renders visible `max-h-64` closed preview (NO `hidden` attribute on `CollapsibleContent`!), distinct DOM IDs on its two `CollapsibleTrigger`s, and expands/collapses cleanly on click.
   - **`DocsCopyPage` & `DocsPager` (`/docs/components/button`, `/docs/changelog`, `1280×800` & `390×844`)**:
     - Desktop `DropdownMenuContent` width `> 150px` (`w-max!` beats trigger width), keyboard `Enter` + mouse click verified on `View as Markdown` (`/docs/components/button.md`), `Open in ChatGPT`, `Open in Claude`.
     - Mobile (`390×844`): `Popover` trigger opens popover anchored cleanly to split button group; header prev/next icon buttons work.
     - `/docs/changelog`: bottom `DocsPager` suppressed (no prev/next).
   - **`/docs/components` Index**:
     - Renders inside 3-column docs shell with `DocPageHeader`, `DocsCopyPage`, 2–3 column plain text link grid (0 bordered cards), and working `DocsPager`; `GET /docs/components.md` returns 200 Markdown.
4. **Read-Only Conformance Audit**:
   - Dedicated `gemini-4-neon-high` audit worker verifying code, tests, and live proofs against every `S1-DEC-*` and slice requirement (`0 Critical, 0 Major`).
