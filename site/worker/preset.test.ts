// Run with: node --test worker/preset.test.ts
import assert from "node:assert/strict";
import { test } from "node:test";
import {
	CANONICAL_BASE_COLOR_NAMES,
	COMPONENTS_SCHEMA_URL,
	DEFAULT_PRESET_CONFIG,
	REGISTRY_ITEM_SCHEMA_URL,
	SITE_ORIGIN,
	THEME_DEFS,
	buildInitMarkdown,
	buildRegistryBase,
	decodePreset,
	encodePreset,
	findTheme,
	fromBase62,
	isPresetCode,
	isValidPreset,
	parseInitParams,
	parsePresetStyle,
	resolveThemeVars,
	toBase62,
	v1ChartColorForBase,
	type PresetConfig,
} from "./preset.ts";

test("V2 preset test vectors round-trip bit-identically with crates/schema/src/preset.rs", () => {
	for (const code of ["b0", "b4rvdY0k5R", "b4xFeBLg4O", "b4DyUxJfIn"]) {
		assert.equal(isPresetCode(code), true, `expected valid preset code: ${code}`);
		assert.equal(isValidPreset(code), true, `expected decodable preset code: ${code}`);
		const decoded = decodePreset(code);
		assert.ok(decoded !== null, `decode V2 preset ${code}`);
		assert.equal(encodePreset(decoded), code, `bit-identical V2 round-trip for ${code}`);
	}
});

test("default V2 vector b0 matches PresetConfig::default()", () => {
	const b0 = decodePreset("b0");
	assert.deepEqual(b0, DEFAULT_PRESET_CONFIG);
	assert.equal(b0?.style, "nova");
	assert.equal(b0?.baseColor, "neutral");
	assert.equal(b0?.theme, "neutral");
	assert.equal(b0?.chartColor, "neutral");
	assert.equal(b0?.fontHeading, "inherit");
	assert.equal(b0?.iconLibrary, "lucide");
	assert.equal(b0?.font, "inter");
	assert.equal(b0?.radius, "default");
	assert.equal(b0?.menuAccent, "subtle");
	assert.equal(b0?.menuColor, "default");
});

test("V1 preset test vectors decode with chartColor=undefined and fontHeading=inherit", () => {
	for (const code of ["a0", "aurkBCL"]) {
		assert.equal(isPresetCode(code), true, `expected valid V1 preset code: ${code}`);
		const decoded = decodePreset(code);
		assert.ok(decoded !== null, `decode V1 preset ${code}`);
		assert.equal(decoded.chartColor, undefined);
		assert.equal(decoded.fontHeading, "inherit");
	}
	const a0 = decodePreset("a0");
	assert.ok(a0 !== null);
	assert.equal(a0.style, "nova");
	assert.equal(a0.theme, "neutral");
	assert.equal(encodePreset(a0), "b0");
});

test("V1 chart color compatibility map matches crates/schema/src/preset.rs", () => {
	assert.equal(v1ChartColorForBase("neutral"), "blue");
	assert.equal(v1ChartColorForBase("stone"), "lime");
	assert.equal(v1ChartColorForBase("zinc"), "amber");
	assert.equal(v1ChartColorForBase("mauve"), "emerald");
	assert.equal(v1ChartColorForBase("olive"), "violet");
	assert.equal(v1ChartColorForBase("mist"), "rose");
	assert.equal(v1ChartColorForBase("taupe"), "cyan");
	assert.equal(v1ChartColorForBase("blue"), undefined);
});

test("out-of-range bit index b7 falls back to index 0 (default)", () => {
	const fallback = decodePreset("b7");
	assert.ok(fallback !== null);
	assert.equal(fallback.menuColor, "default");
});

