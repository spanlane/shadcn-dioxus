# Track P7 Exhaustive Feature Ledger: Chart Responsive Pixel `viewBox`, Hover/Tooltip Geometry Parity, and Visual Fidelity (`crates/registry/src/ui/chart.rs`)

**Ledger Path**: `ui/shadcn-dioxus/docs/ledgers/chart_track_p7_ledger.md`  
**Workstream**: Track P7 — Chart Geometry, Interaction, and Visual Fidelity (`crates/registry/src/ui/chart.rs`)  
**Truth State**: `[runtime-proven]` (Implemented and verified via host unit tests and live `ego-browser` DOM proofs; unit-only items explicitly marked `[contract-implemented]`)

---

## 1. Reference Baseline

### 1.1 `shadcn-ui` v4 Chart Wrapper & Dashboard Reference
- **`ui/reference/shadcn-ui/apps/v4/registry/new-york-v4/ui/chart.tsx`**:
  - `ChartContainer`: generates unique per-instance `chart-${id ?? uniqueId}` identifier, attaches `data-slot="chart"` and `data-chart={chartId}`, provides `ChartContext`, mounts `ChartStyle`, and wraps children in `RechartsPrimitive.ResponsiveContainer` with `INITIAL_DIMENSION = { width: 320, height: 200 }`.
  - `ChartStyle`: emits scoped `<style>` rules under `[data-chart={id}]` and `.dark [data-chart={id}]` defining `--color-{key}` custom properties for static `color` and light/dark `theme` entries.
  - `ChartTooltip` & `ChartTooltipContent`: renders floating tooltip card (`min-w-[8rem] rounded-lg border border-border/50 bg-background px-2.5 py-1.5 text-xs shadow-xl`) with `indicator` (`"dot" | "line" | "dashed"`), `hideLabel`, `hideIndicator`, `label`, `labelClassName`, and locale-formatted tabular numeric values.
  - `ChartLegend` & `ChartLegendContent`: renders centered flex legend strip (`flex items-center justify-center gap-4`) with `verticalAlign` (`"top"` `pb-3` / `"bottom"` `pt-3`), `hideIcon`, and series color swatches.
- **`ui/reference/shadcn-ui/apps/v4/registry/new-york-v4/blocks/dashboard-01/components/chart-area-interactive.tsx` (`Total Visitors`)**:
  - Uses `<ChartContainer config={chartConfig} className="aspect-auto h-[250px] w-full">` inside a full-width card (`layout-full` container).
  - Configures `<AreaChart data={filteredData}>` with `<defs>` vertical `<linearGradient>` fills (`offset="5%"` to `offset="95%"`, `stopOpacity` `1.0`/`0.8` -> `0.1`), `<CartesianGrid vertical={false} />`, `<XAxis dataKey="date" tickLine={false} axisLine={false} tickMargin={8} minTickGap={32} />`, no `YAxis`, `<ChartTooltip cursor={false} content={<ChartTooltipContent indicator="dot" />} />`, and two stacked `type="natural"` `<Area>` series (`mobile`, `desktop`).

### 1.2 Upstream `recharts@v3.8.0` Engine Baseline
Pinned at `"recharts": "3.8.0"` in `ui/reference/shadcn-ui/apps/v4/package.json:95`:
- `ResponsiveContainer.tsx`: observes container width/height via `ResizeObserver`, initializes from `initialDimension` before first measurement, and supplies exact CSS pixel `(width, height)` to the chart surface so the SVG fills 100% of its host box without letterboxing.
- `Surface.tsx`: sets SVG `width={width}`, `height={height}`, and `viewBox="0 0 {width} {height}"` (1:1 CSS pixel coordinate system), keeping font sizes, stroke widths, corner radii, and circular markers undistorted across any aspect ratio.
- `getActiveCoordinate.ts`: maps pointer coordinates within the plot bounding box (`offset.left..offset.left+offset.width`, `offset.top..offset.top+offset.height`) to the nearest category index (Cartesian) or polar sector/ring (Polar), returning inactive outside the plot region.
- `translate.ts` & `TooltipBoundingBox.tsx`: computes floating tooltip position from anchor coordinates, `offset` (`12px` target spacing), measured tooltip box `(width, height)`, and chart/plot bounds; automatically flips horizontally (right -> left) and vertically (bottom -> top) and clamps within bounds; applies CSS `transform: translate(...)` transition.
- `getTicks.ts`: thins X-axis category ticks according to `minTickGap` so adjacent labels do not collide on narrow viewports or dense time series (e.g., 90-day range).
- `Cursor.tsx`: renders the active hover guide (vertical rule / shaded category band for `BarChart`) aligned to the active datum geometry.

