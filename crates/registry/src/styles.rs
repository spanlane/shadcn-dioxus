//! Canonical Tailwind v4 + `monoxus v0.2.3` + Blitz v0.3.13 dual-host CSS base.
//!
//! # Blitz v0.3.13 Dual-Host CSS Guardrails
//!
//! [`SHADCN_BASE_CSS`] is designed to render consistently on both Web browsers
//! and Blitz (`spanlane-main-v0.3.13`) native hosts. To preserve dual-host parity,
//! the base stylesheet and downstream component styles follow these guardrails:
//!
//! - **No `@starting-style`**: omitted so enter transitions do not depend on
//!   browser-only starting-style blocks.
//! - **No `animation-timeline: scroll()` or `@property` scroll-fade rules**:
//!   scroll-driven animation timelines are excluded.
//! - **No relative color syntax (`oklch(from currentColor ...)`)**: semantic
//!   tokens use concrete `oklch(...)` values directly.
//! - **No load-bearing `:has()`, `@container`, or `field-sizing`**: layout and
//!   state styling rely on explicit `data-*` attributes emitted by `monoxus`
//!   primitives (guarded with `:not([data-*="false"])` where boolean string
//!   attributes may appear).
//! - **No `backdrop-filter`-only legibility**: overlays and surfaces must remain
//!   legible via solid or alpha-blended background tokens without requiring blur.

/// Canonical Tailwind v4 base stylesheet embedded for CLI `init`, docs, and
/// starter templates.
pub const SHADCN_BASE_CSS: &str = include_str!("../assets/shadcn.css");

#[cfg(test)]
mod tests {
    use super::SHADCN_BASE_CSS;

    #[test]
    fn base_css_declares_required_monoxus_custom_variants() {
        assert!(SHADCN_BASE_CSS.contains("@import \"tailwindcss\";"));
        assert!(SHADCN_BASE_CSS.contains("@custom-variant dark (&:is(.dark *));"));

        for variant in [
            "@custom-variant data-open",
            "@custom-variant data-closed",
            "@custom-variant data-checked",
            "@custom-variant data-unchecked",
            "@custom-variant data-selected",
            "@custom-variant data-highlighted",
            "@custom-variant data-placeholder",
            "@custom-variant data-disabled",
            "@custom-variant data-invalid",
            "@custom-variant data-active",
            "@custom-variant data-empty",
            "@custom-variant data-horizontal",
            "@custom-variant data-vertical",
            "@custom-variant data-starting-style",
            "@custom-variant data-ending-style",
            "@custom-variant data-popup-open",
            "@custom-variant data-nested-drawer-open",
            "@custom-variant data-nested-drawer-swiping",
            "@custom-variant data-snap-points",
            "@custom-variant data-swipe-dismiss",
            "@custom-variant data-expanded",
            "@custom-variant data-limited",
            "@custom-variant data-behind",
            "@custom-variant data-anchor-hidden",
            "@custom-variant data-uncentered",
            "@custom-variant style-vega",
            "@custom-variant style-nova",
            "@custom-variant style-lyra",
            "@custom-variant style-maia",
            "@custom-variant style-mira",
            "@custom-variant style-luma",
            "@custom-variant style-sera",
            "@custom-variant style-rhea",
        ] {
            assert!(
                SHADCN_BASE_CSS.contains(variant),
                "missing custom variant: {variant}"
            );
        }

        for false_guard in [
            ":not([data-open=\"false\"])",
            ":not([data-closed=\"false\"])",
            ":not([data-checked=\"false\"])",
            ":not([data-unchecked=\"false\"])",
            ":not([data-selected=\"false\"])",
            ":not([data-highlighted=\"false\"])",
            ":not([data-placeholder=\"false\"])",
            ":not([data-disabled=\"false\"])",
            ":not([data-invalid=\"false\"])",
            ":not([data-active=\"false\"])",
            ":not([data-empty=\"false\"])",
            ":not([data-starting-style=\"false\"])",
            ":not([data-ending-style=\"false\"])",
            ":not([data-popup-open=\"false\"])",
            ":not([data-nested-drawer-open=\"false\"])",
            ":not([data-nested-drawer-swiping=\"false\"])",
            ":not([data-snap-points=\"false\"])",
            ":not([data-swipe-dismiss=\"false\"])",
            ":not([data-expanded=\"false\"])",
            ":not([data-limited=\"false\"])",
            ":not([data-behind=\"false\"])",
            ":not([data-anchor-hidden=\"false\"])",
            ":not([data-uncentered=\"false\"])",
        ] {
            assert!(
                SHADCN_BASE_CSS.contains(false_guard),
                "missing false-guard selector: {false_guard}"
            );
        }
    }

    #[test]
    fn base_css_contains_canonical_oklch_tokens_and_keyframes() {
        assert!(SHADCN_BASE_CSS.contains(":root {"));
        assert!(SHADCN_BASE_CSS.contains(".dark {"));
        assert!(SHADCN_BASE_CSS.contains("--radius: 0.625rem;"));
        assert!(SHADCN_BASE_CSS.contains("--background: oklch(1 0 0);"));
        assert!(SHADCN_BASE_CSS.contains("--background: oklch(0.145 0 0);"));
        assert!(SHADCN_BASE_CSS.contains("--destructive-foreground:"));
        assert!(SHADCN_BASE_CSS.contains("--color-destructive-foreground:"));
        assert!(SHADCN_BASE_CSS.contains("--radix-accordion-content-height"));
        assert!(SHADCN_BASE_CSS.contains("--monoxus-accordion-content-height"));
        assert!(SHADCN_BASE_CSS.contains("@keyframes caret-blink"));
        assert!(SHADCN_BASE_CSS.contains("@keyframes tw-shimmer"));
        assert!(SHADCN_BASE_CSS.contains("@utility no-scrollbar"));
        assert!(SHADCN_BASE_CSS.contains("@utility shimmer"));
        assert!(SHADCN_BASE_CSS.contains("-webkit-background-clip: text;"));
        assert!(SHADCN_BASE_CSS.contains("[dir=\"rtl\"] .cn-rtl-flip"));
        assert!(SHADCN_BASE_CSS.contains("@layer base"));
    }