test("high-bit (>32-bit) V2 fields round-trip without 32-bit truncation", () => {
	const config: PresetConfig = {
		style: "rhea", // index 7 at bit 34
		baseColor: "taupe", // index 7 at bit 28
		theme: "taupe", // index 24 at bit 22
		chartColor: "taupe", // index 24 at bit 40
		iconLibrary: "remixicon", // index 4 at bit 16
		font: "instrument-serif", // index 25 at bit 10
		fontHeading: "instrument-serif", // index 26 at bit 46
		radius: "large", // index 4 at bit 6
		menuAccent: "bold", // index 1 at bit 3
		menuColor: "inverted-translucent", // index 3 at bit 0
	};
	const encoded = encodePreset(config);
	assert.equal(isPresetCode(encoded), true);
	const decoded = decodePreset(encoded);
	assert.deepEqual(decoded, config);
});

test("invalid preset codes and base62 inputs are rejected", () => {
	assert.equal(isPresetCode(""), false);
	assert.equal(isPresetCode("b"), false);
	assert.equal(isPresetCode("c0"), false);
	assert.equal(isPresetCode("b1234567890"), false);
	assert.equal(decodePreset("c123"), null);
	assert.equal(decodePreset("b!@#"), null);
	assert.equal(fromBase62(""), null);
	assert.equal(fromBase62("!"), null);
	assert.equal(toBase62(0n), "0");
});

test("parsePresetStyle splits base-prefixed styles", () => {
	assert.deepEqual(parsePresetStyle("radix-nova"), { base: "radix", style: "nova" });
	assert.deepEqual(parsePresetStyle("base-vega"), { base: "base", style: "vega" });
	assert.deepEqual(parsePresetStyle("aria-rhea"), { base: "aria", style: "rhea" });
	assert.deepEqual(parsePresetStyle("luma"), { base: undefined, style: "luma" });
	assert.deepEqual(parsePresetStyle(undefined), { base: undefined, style: undefined });
});