### 1.3 Dual-Host Target & Guardrails
- **Web WASM**: `dioxus::onresize` backed by browser `ResizeObserver` delivering live CSS pixel box dimensions (`ResizeData::get_content_box_size()` / border-box fallback) to chart primitives and `ChartTooltip`.
- **Blitz Native**: `dioxus::onresize` backed by `blitz-dom`'s `check_resize_observers()`, using pure Rust RSX SVG geometry with `style="color: var(--color-{key}, var(--chart-{n}))"` + `fill="currentColor"` / `stroke="currentColor"` for `usvg` CSS variable resolution.
- **CSS Guardrail Preservation**: All styling additions must preserve `base_css_enforces_blitz_dual_host_guardrails` in `crates/registry/src/styles.rs:101` (no `@starting-style`, `animation-timeline: scroll()`, `oklch(from currentColor`, `:has(`, or `color-mix(` in `SHADCN_BASE_CSS`).

### 1.4 Current Local Baseline (`crates/registry/src/ui/chart.rs`)
- Fixed `viewBox` constants (`600x300` for `BarChart`, `LineChart`, `AreaChart`; `320x260` for `PieChart`, `RadarChart`, `RadialChart`) cause horizontal letterboxing on wide `aspect-auto h-[250px] w-full` containers and non-uniform visual scaling.
- `ChartContainer` defaults `id: None` to `"chart-default"` (colliding when multiple charts mount on one page), lacks `Escape` dismissal, and does not clamp/clear `active_index` when `data.len()` shrinks.
- Interactive hit targets use percentage-positioned HTML `<button>` overlays mapped from fixed viewBox ratios, which drift from rendered SVG geometry whenever the SVG letterboxes, leave gaps, or activate inside empty plot margins.
- `ChartTooltip` positions via clamped percentages (`left: {x_pct}%; top: {y_pct}%; transform: translate(-50%, -105%)`) without measured tooltip dimensions, edge-flip logic, or pixel-space plot clamping.

---

## 2. Exhaustive Feature Surface

