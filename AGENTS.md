# `shadcn-dioxus` Instructions

## 2-Layer SSoT Boundary

- **`ui-sdk` / `monoxus` (`ui/ui-sdk`, `ui/monoxus`)**: Owns `reference/base-ui` headless primitives, state/ARIA contracts, and extended Base UI feature demos (`monoxus/site`, `monoxus/examples/playground`).
- **`shadcn-core` & Dual Consumers (`crates/core`, `crates/registry`, `../../graphics/graphics-ui-shadcn`)**: Follow `../../AGENTS.md` (`Dual-Host Core SSoT`): keep host-agnostic tokens/themes/variants/slots in `shadcn-core` and check GPU sibling parity (`graphics-ui-shadcn`, no CSS `:has()`) in Plan Ledgers before changing public Props or namespaces.
- **`shadcn-dioxus` (`ui/shadcn-dioxus`)**: Owns 1:1 `reference/shadcn-ui` Base UI (`bases/base/ui`, `content/docs/components/base`, `examples/base`) styling, registry wrappers (`crates/registry/src/ui/*`), and site component pages (`site/src/pages/*`, `site/content/*`).
- **Site Reference Parity Gate (`gui-diff`)**: Before claiming `site/` visual, chart, dark-mode, or motion parity with `https://ui.shadcn.com` or across Web/Native hosts, run `gui-diff compare` (or batch-run component pages via `cargo run -p xtask -- gui-diff` using `site/gui-diff-components.json`) per `../../.agents/skills/gui-diff/SKILL.md` (reference suite seed in `tests/gui-site/`).

## Replace-not-Accumulate

- When migrating or aligning a component page or demo to upstream `shadcn-ui` Base UI, delete obsolete Radix or custom demos rather than keeping parallel duplicates, unless explicitly registered in `xtask audit-docs-parity`'s allowlist.

## CSS & Class Merge Hygiene

- **3-Tier Acyclic `@custom-variant` Order**: Preserve identical 3-tier `data-*` `@custom-variant` ordering across all 3 source CSS files (`site/assets/input.css`, `crates/registry/assets/shadcn.css`, `crates/cli/assets/shadcn.css`) so Tier 1 (Form / Selection / Orientation) precedes Tier 2 (Overlay / Drawer / Toast Resting & Gesture), which precedes Tier 3 (Transition Boundaries & Instant Override: `data-starting-style`, `data-ending-style`, `data-instant`).
- **Named-Marker Preservation**: Always merge classes via `shadcn_dioxus::utils::{cn, cn2, merge_classes}` so Tailwind v4 named markers (`group/<name>`, `peer/<name>`, `@container/<name>`) are shielded from `tw_merge` collisions with unnamed `group` / `peer` / `@container` tokens.