test("embedded theme catalog has 7 base colors and 24 OKLCH themes", () => {
	assert.equal(CANONICAL_BASE_COLOR_NAMES.length, 7);
	assert.equal(THEME_DEFS.length, 24);

	for (const baseName of CANONICAL_BASE_COLOR_NAMES) {
		const def = findTheme(baseName);
		assert.ok(def !== undefined, `missing base color ${baseName}`);
		assert.match(def.light.background, /^oklch\(/);
		assert.match(def.dark.background, /^oklch\(/);
		assert.equal(def.light.radius, "0.625rem");
	}

	for (const def of THEME_DEFS) {
		assert.match(def.light.primary, /^oklch\(/);
		assert.match(def.dark.primary, /^oklch\(/);
		assert.match(def.light["chart-1"], /^oklch\(/);
		assert.match(def.dark["chart-1"], /^oklch\(/);
	}

	// gray falls back to neutral
	assert.equal(findTheme("gray")?.name, "neutral");
});

test("resolveThemeVars applies gray fallback, accent overlay, V1 chart map, radius, and bold menuAccent", () => {
	const v1: PresetConfig = {
		...DEFAULT_PRESET_CONFIG,
		baseColor: "gray",
		theme: "blue",
		chartColor: undefined,
		radius: "large",
		menuAccent: "bold",
		font: "geist",
		fontHeading: "space-grotesk",
	};
	const resolved = resolveThemeVars(v1);

	// gray falls back to neutral background
	assert.equal(resolved.light.background, "oklch(1 0 0)");
	assert.equal(resolved.dark.background, "oklch(0.145 0 0)");
	// blue accent overlay
	assert.equal(resolved.light.primary, "oklch(0.488 0.243 264.376)");
	// radius override
	assert.equal(resolved.light.radius, "0.875rem");
	// bold menu accent copies primary -> accent
	assert.equal(resolved.light.accent, resolved.light.primary);
	assert.equal(resolved.light["accent-foreground"], resolved.light["primary-foreground"]);
	assert.equal(resolved.dark.accent, resolved.dark.primary);
	assert.equal(resolved.dark["accent-foreground"], resolved.dark["primary-foreground"]);
	// font & fontHeading
	assert.match(resolved.theme["font-sans"], /'Geist'/);
	assert.match(resolved.theme["font-heading"], /'Space Grotesk'/);
});

test("parseInitParams fails closed on invalid preset or query values", () => {
	const badPreset = parseInitParams(new URLSearchParams("preset=invalid!"));
	assert.equal(badPreset.ok, false);

	const badStyle = parseInitParams(new URLSearchParams("style=nonexistent"));
	assert.equal(badStyle.ok, false);

	const badOnly = parseInitParams(new URLSearchParams("only=unknown"));
	assert.equal(badOnly.ok, false);

	const badRtl = parseInitParams(new URLSearchParams("rtl=yes"));
	assert.equal(badRtl.ok, false);
});

test("buildRegistryBase supports default, only=theme, and only=font", () => {
	const parsed = parseInitParams(
		new URLSearchParams("preset=b0&style=vega&theme=emerald&rtl=true"),
	);
	assert.equal(parsed.ok, true);
	if (!parsed.ok) return;

	const base = buildRegistryBase(parsed.value);
	assert.equal(base.$schema, REGISTRY_ITEM_SCHEMA_URL);
	assert.equal(base.$schema, `${SITE_ORIGIN}/schema/registry-item.json`);
	assert.equal(base.name, "vega");
	assert.equal(base.extends, "none");
	assert.equal(base.type, "registry:base");
	assert.equal(base.config?.style, "vega");
	assert.equal(base.config?.rtl, true);
	assert.deepEqual(base.dependencies, ["monoxus@0.4.2", "tw_merge@0.1"]);
	assert.deepEqual(base.registryDependencies, ["utils"]);
	assert.deepEqual(base.meta, {
		preset: parsed.value.code,
		font: parsed.value.config.font,
		fontHeading: parsed.value.config.fontHeading,
	});
	assert.ok(base.cssVars.light?.primary.startsWith("oklch("));
	assert.ok(base.cssVars.dark?.primary.startsWith("oklch("));
	assert.ok(base.cssVars.theme?.["font-sans"]);

	const themeOnly = buildRegistryBase({ ...parsed.value, only: "theme" });
	assert.equal(themeOnly.type, "registry:theme");
	assert.equal(themeOnly.name, "emerald");
	assert.equal(themeOnly.config, undefined);
	assert.ok(themeOnly.cssVars.light?.primary.startsWith("oklch("));
	assert.ok(themeOnly.cssVars.dark?.primary.startsWith("oklch("));
	assert.equal(themeOnly.cssVars.theme, undefined);

	const fontOnly = buildRegistryBase({ ...parsed.value, only: "font" });
	assert.equal(fontOnly.type, "registry:font");
	assert.equal(fontOnly.name, "font-inter");
	assert.equal(fontOnly.font?.provider, "google");
	assert.equal(fontOnly.font?.family, "Inter");
	assert.ok(fontOnly.cssVars.theme?.["font-sans"]);
	assert.equal(fontOnly.cssVars.light, undefined);
});

test("buildInitMarkdown emits CLI command, axes table, components.json, and :root/.dark CSS vars", () => {
	const parsed = parseInitParams(new URLSearchParams("preset=b4rvdY0k5R"));
	assert.equal(parsed.ok, true);
	if (!parsed.ok) return;

	const md = buildInitMarkdown(parsed.value);
	assert.match(md, /shadcn-dioxus init --preset b4rvdY0k5R/);
	assert.ok(md.includes(`shadcn-dioxus init ${SITE_ORIGIN}/init?preset=b4rvdY0k5R`));
	assert.ok(md.includes(`"$schema": "${COMPONENTS_SCHEMA_URL}"`));
	assert.ok(md.includes('"css": "assets/input.css"'));
	assert.match(md, /\| style \|/);
	assert.match(md, /"style":/);
	assert.match(md, /:root \{/);
	assert.match(md, /\.dark \{/);
	assert.match(md, /--primary: oklch\(/);
});