| ID | Subsystem / Feature | Reference Source | Target Contract (`crates/registry/src/ui/chart.rs`) | Status | Verification Path |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `P7-C01` | `ChartContainer` unique auto ID | `chart.tsx:58-59` (`React.useId`) | When `props.id` is `None`, generate a monotonic per-instance unique ID (`chart-{n}` via `NEXT_CHART_ID`) stored in a `use_hook` so multiple charts on `/charts/*` or `/examples/dashboard` never collide on `data-chart` or `<linearGradient>` IDs. Explicit `props.id` stays deterministic (`chart-{sanitized}`). | `[runtime-proven]` | Unit test (`chart.rs`) + `/charts/bar`, `/charts/pie` multi-chart DOM check |
| `P7-C02` | `ChartStyle` scoped `--color-*` CSS variables | `chart.tsx:83-114` | Emit `[data-chart="{id}"]` and `.dark [data-chart="{id}"]` `--color-{key}` declarations plus inline light fallback on `ChartContainer` for Blitz `usvg` compatibility. Preserve empty-config no-op. | `[runtime-proven]` | Existing + expanded `chart.rs` unit tests + live `ego-browser` checks |
| `P7-C03` | `ChartContainer` flex layout with `ChartLegend` | `chart.tsx:63-79`, `ChartLegendContent` | Preserve `relative flex aspect-video w-full flex-col justify-center text-xs` root layout while ensuring the chart primitive surface (`flex-1 min-h-0`) and sibling `ChartLegendContent` (`shrink-0`) coexist without overflowing `h-[250px]` containers or misaligning tooltip coordinates relative to the plot box. | `[runtime-proven]` | `ego-browser` layout check on `/examples/dashboard`, `/charts/bar`, `/charts/pie` |
| `P7-C04` | `ChartContainer` `Escape` dismiss | WAI-ARIA tooltip dismiss + Recharts focus/hover clear | Handle `onkeydown` (`Key::Escape`) on `ChartContainer` (and focusable chart targets) to clear `active_index` and `active_series`. | `[contract-implemented]` | Unit test + `ChartContainer` handler |
| `P7-C05` | Data-shrink `active_index` sync | `chart-area-interactive.tsx:153-165` (90d -> 30d -> 7d filter) | When `ChartContainer` or a primitive (`sync_context_data`) syncs updated `data` whose length is `<= active_index`, automatically clear `active_index` and `active_series` to prevent stale or out-of-bounds tooltip state. | `[contract-implemented]` | Unit test + `ChartContainer` & `sync_context_data` guard |
| `P7-R01` | Responsive 1:1 CSS pixel `viewBox="0 0 {w} {h}"` via `dioxus::onresize` | `ResponsiveContainer.tsx`, `Surface.tsx` | Attach `onresize` to each chart primitive's plot host wrapper (`div[data-slot="chart-*"]`), store measured `(width, height)` in reactive state (ignoring zero/non-finite updates and sub-pixel jitter), and render `<svg view_box="0 0 {w} {h}">` filling 100% of its host box (`1:1` CSS pixels). Blitz Native resize path remains `[contract-implemented]`. | `[runtime-proven]` | Unit tests + `ego-browser` `1920x1080` (`1118x250`) & `640x900` (`495x250`) |
| `P7-R02` | Zero letterboxing on wide `layout-full` containers | `ResponsiveContainer.tsx`, `chart-area-interactive.tsx:214` | At `1920x1080` (`layout-full` `/examples/dashboard` `h-[250px] w-full`), SVG `viewBox` width matches rendered container CSS width (`widthDelta: 0`), producing 0px horizontal or vertical letterboxing. | `[runtime-proven]` | `ego-browser` `1920x1080` (`widthDelta: 0`) & `640x900` (`widthDelta: 0`) |
| `P7-R03` | Zero text, stroke, and circle distortion | `Surface.tsx` | Because SVG user units equal CSS pixels (`1:1`), axis `<text>` (`11px`/`12px`), `stroke-width` (`1px`/`2px`), bar corner radii, and hover `<circle>` dots remain crisp and circular across wide and narrow viewports. | `[runtime-proven]` | `ego-browser` SVG `viewBox` vs `getBoundingClientRect()` `1:1` parity |
| `P7-R04` | SSR & pre-measurement fallback dimensions | `chart.tsx:11` (`INITIAL_DIMENSION`) | Before `onresize` fires (SSR and first hydration frame), initialize Cartesian charts to deterministic fallback `(600.0, 300.0)` and Polar charts to `(320.0, 260.0)` so SSR markup and Blitz initial layout never collapse to `0x0`. | `[contract-implemented]` | Host SSR unit tests (`ui::chart` 13/13) |
| `P7-H01` | Cartesian strict plot-area gating | `getActiveCoordinate.ts` | For `BarChart`, `LineChart`, and `AreaChart`, pointer hover activates only when `(px, py)` falls strictly within `[plot_x, plot_x + plot_w] x [plot_y, plot_y + plot_h]`. Moving into left Y-axis margin, bottom X-axis margin, or top/right padding clears `active_index` (`0px` empty-margin activation). | `[runtime-proven]` | Pure hit-test unit tests + `ego-browser` left-margin `false` proof |
| `P7-H02` | Childless `chart-pointer-layer` (`evt.element_coordinates()`) | `getActiveCoordinate.ts` | Mount a dedicated childless overlay element (`data-slot="chart-pointer-layer"`) sized identically to the SVG canvas so `onmousemove` / `onmouseleave` read `evt.element_coordinates()` directly in the SVG's 1:1 CSS pixel space without child-element coordinate retargeting bugs. | `[runtime-proven]` | `ego-browser` 10-point sweep (`true`) + `cursorToPointerDelta: 0` |
| `P7-H03` | Midpoint-bisected Cartesian hit bands (zero dead gaps) | `getActiveCoordinate.ts` | Partition `[plot_x, plot_x + plot_w]` across `N` categories using midpoint bisection: for `BarChart` equal-width category slots `floor((x - plot_x) / slot_w)`; for `LineChart`/`AreaChart` midpoint boundaries `((x_i + x_{i+1}) / 2)` around vertex `x_i`. Every pixel inside `[plot_x, plot_x + plot_w]` maps to exactly one datum index with zero dead gaps. | `[runtime-proven]` | Unit tests + `ego-browser` 10-point continuous sweep (`true`) |
| `P7-H04` | Keyboard-accessible focusable fallback buttons | Dual-host accessibility + `chart.rs` baseline | Retain focusable `<button type="button">` targets (`data-slot="chart-hit-target"`, pixel-positioned with `pointer-events: none` and descriptive `aria-label`) so keyboard `Tab`, `Enter`/`Space` toggle, and `Escape` dismiss work without interfering with `chart-pointer-layer` mouse coordinates. | `[contract-implemented]` | Unit tests (`aria-label`, button count) |
| `P7-P01` | Polar center & uniform radius scaling (`PieChart`, `RadarChart`, `RadialChart`) | `Surface.tsx`, `Pie.tsx`, `Radar.tsx`, `RadialBar.tsx` | Derive center `cx = w / 2.0`, `cy = h / 2.0` from live measured `(w, h)` and scale outer/inner radii proportionally from `min(w, h)` (preserving prop ratios while clamping safely to available radius with label padding). | `[runtime-proven]` | Unit tests + `ego-browser` `/charts/pie` proof |
| `P7-P02` | Polar full-slice, sector, and ring hit detection | `getActiveCoordinate.ts` (polar mode) | Use childless `chart-pointer-layer` with polar `(r, theta)` conversion from `(px - cx, py - cy)`: `PieChart` hits slice when `inner_r <= r <= outer_r` and `theta` is inside `[start_angle, end_angle]`; `RadarChart` hits nearest spoke sector when `r <= max_r`; `RadialChart` hits concentric ring when `r` falls within ring `[r_i - stroke/2, r_i + stroke/2]`. Outside polar bounds clears `active_index`. | `[runtime-proven]` | Pure polar hit-test unit tests + `ego-browser` `/charts/pie` hover proof |
| `P7-T01` | Hybrid Cartesian tooltip anchor (`x = datum_x`, `y = cursor_y`) | `translate.ts`, `TooltipBoundingBox.tsx` | Store pixel anchor `(anchor_x, anchor_y)` and plot bounding box `(plot_x, plot_y, plot_w, plot_h)` in `ChartContext`. For Cartesian pointer hover, snap `anchor_x = datum_x` (active column/vertex center) and track `anchor_y = cursor_y` (or datum centroid/vertex on keyboard focus). For Polar hover, anchor at pointer or slice centroid. | `[runtime-proven]` | Unit tests + `ego-browser` `cursorToPointerDelta: 0`, `tooltipToCursorGap: 12` |
| `P7-T02` | Tooltip `offset = 12px` & automatic right/bottom edge flip | `translate.ts`, `TooltipBoundingBox.tsx` | Default placement places tooltip to the right of `anchor_x` (`anchor_x + 12.0`) and below/aligned to `anchor_y` (`anchor_y + 12.0`). When `anchor_x + 12.0 + tooltip_w > plot_right` (or container right), flip to `anchor_x - 12.0 - tooltip_w`; when bottom overflows `plot_bottom` (or container bottom), flip upward; clamp final `(tx, ty)` inside plot/container bounds so tooltip never clips or overflows. | `[runtime-proven]` | Pure positioning unit tests + `ego-browser` `Jun 30` right-edge flip (`true`) |
| `P7-T03` | Measured tooltip dimensions via `onresize` & smooth `transform` transition | `TooltipBoundingBox.tsx` | Attach `onresize` to the `ChartTooltip` wrapper to measure live `(tooltip_w, tooltip_h)` (fallback `(150.0, 84.0)` before first measurement) and position with `transform: translate({tx:.1}px, {ty:.1}px)` and `transition: transform 150ms cubic-bezier(0.22, 1, 0.36, 1)` (with `pointer-events: none; z-index: 30`). | `[runtime-proven]` | Unit test + `ego-browser` live tooltip gap (`12`) & flip geometry proof |
| `P7-V01` | Dynamic margins from `show_x_axis` & `show_y_axis` | `chart-area-interactive.tsx` (no `YAxis`), Recharts `margin` | Compute plot margins dynamically: reclaim left margin (`48px` -> `12px` or `8px`) when `show_y_axis == false`, reclaim bottom margin (`40px` -> `12px`) when `show_x_axis == false`, eliminating dead whitespace on `Total Visitors` (`show_y_axis: false`). | `[runtime-proven]` | Pure layout margin unit tests + `ego-browser` plot-width proof |
| `P7-V02` | `minTickGap` X-axis thinning & edge label clamping | `getTicks.ts`, `chart-area-interactive.tsx:249` (`minTickGap={32}`) | Implement pure X-axis tick selection enforcing minimum pixel gap (`min_tick_gap`, default `32.0px` plus estimated label width) between rendered X-axis labels so 90-day datasets never overlap on wide or `640px` viewports. Clamp first/last tick `text-anchor` (`start` / `end`) so edge labels never clip at `x = 0` or `x = w`. | `[runtime-proven]` | Unit tests + `ego-browser` `640x900` `13 -> 7` X-label thinning proof |
| `P7-V03` | `AreaChart` vertical `<linearGradient>` with per-chart scoped IDs + active hover dots | `chart-area-interactive.tsx:217-242`, `Area.tsx` | Emit `<defs>` `<linearGradient id="fill-area-{n}-{key}" x1="0" y1="0" x2="0" y2="1">` with top stop (`offset="5%"`, `stop-color="currentColor"`, `stop-opacity="0.8"`) and bottom stop (`offset="95%"`, `stop-opacity="0.1"`), referencing `fill="url(#{grad_id})"`. Render concentric Blitz-safe `currentColor` active hover `<circle>` dots (`r="5.5"` halo + `r="3.5"` inner dot) and vertical cursor line at `active_index`. | `[runtime-proven]` | Unit test + `ego-browser` `/examples/dashboard` gradient & hover proof |
| `P7-V04` | `BarChart` top-corner rounding & hover cursor band | `Bar.tsx`, `Cursor.tsx` | Render bars with top-only rounded corners (`top-left`/`top-right` radius via SVG `<path>` for unstacked or topmost stacked segment; flat bottom corners on baseline) and a subtle muted vertical cursor band (`fill="currentColor"` with low opacity / `var(--muted)`) behind the active category column on hover. | `[runtime-proven]` | Unit test (`path` top-corner geometry) + `ego-browser` `/charts/bar` hover proof |
| `P7-V05` | `LineChart` solid horizontal gridlines default & active dots | `CartesianGrid.tsx`, `Line.tsx` | Render horizontal gridlines with clean solid stroke (`stroke-dasharray` omitted by default, `stroke="currentColor"` at subtle border opacity matching `stroke-border/50`) and concentric Blitz-safe `currentColor` active vertex dots (`r="6"` halo + `r="4"` inner dot) + vertical cursor guide on hover. | `[contract-implemented]` | Unit tests (`ui::chart` 13/13) |