    #[test]
    fn base_css_enforces_blitz_dual_host_guardrails() {
        assert!(!SHADCN_BASE_CSS.contains("@starting-style"));
        assert!(!SHADCN_BASE_CSS.contains("animation-timeline: scroll()"));
        assert!(!SHADCN_BASE_CSS.contains("oklch(from currentColor"));
        assert!(!SHADCN_BASE_CSS.contains(":has("));
        assert!(!SHADCN_BASE_CSS.contains("color-mix("));
    }

    #[test]
    fn base_css_contains_blitz_safe_sonner_toast_layer() {
        for expected in [
            "[data-sonner-toaster]",
            "[data-sonner-toaster]:focus,\n  [data-sonner-toaster]:focus-visible {\n    outline: none;\n  }",
            "[data-sonner-toast]",
            "[data-sonner-toast][data-mounted=\"false\"]",
            "[data-sonner-toast][data-mounted=\"true\"]",
            "[data-sonner-toast][data-expanded=\"true\"]::after",
            "height: calc(var(--gap, 14px) + 1px);",
            "scale(var(--scale, 1))",
            "[data-sonner-toast][data-state=\"closed\"][data-front=\"true\"][data-swipe-out=\"false\"]",
            "@keyframes swipe-out-left",
            "@keyframes swipe-out-right",
            "@keyframes swipe-out-up",
            "@keyframes swipe-out-down",
            "[data-rich-colors=\"true\"][data-sonner-toast][data-type=\"success\"]",
            "[data-sonner-toast][data-invert=\"true\"]",
            "[data-sonner-theme=\"dark\"]",
            "[data-sonner-theme=\"light\"]",
            "@media (max-width: 600px)",
            "[dir=\"rtl\"]",
        ] {
            assert!(
                SHADCN_BASE_CSS.contains(expected),
                "missing Sonner CSS rule: {expected}"
            );
        }
    }

    #[test]
    fn all_8_style_sheets_include_checkbox_indeterminate_and_switch_rtl_rules() {
        assert!(
            SHADCN_BASE_CSS.contains("@custom-variant data-indeterminate"),
            "shadcn.css must define @custom-variant data-indeterminate"
        );
        for style_css in [
            include_str!("../styles/style-vega.css"),
            include_str!("../styles/style-nova.css"),
            include_str!("../styles/style-lyra.css"),
            include_str!("../styles/style-maia.css"),
            include_str!("../styles/style-mira.css"),
            include_str!("../styles/style-luma.css"),
            include_str!("../styles/style-sera.css"),
            include_str!("../styles/style-rhea.css"),
        ] {
            assert!(
                style_css.contains("data-indeterminate:bg-primary"),
                "every style-*.css .cn-checkbox must include data-indeterminate:bg-primary"
            );
            assert!(
                style_css.contains("rtl:group-data-[size=default]/switch:data-checked:-translate-x-"),
                "every style-*.css .cn-switch-thumb must include rtl:-translate-x-* for checked state"
            );
        }
    }

    #[test]
    fn registry_sources_emit_expected_cn_hooks() {
        assert!(include_str!("ui/native_select.rs").contains("cn-native-select-wrapper"));
        assert!(include_str!("ui/input_otp.rs").contains("cn-input-otp-input"));
        let pagination = include_str!("ui/pagination.rs");
        for hook in [
            "cn-pagination",
            "cn-pagination-content",
            "cn-pagination-link",
            "cn-pagination-previous-text",
            "cn-pagination-next-text",
        ] {
            assert!(
                pagination.contains(hook),
                "pagination.rs missing hook {hook}"
            );
        }
        let meter = include_str!("ui/meter.rs");
        assert!(meter.contains("cn-meter"));
        assert!(meter.contains("cn-meter-indicator"));
    }

    #[test]
    fn base_css_enforces_three_tier_acyclic_custom_variant_order() {
        let offset = |name: &str| {
            let needle = format!("@custom-variant {name} ");
            SHADCN_BASE_CSS
                .find(&needle)
                .unwrap_or_else(|| panic!("missing custom variant: {needle}"))
        };

        assert!(offset("data-placeholder") < offset("data-invalid"));
        assert!(offset("data-checked") < offset("data-invalid"));
        assert!(offset("data-selected") < offset("data-invalid"));

        assert!(offset("data-nested-drawer-open") < offset("data-nested-drawer-swiping"));
        assert!(offset("data-nested-drawer-swiping") < offset("data-ending-style"));

        assert!(offset("data-swiping") < offset("data-ending-style"));
        assert!(offset("data-ending-style") < offset("data-instant"));

        assert!(offset("data-behind") < offset("data-expanded"));
        assert!(offset("data-expanded") < offset("data-limited"));
        assert!(offset("data-limited") < offset("data-starting-style"));
        assert!(offset("data-starting-style") < offset("data-ending-style"));
        assert!(offset("data-ending-style") < offset("data-instant"));
    }
}