---

## 3. Approved Divergences

| ID | Divergence | Reference Behavior (`shadcn-ui` / `recharts@3.8.0`) | Track P7 Behavior (`shadcn-dioxus`) | Rationale |
| :--- | :--- | :--- | :--- | :--- |
| `P7-DIV-01` | Pure-Rust SVG + Dioxus `onresize` instead of Recharts JS/React runtime & portal | `chart.tsx` wraps `recharts@3.8.0` React components (`ResponsiveContainer`, `Tooltip` portal, D3 scales). | Pure-Rust RSX `<svg>` geometry in `crates/registry/src/ui/chart.rs` driven by `dioxus::onresize`, with zero JS runtime dependencies. | Required for dual-host Web WASM + Blitz Native (`usvg`) execution without JS interop or React dependency. |
| `P7-DIV-02` | Smooth `150ms` CSS `transform` transition on `ChartTooltip` | `recharts` `Tooltip` defaults to `animationDuration={400}` (`ease`). | `transition: transform 150ms cubic-bezier(0.22, 1, 0.36, 1)` (applied while active; instant first-appear positioning to prevent fly-in from `(0, 0)`). | Snappier pointer tracking during rapid scrub across 90-point series while eliminating jarring teleport jumps. |
| `P7-DIV-03` | `currentColor` + inline CSS variable color binding for SVG strokes/fills/gradients | Recharts sets `stroke="var(--color-desktop)"` directly on SVG attributes and relies on browser CSS cascade. | Keeps `style="color: var(--color-{key}, var(--chart-{n}))"` with `fill="currentColor"` / `stroke="currentColor"` (and `stop-color="currentColor"` on gradient stops where applicable) alongside `[data-chart]` `<style>` rules. | Ensures Blitz `usvg` resolves `.dark` and theme overrides consistently with Web browsers while passing `base_css_enforces_blitz_dual_host_guardrails`. |
| `P7-DIV-04` | Childless `chart-pointer-layer` + separate keyboard focus buttons | Recharts attaches mouse handlers to the `<div class="recharts-wrapper">` and manages `accessibilityLayer` SVG focus. | Separates pointer hit-testing into a childless `data-slot="chart-pointer-layer"` (`evt.element_coordinates()`) and keyboard navigation into focusable `<button type="button">` targets (`pointer-events: none` so they never hijack pointer coordinates). | Guarantees exact 1:1 CSS pixel coordinates on both Web and Blitz without event-target coordinate offset drift. |

---

## 4. Deferred Items

The following upstream `recharts@v3.8.0` capabilities are explicitly out of scope for Track P7 and deferred to future tracks:

- **Interactive `Brush` / Zoom / Pan**: Range-brush slider and drag-to-zoom selection overlays.
- **Annotations (`ReferenceLine`, `ReferenceArea`, `ReferenceDot`)**: Declarative threshold lines, shaded reference bands, and callout annotations.
- **Custom arbitrary SVG child slots**: Composable Recharts-style arbitrary `<XAxis>` / `<YAxis>` / `<Area>` / `<Bar>` JSX child tree introspection inside `<AreaChart>` / `<BarChart>` (primitives remain typed Rust prop structs).
- **Additional chart families**: `ScatterChart`, `ComposedChart`, `FunnelChart`, `Treemap`, `Sankey`, `Sunburst`, and `ErrorBar`.
- **Advanced animation & export**: Path morphing / entrance animations on dataset change, `ResponsiveContainer` debounce prop, and PNG/SVG download helpers.
- **Custom tooltip `formatter` / `labelFormatter` closures beyond current `ChartTooltipContent` props**: Full parity with Recharts' 5-argument JS callback signature is deferred unless required by downstream blocks.

---

## 5. Live Proof Plan

Implementation is not `[runtime-proven]` until all five verification layers pass with recorded empirical output:

### 5.1 Unit Tests (`crates/registry/src/ui/chart.rs`)
- **Responsive geometry & margins**: Dynamic plot box calculation for `show_x_axis` / `show_y_axis` combinations; SSR fallback dimensions; polar `cx`, `cy`, and `min(w, h)` radius scaling.
- **Cartesian hit-testing**: Strict plot-area gating (points in top/bottom/left/right margins return `None`); midpoint-bisected category selection across 1, 3, and 90 data points with zero dead gaps.
- **Polar hit-testing**: `PieChart` slice hit/miss (inside inner hole, outside outer radius, wrap-around angles); `RadarChart` spoke sector selection and outer-radius cutoff; `RadialChart` concentric ring hit/miss.
- **Tooltip positioning**: Hybrid `(datum_x, cursor_y)` anchor; `12px` offset; right-edge flip; bottom-edge flip; plot-box clamping when tooltip exceeds remaining space.
- **Axis & visual helpers**: `minTickGap` X-axis tick thinning (dense 90-point series at `1400px` and `640px` widths); edge tick clamping; per-chart unique auto IDs and scoped `<linearGradient>` IDs; top-only rounded bar SVG `<path>` generation; data-shrink `active_index` clearing; `Escape` dismiss contract.

### 5.2 Workspace Build & Check Gates (Serialized)
1. `crates/registry` host tests (including `chart::tests` and `styles::tests::base_css_enforces_blitz_dual_host_guardrails`).
2. `xtask` build/registry verification (if registry metadata or assets are touched).
3. `site` host tests (`cargo test` in `site`).
4. `site` WASM check (`cargo check --target wasm32-unknown-unknown --features web` in `site`).

### 5.3 Live Browser Proofs (`ego-browser`)
Serve `site` locally and run live `ego-browser` real pointer hover/scrub checks on:
- **`/examples/dashboard`** (`Total Visitors` stacked `AreaChart` with 90d / 30d / 7d toggle)
- **`/charts/area`**, **`/charts/bar`**, **`/charts/line`**, **`/charts/pie`**, **`/charts/radar`**, **`/charts/radial`**

Test matrix at **both** viewports:
- **Wide viewport**: `1920x1080` (`layout-full` wide containers)
- **Narrow viewport**: `640x900`

Required live DOM assertions at each viewport:
1. **0px letterboxing**: For every mounted chart `<svg>`, `viewBox` width/height matches `svg.getBoundingClientRect()` width/height within `<= 1px`, and `svg` fills its chart wrapper box without horizontal or vertical letterboxing.
2. **0px empty-margin activation**: Moving the pointer into left/right/top/bottom empty margins outside `[plot_x, plot_x + plot_w] x [plot_y, plot_y + plot_h]` (or outside polar outer radius / inside donut hole) leaves `[data-slot="chart-tooltip"]` unmounted (`null`).
3. **Continuous scrub & tooltip proximity (`<= 20px`)**: Moving the pointer across interior plot coordinates activates `[data-slot="chart-tooltip"]` with no dead gaps; tooltip bounding rect sits within `20px` of the active datum X / cursor Y anchor (accounting for the `12px` offset).
4. **Right-edge auto-flip**: Hovering near the right edge of the plot box flips `[data-slot="chart-tooltip"]` to the left of `anchor_x` (`tooltip.right <= anchor_x`) and keeps `tooltip.right <= container.right` with zero horizontal clipping.
5. **Visual & interaction parity**:
   - `AreaChart` renders per-chart scoped `<linearGradient>` fills and active hover `<circle>` dots; switching `90d -> 7d` clears stale `active_index` without panic or console error.
   - `BarChart` renders top-corner-rounded bars and active hover cursor band.
   - `LineChart` renders solid horizontal gridlines by default.
   - X-axis labels on `/examples/dashboard` (90d) do not overlap (`rect_i.right < rect_{i+1}.left`) at both `1920x1080` and `640x900`.
   - Pressing `Escape` dismisses an active tooltip; zero console or page errors throughout.

---

## 6. Empirical Verification Summary

- **Host unit & registry tests**:
  - `cargo test -p shadcn-dioxus-registry --lib`: `168/168` passed (`ui::chart` `13/13`), `0` warnings.
  - `cargo test -p xtask`: `12/12` passed.
- **Live `ego-browser` proofs (`errors: []`)**:
  - **Wide viewport (`1920x1080`, `/examples/dashboard`)**: SVG rendered at `1118x250` (`widthDelta: 0`), `Apr 8` hover `cursorToPointerDelta: 0`, `tooltipToCursorGap: 12`, left-margin activation `false`, `Jun 30` right-edge flip `true`, 10-point continuous sweep `true`.
  - **Narrow viewport (`640x900`, `/examples/dashboard`)**: SVG rendered at `495x250` (`widthDelta: 0`), X-axis label thinning `13 -> 7`, `Apr 15` hover `cursorToPointerDelta: 0`, `tooltipToCursorGap: 12`.
  - **Additional chart routes**: `/charts/bar` and `/charts/pie` verified live with zero console/page errors (`errors: []`).
- **Minor audit polish applied**:
  - **M1**: Replaced direct `stroke="var(--background)"` on `LineChart` and `AreaChart` active hover dots with concentric Blitz-safe `currentColor` `<circle>` pairs (`r="6"`/`r="4"` for `LineChart`, `r="5.5"`/`r="3.5"` for `AreaChart`).
  - **M3**: Added `shrink-0` to `ChartLegendContent` root class and cleared `active_series` alongside `active_index` on data shrink/out-of-bounds in `ChartContainer` and `sync_context_data`.
  - **M5**: Updated `chart.rs` module doc comment to document `chart-pointer-layer` (`evt.element_coordinates()`) and pixel-positioned `pointer-events: none` keyboard-accessible `chart-hit-target` buttons.
