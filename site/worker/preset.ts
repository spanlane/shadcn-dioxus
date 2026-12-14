/**
 * Bit-exact V1 (40-bit 'a') & V2 (51-bit 'b') Base62 preset codec and
 * `/init` + `/init.md` payload builders for shadcn-dioxus-site Worker.
 *
 * Zero external dependencies. Uses `BigInt` arithmetic so all 51 bits
 * round-trip bit-identically with `crates/schema/src/preset.rs`.
 */

export const BASE62_ALPHABET =
	"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

const U64_MAX = 0xffff_ffff_ffff_ffffn;

export const PRESET_BASES = ["radix", "base", "aria"] as const;
export type PresetBase = (typeof PRESET_BASES)[number];

/** Ordered menu color lookup table (4 entries, 3 bits, offset 0). */
export const MENU_COLORS = [
	"default",
	"inverted",
	"default-translucent",
	"inverted-translucent",
] as const;
export type MenuColor = (typeof MENU_COLORS)[number];

/** Ordered menu accent lookup table (2 entries, 3 bits, offset 3). */
export const MENU_ACCENTS = ["subtle", "bold"] as const;
export type MenuAccent = (typeof MENU_ACCENTS)[number];

/** Ordered radius lookup table (5 entries, 4 bits, offset 6). */
export const RADII = ["default", "none", "small", "medium", "large"] as const;
export type RadiusName = (typeof RADII)[number];

/** Ordered body font lookup table (26 entries, 6 bits, offset 10). */
export const FONTS = [
	"inter",
	"noto-sans",
	"nunito-sans",
	"figtree",
	"roboto",
	"raleway",
	"dm-sans",
	"public-sans",
	"outfit",
	"jetbrains-mono",
	"geist",
	"geist-mono",
	"lora",
	"merriweather",
	"playfair-display",
	"noto-serif",
	"roboto-slab",
	"oxanium",
	"manrope",
	"space-grotesk",
	"montserrat",
	"ibm-plex-sans",
	"source-sans-3",
	"instrument-sans",
	"eb-garamond",
	"instrument-serif",
] as const;
export type FontName = (typeof FONTS)[number];

/** Ordered heading font lookup table (27 entries, 5 bits, offset 46). */
export const FONT_HEADINGS = ["inherit", ...FONTS] as const;
export type FontHeadingName = (typeof FONT_HEADINGS)[number];

/** Ordered icon library lookup table (5 entries, 6 bits, offset 16). */
export const ICON_LIBRARIES = [
	"lucide",
	"hugeicons",
	"tabler",
	"phosphor",
	"remixicon",
] as const;
export type IconLibraryName = (typeof ICON_LIBRARIES)[number];

/** Ordered theme lookup table (25 entries, 6 bits, offset 22). */
export const THEMES = [
	"neutral",
	"stone",
	"zinc",
	"gray",
	"amber",
	"blue",
	"cyan",
	"emerald",
	"fuchsia",
	"green",
	"indigo",
	"lime",
	"orange",
	"pink",
	"purple",
	"red",
	"rose",
	"sky",
	"teal",
	"violet",
	"yellow",
	"mauve",
	"olive",
	"mist",
	"taupe",
] as const;
export type ThemeName = (typeof THEMES)[number];

/** Ordered chart color lookup table (25 entries, 6 bits, offset 40). */
export const CHART_COLORS = THEMES;
export type ChartColorName = ThemeName;

/** Ordered base color lookup table (8 entries, 6 bits, offset 28). */
export const BASE_COLORS = [
	"neutral",
	"stone",
	"zinc",
	"gray",
	"mauve",
	"olive",
	"mist",
	"taupe",
] as const;
export type BaseColorName = (typeof BASE_COLORS)[number];

/** Canonical 7 base color names with OKLCH palettes (`gray` falls back to `neutral`). */
export const CANONICAL_BASE_COLOR_NAMES = [
	"neutral",
	"stone",
	"zinc",
	"mauve",
	"olive",
	"mist",
	"taupe",
] as const;

/** Ordered style lookup table (8 entries, 6 bits, offset 34). */
export const STYLES = [
	"nova",
	"vega",
	"maia",
	"lyra",
	"mira",
	"luma",
	"sera",
	"rhea",
] as const;
export type StyleName = (typeof STYLES)[number];

/** V1 chart color compatibility map for base-color themes. */
export const V1_CHART_COLOR_MAP: Readonly<Record<string, ThemeName>> = {
	neutral: "blue",
	stone: "lime",
	zinc: "amber",
	mauve: "emerald",
	olive: "violet",
	mist: "rose",
	taupe: "cyan",
};

export function v1ChartColorForBase(baseColor: string): ThemeName | undefined {
	return V1_CHART_COLOR_MAP[baseColor];
}

export function isPresetBase(value: string): value is PresetBase {
	return (PRESET_BASES as readonly string[]).includes(value);
}

/**
 * Splits a prefixed preset style such as `"radix-nova"` into
 * `{ base: "radix", style: "nova" }`.
 */
export function parsePresetStyle(style: string | undefined): {
	base: PresetBase | undefined;
	style: string | undefined;
} {
	if (style === undefined) {
		return { base: undefined, style: undefined };
	}
	for (const base of PRESET_BASES) {
		const prefix = `${base}-`;
		if (style.startsWith(prefix)) {
			return { base, style: style.slice(prefix.length) };
		}
	}
	return { base: undefined, style };
}

export interface PresetConfig {
	style: StyleName;
	baseColor: BaseColorName;
	theme: ThemeName;
	chartColor?: ChartColorName;
	iconLibrary: IconLibraryName;
	font: FontName;
	fontHeading: FontHeadingName;
	radius: RadiusName;
	menuAccent: MenuAccent;
	menuColor: MenuColor;
}

export const DEFAULT_PRESET_CONFIG: Readonly<PresetConfig> = {
	style: STYLES[0],
	baseColor: BASE_COLORS[0],
	theme: THEMES[0],
	chartColor: CHART_COLORS[0],
	iconLibrary: ICON_LIBRARIES[0],
	font: FONTS[0],
	fontHeading: FONT_HEADINGS[0],
	radius: RADII[0],
	menuAccent: MENU_ACCENTS[0],
	menuColor: MENU_COLORS[0],
};

function base62Digit(codePoint: number): bigint | null {
	if (codePoint >= 48 && codePoint <= 57) {
		return BigInt(codePoint - 48);
	}
	if (codePoint >= 65 && codePoint <= 90) {
		return BigInt(codePoint - 65 + 10);
	}
	if (codePoint >= 97 && codePoint <= 122) {
		return BigInt(codePoint - 97 + 36);
	}
	return null;
}

/** Encodes a non-negative `bigint` into Base62 (`0-9A-Za-z`). */
export function toBase62(num: bigint): string {
	if (num < 0n) {
		throw new RangeError("toBase62 requires a non-negative bigint");
	}
	if (num === 0n) {
		return "0";
	}
	const chars: string[] = [];
	let current = num;
	while (current > 0n) {
		chars.push(BASE62_ALPHABET[Number(current % 62n)]);
		current /= 62n;
	}
	chars.reverse();
	return chars.join("");
}

/** Decodes a Base62 (`0-9A-Za-z`) string into `bigint` (bounded to `u64::MAX`), or `null`. */
export function fromBase62(input: string): bigint | null {
	if (input.length === 0) {
		return null;
	}
	let result = 0n;
	for (let i = 0; i < input.length; i++) {
		const digit = base62Digit(input.charCodeAt(i));
		if (digit === null) {
			return null;
		}
		result = result * 62n + digit;
		if (result > U64_MAX) {
			return null;
		}
	}
	return result;
}

/** Returns `true` if `value` is a syntactically valid V1 (`a*`) or V2 (`b*`) preset code. */
export function isPresetCode(value: string): boolean {
	if (value.length < 2 || value.length > 10) {
		return false;
	}
	const version = value[0];
	if (version !== "a" && version !== "b") {
		return false;
	}
	for (let i = 1; i < value.length; i++) {
		if (base62Digit(value.charCodeAt(i)) === null) {
			return false;
		}
	}
	return true;
}

/** Returns `true` if `code` decodes into a valid `PresetConfig`. */
export function isValidPreset(code: string): boolean {
	return decodePreset(code) !== null;
}

function lookupIndex(table: readonly string[], value: string): bigint {
	const idx = table.indexOf(value);
	return BigInt(idx === -1 ? 0 : idx);
}

function decodeField<T extends string>(
	bits: bigint,
	offset: bigint,
	width: bigint,
	table: readonly T[],
): T {
	const mask = (1n << width) - 1n;
	const idx = Number((bits >> offset) & mask);
	return idx < table.length ? table[idx] : table[0];
}

/** Encodes a `PresetConfig` into a V2 (`"b"`) 51-bit Base62 preset code. */
export function encodePreset(config: PresetConfig): string {
	let bits = 0n;
	bits |= lookupIndex(MENU_COLORS, config.menuColor) << 0n;
	bits |= lookupIndex(MENU_ACCENTS, config.menuAccent) << 3n;
	bits |= lookupIndex(RADII, config.radius) << 6n;
	bits |= lookupIndex(FONTS, config.font) << 10n;
	bits |= lookupIndex(ICON_LIBRARIES, config.iconLibrary) << 16n;
	bits |= lookupIndex(THEMES, config.theme) << 22n;
	bits |= lookupIndex(BASE_COLORS, config.baseColor) << 28n;
	bits |= lookupIndex(STYLES, config.style) << 34n;
	const chartColor = config.chartColor ?? CHART_COLORS[0];
	bits |= lookupIndex(CHART_COLORS, chartColor) << 40n;
	bits |= lookupIndex(FONT_HEADINGS, config.fontHeading) << 46n;
	return `b${toBase62(bits)}`;
}

/**
 * Decodes a V1 (`"a"`, 40-bit) or V2 (`"b"`, 51-bit) Base62 preset code.
 *
 * Out-of-range bit indices fall back to index `0` of the corresponding lookup table.
 */
export function decodePreset(code: string): PresetConfig | null {
	if (code.length < 2) {
		return null;
	}
	const version = code[0];
	if (version !== "a" && version !== "b") {
		return null;
	}
	const bits = fromBase62(code.slice(1));
	if (bits === null) {
		return null;
	}

	const menuColor = decodeField(bits, 0n, 3n, MENU_COLORS);
	const menuAccent = decodeField(bits, 3n, 3n, MENU_ACCENTS);
	const radius = decodeField(bits, 6n, 4n, RADII);
	const font = decodeField(bits, 10n, 6n, FONTS);
	const iconLibrary = decodeField(bits, 16n, 6n, ICON_LIBRARIES);
	const theme = decodeField(bits, 22n, 6n, THEMES);
	const baseColor = decodeField(bits, 28n, 6n, BASE_COLORS);
	const style = decodeField(bits, 34n, 6n, STYLES);

	if (version === "a") {
		return {
			style,
			baseColor,
			theme,
			iconLibrary,
			font,
			fontHeading: "inherit",
			radius,
			menuAccent,
			menuColor,
		};
	}

	return {
		style,
		baseColor,
		theme,
		chartColor: decodeField(bits, 40n, 6n, CHART_COLORS),
		iconLibrary,
		font,
		fontHeading: decodeField(bits, 46n, 5n, FONT_HEADINGS),
		radius,
		menuAccent,
		menuColor,
	};
}

export interface ThemeDef {
	name: string;
	title: string;
	light: Readonly<Record<string, string>>;
	dark: Readonly<Record<string, string>>;
}

/**
 * Authentic OKLCH light/dark CSS variable maps matching `xtask/src/themes_colors.rs`
 * (7 base colors + 17 accent themes = 24 canonical themes).
 */
export const THEME_DEFS: readonly ThemeDef[] = [
	{
		name: "neutral",
		title: "Neutral",
		light: {
			background: "oklch(1 0 0)",
			foreground: "oklch(0.145 0 0)",
			card: "oklch(1 0 0)",
			"card-foreground": "oklch(0.145 0 0)",
			popover: "oklch(1 0 0)",
			"popover-foreground": "oklch(0.145 0 0)",
			primary: "oklch(0.205 0 0)",
			"primary-foreground": "oklch(0.985 0 0)",
			secondary: "oklch(0.97 0 0)",
			"secondary-foreground": "oklch(0.205 0 0)",
			muted: "oklch(0.97 0 0)",
			"muted-foreground": "oklch(0.556 0 0)",
			accent: "oklch(0.97 0 0)",
			"accent-foreground": "oklch(0.205 0 0)",
			destructive: "oklch(0.577 0.245 27.325)",
			border: "oklch(0.922 0 0)",
			input: "oklch(0.922 0 0)",
			ring: "oklch(0.708 0 0)",
			"chart-1": "oklch(0.87 0 0)",
			"chart-2": "oklch(0.556 0 0)",
			"chart-3": "oklch(0.439 0 0)",
			"chart-4": "oklch(0.371 0 0)",
			"chart-5": "oklch(0.269 0 0)",
			radius: "0.625rem",
			sidebar: "oklch(0.985 0 0)",
			"sidebar-foreground": "oklch(0.145 0 0)",
			"sidebar-primary": "oklch(0.205 0 0)",
			"sidebar-primary-foreground": "oklch(0.985 0 0)",
			"sidebar-accent": "oklch(0.97 0 0)",
			"sidebar-accent-foreground": "oklch(0.205 0 0)",
			"sidebar-border": "oklch(0.922 0 0)",
			"sidebar-ring": "oklch(0.708 0 0)",
		},
		dark: {
			background: "oklch(0.145 0 0)",
			foreground: "oklch(0.985 0 0)",
			card: "oklch(0.205 0 0)",
			"card-foreground": "oklch(0.985 0 0)",
			popover: "oklch(0.205 0 0)",
			"popover-foreground": "oklch(0.985 0 0)",
			primary: "oklch(0.922 0 0)",
			"primary-foreground": "oklch(0.205 0 0)",
			secondary: "oklch(0.269 0 0)",
			"secondary-foreground": "oklch(0.985 0 0)",
			muted: "oklch(0.269 0 0)",
			"muted-foreground": "oklch(0.708 0 0)",
			accent: "oklch(0.269 0 0)",
			"accent-foreground": "oklch(0.985 0 0)",
			destructive: "oklch(0.704 0.191 22.216)",
			border: "oklch(1 0 0 / 10%)",
			input: "oklch(1 0 0 / 15%)",
			ring: "oklch(0.556 0 0)",
			"chart-1": "oklch(0.87 0 0)",
			"chart-2": "oklch(0.556 0 0)",
			"chart-3": "oklch(0.439 0 0)",
			"chart-4": "oklch(0.371 0 0)",
			"chart-5": "oklch(0.269 0 0)",
			sidebar: "oklch(0.205 0 0)",
			"sidebar-foreground": "oklch(0.985 0 0)",
			"sidebar-primary": "oklch(0.488 0.243 264.376)",
			"sidebar-primary-foreground": "oklch(0.985 0 0)",
			"sidebar-accent": "oklch(0.269 0 0)",
			"sidebar-accent-foreground": "oklch(0.985 0 0)",
			"sidebar-border": "oklch(1 0 0 / 10%)",
			"sidebar-ring": "oklch(0.556 0 0)",
		},
	},
	{
		name: "stone",
		title: "Stone",
		light: {
			background: "oklch(1 0 0)",
			foreground: "oklch(0.147 0.004 49.25)",
			card: "oklch(1 0 0)",
			"card-foreground": "oklch(0.147 0.004 49.25)",
			popover: "oklch(1 0 0)",
			"popover-foreground": "oklch(0.147 0.004 49.25)",
			primary: "oklch(0.216 0.006 56.043)",
			"primary-foreground": "oklch(0.985 0.001 106.423)",
			secondary: "oklch(0.97 0.001 106.424)",
			"secondary-foreground": "oklch(0.216 0.006 56.043)",
			muted: "oklch(0.97 0.001 106.424)",
			"muted-foreground": "oklch(0.553 0.013 58.071)",
			accent: "oklch(0.97 0.001 106.424)",
			"accent-foreground": "oklch(0.216 0.006 56.043)",
			destructive: "oklch(0.577 0.245 27.325)",
			border: "oklch(0.923 0.003 48.717)",
			input: "oklch(0.923 0.003 48.717)",
			ring: "oklch(0.709 0.01 56.259)",
			"chart-1": "oklch(0.869 0.005 56.366)",
			"chart-2": "oklch(0.553 0.013 58.071)",
			"chart-3": "oklch(0.444 0.011 73.639)",
			"chart-4": "oklch(0.374 0.01 67.558)",
			"chart-5": "oklch(0.268 0.007 34.298)",
			radius: "0.625rem",
			sidebar: "oklch(0.985 0.001 106.423)",
			"sidebar-foreground": "oklch(0.147 0.004 49.25)",
			"sidebar-primary": "oklch(0.216 0.006 56.043)",
			"sidebar-primary-foreground": "oklch(0.985 0.001 106.423)",
			"sidebar-accent": "oklch(0.97 0.001 106.424)",
			"sidebar-accent-foreground": "oklch(0.216 0.006 56.043)",
			"sidebar-border": "oklch(0.923 0.003 48.717)",
			"sidebar-ring": "oklch(0.709 0.01 56.259)",
		},
		dark: {
			background: "oklch(0.147 0.004 49.25)",
			foreground: "oklch(0.985 0.001 106.423)",
			card: "oklch(0.216 0.006 56.043)",
			"card-foreground": "oklch(0.985 0.001 106.423)",
			popover: "oklch(0.216 0.006 56.043)",
			"popover-foreground": "oklch(0.985 0.001 106.423)",
			primary: "oklch(0.923 0.003 48.717)",
			"primary-foreground": "oklch(0.216 0.006 56.043)",
			secondary: "oklch(0.268 0.007 34.298)",
			"secondary-foreground": "oklch(0.985 0.001 106.423)",
			muted: "oklch(0.268 0.007 34.298)",
			"muted-foreground": "oklch(0.709 0.01 56.259)",
			accent: "oklch(0.268 0.007 34.298)",
			"accent-foreground": "oklch(0.985 0.001 106.423)",
			destructive: "oklch(0.704 0.191 22.216)",
			border: "oklch(1 0 0 / 10%)",
			input: "oklch(1 0 0 / 15%)",
			ring: "oklch(0.553 0.013 58.071)",
			"chart-1": "oklch(0.869 0.005 56.366)",
			"chart-2": "oklch(0.553 0.013 58.071)",
			"chart-3": "oklch(0.444 0.011 73.639)",
			"chart-4": "oklch(0.374 0.01 67.558)",
			"chart-5": "oklch(0.268 0.007 34.298)",
			sidebar: "oklch(0.216 0.006 56.043)",
			"sidebar-foreground": "oklch(0.985 0.001 106.423)",
			"sidebar-primary": "oklch(0.488 0.243 264.376)",
			"sidebar-primary-foreground": "oklch(0.985 0.001 106.423)",
			"sidebar-accent": "oklch(0.268 0.007 34.298)",
			"sidebar-accent-foreground": "oklch(0.985 0.001 106.423)",
			"sidebar-border": "oklch(1 0 0 / 10%)",
			"sidebar-ring": "oklch(0.553 0.013 58.071)",
		},
	},
	{
		name: "zinc",
		title: "Zinc",
		light: {
			background: "oklch(1 0 0)",
			foreground: "oklch(0.141 0.005 285.823)",
			card: "oklch(1 0 0)",
			"card-foreground": "oklch(0.141 0.005 285.823)",
			popover: "oklch(1 0 0)",
			"popover-foreground": "oklch(0.141 0.005 285.823)",
			primary: "oklch(0.21 0.006 285.885)",
			"primary-foreground": "oklch(0.985 0 0)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			muted: "oklch(0.967 0.001 286.375)",
			"muted-foreground": "oklch(0.552 0.016 285.938)",
			accent: "oklch(0.967 0.001 286.375)",
			"accent-foreground": "oklch(0.21 0.006 285.885)",
			destructive: "oklch(0.577 0.245 27.325)",
			border: "oklch(0.92 0.004 286.32)",
			input: "oklch(0.92 0.004 286.32)",
			ring: "oklch(0.705 0.015 286.067)",
			"chart-1": "oklch(0.871 0.006 286.286)",
			"chart-2": "oklch(0.552 0.016 285.938)",
			"chart-3": "oklch(0.442 0.017 285.786)",
			"chart-4": "oklch(0.37 0.013 285.805)",
			"chart-5": "oklch(0.274 0.006 286.033)",
			radius: "0.625rem",
			sidebar: "oklch(0.985 0 0)",
			"sidebar-foreground": "oklch(0.141 0.005 285.823)",
			"sidebar-primary": "oklch(0.21 0.006 285.885)",
			"sidebar-primary-foreground": "oklch(0.985 0 0)",
			"sidebar-accent": "oklch(0.967 0.001 286.375)",
			"sidebar-accent-foreground": "oklch(0.21 0.006 285.885)",
			"sidebar-border": "oklch(0.92 0.004 286.32)",
			"sidebar-ring": "oklch(0.705 0.015 286.067)",
		},
		dark: {
			background: "oklch(0.141 0.005 285.823)",
			foreground: "oklch(0.985 0 0)",
			card: "oklch(0.21 0.006 285.885)",
			"card-foreground": "oklch(0.985 0 0)",
			popover: "oklch(0.21 0.006 285.885)",
			"popover-foreground": "oklch(0.985 0 0)",
			primary: "oklch(0.92 0.004 286.32)",
			"primary-foreground": "oklch(0.21 0.006 285.885)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			muted: "oklch(0.274 0.006 286.033)",
			"muted-foreground": "oklch(0.705 0.015 286.067)",
			accent: "oklch(0.274 0.006 286.033)",
			"accent-foreground": "oklch(0.985 0 0)",
			destructive: "oklch(0.704 0.191 22.216)",
			border: "oklch(1 0 0 / 10%)",
			input: "oklch(1 0 0 / 15%)",
			ring: "oklch(0.552 0.016 285.938)",
			"chart-1": "oklch(0.871 0.006 286.286)",
			"chart-2": "oklch(0.552 0.016 285.938)",
			"chart-3": "oklch(0.442 0.017 285.786)",
			"chart-4": "oklch(0.37 0.013 285.805)",
			"chart-5": "oklch(0.274 0.006 286.033)",
			sidebar: "oklch(0.21 0.006 285.885)",
			"sidebar-foreground": "oklch(0.985 0 0)",
			"sidebar-primary": "oklch(0.488 0.243 264.376)",
			"sidebar-primary-foreground": "oklch(0.985 0 0)",
			"sidebar-accent": "oklch(0.274 0.006 286.033)",
			"sidebar-accent-foreground": "oklch(0.985 0 0)",
			"sidebar-border": "oklch(1 0 0 / 10%)",
			"sidebar-ring": "oklch(0.552 0.016 285.938)",
		},
	},
	{
		name: "mauve",
		title: "Mauve",
		light: {
			background: "oklch(1 0 0)",
			foreground: "oklch(0.145 0.008 326)",
			card: "oklch(1 0 0)",
			"card-foreground": "oklch(0.145 0.008 326)",
			popover: "oklch(1 0 0)",
			"popover-foreground": "oklch(0.145 0.008 326)",
			primary: "oklch(0.212 0.019 322.12)",
			"primary-foreground": "oklch(0.985 0 0)",
			secondary: "oklch(0.96 0.003 325.6)",
			"secondary-foreground": "oklch(0.212 0.019 322.12)",
			muted: "oklch(0.96 0.003 325.6)",
			"muted-foreground": "oklch(0.542 0.034 322.5)",
			accent: "oklch(0.96 0.003 325.6)",
			"accent-foreground": "oklch(0.212 0.019 322.12)",
			destructive: "oklch(0.577 0.245 27.325)",
			border: "oklch(0.922 0.005 325.62)",
			input: "oklch(0.922 0.005 325.62)",
			ring: "oklch(0.711 0.019 323.02)",
			"chart-1": "oklch(0.865 0.012 325.68)",
			"chart-2": "oklch(0.542 0.034 322.5)",
			"chart-3": "oklch(0.435 0.029 321.78)",
			"chart-4": "oklch(0.364 0.029 323.89)",
			"chart-5": "oklch(0.263 0.024 320.12)",
			radius: "0.625rem",
			sidebar: "oklch(0.985 0 0)",
			"sidebar-foreground": "oklch(0.145 0.008 326)",
			"sidebar-primary": "oklch(0.212 0.019 322.12)",
			"sidebar-primary-foreground": "oklch(0.985 0 0)",
			"sidebar-accent": "oklch(0.96 0.003 325.6)",
			"sidebar-accent-foreground": "oklch(0.212 0.019 322.12)",
			"sidebar-border": "oklch(0.922 0.005 325.62)",
			"sidebar-ring": "oklch(0.711 0.019 323.02)",
		},
		dark: {
			background: "oklch(0.145 0.008 326)",
			foreground: "oklch(0.985 0 0)",
			card: "oklch(0.212 0.019 322.12)",
			"card-foreground": "oklch(0.985 0 0)",
			popover: "oklch(0.212 0.019 322.12)",
			"popover-foreground": "oklch(0.985 0 0)",
			primary: "oklch(0.922 0.005 325.62)",
			"primary-foreground": "oklch(0.212 0.019 322.12)",
			secondary: "oklch(0.263 0.024 320.12)",
			"secondary-foreground": "oklch(0.985 0 0)",
			muted: "oklch(0.263 0.024 320.12)",
			"muted-foreground": "oklch(0.711 0.019 323.02)",
			accent: "oklch(0.263 0.024 320.12)",
			"accent-foreground": "oklch(0.985 0 0)",
			destructive: "oklch(0.704 0.191 22.216)",
			border: "oklch(1 0 0 / 10%)",
			input: "oklch(1 0 0 / 15%)",
			ring: "oklch(0.542 0.034 322.5)",
			"chart-1": "oklch(0.865 0.012 325.68)",
			"chart-2": "oklch(0.542 0.034 322.5)",
			"chart-3": "oklch(0.435 0.029 321.78)",
			"chart-4": "oklch(0.364 0.029 323.89)",
			"chart-5": "oklch(0.263 0.024 320.12)",
			sidebar: "oklch(0.212 0.019 322.12)",
			"sidebar-foreground": "oklch(0.985 0 0)",
			"sidebar-primary": "oklch(0.488 0.243 264.376)",
			"sidebar-primary-foreground": "oklch(0.985 0 0)",
			"sidebar-accent": "oklch(0.263 0.024 320.12)",
			"sidebar-accent-foreground": "oklch(0.985 0 0)",
			"sidebar-border": "oklch(1 0 0 / 10%)",
			"sidebar-ring": "oklch(0.542 0.034 322.5)",
		},
	},
	{
		name: "olive",
		title: "Olive",
		light: {
			background: "oklch(1 0 0)",
			foreground: "oklch(0.153 0.006 107.1)",
			card: "oklch(1 0 0)",
			"card-foreground": "oklch(0.153 0.006 107.1)",
			popover: "oklch(1 0 0)",
			"popover-foreground": "oklch(0.153 0.006 107.1)",
			primary: "oklch(0.228 0.013 107.4)",
			"primary-foreground": "oklch(0.988 0.003 106.5)",
			secondary: "oklch(0.966 0.005 106.5)",
			"secondary-foreground": "oklch(0.228 0.013 107.4)",
			muted: "oklch(0.966 0.005 106.5)",
			"muted-foreground": "oklch(0.58 0.031 107.3)",
			accent: "oklch(0.966 0.005 106.5)",
			"accent-foreground": "oklch(0.228 0.013 107.4)",
			destructive: "oklch(0.577 0.245 27.325)",
			border: "oklch(0.93 0.007 106.5)",
			input: "oklch(0.93 0.007 106.5)",
			ring: "oklch(0.737 0.021 106.9)",
			"chart-1": "oklch(0.88 0.011 106.6)",
			"chart-2": "oklch(0.58 0.031 107.3)",
			"chart-3": "oklch(0.466 0.025 107.3)",
			"chart-4": "oklch(0.394 0.023 107.4)",
			"chart-5": "oklch(0.286 0.016 107.4)",
			radius: "0.625rem",
			sidebar: "oklch(0.988 0.003 106.5)",
			"sidebar-foreground": "oklch(0.153 0.006 107.1)",
			"sidebar-primary": "oklch(0.228 0.013 107.4)",
			"sidebar-primary-foreground": "oklch(0.988 0.003 106.5)",
			"sidebar-accent": "oklch(0.966 0.005 106.5)",
			"sidebar-accent-foreground": "oklch(0.228 0.013 107.4)",
			"sidebar-border": "oklch(0.93 0.007 106.5)",
			"sidebar-ring": "oklch(0.737 0.021 106.9)",
		},
		dark: {
			background: "oklch(0.153 0.006 107.1)",
			foreground: "oklch(0.988 0.003 106.5)",
			card: "oklch(0.228 0.013 107.4)",
			"card-foreground": "oklch(0.988 0.003 106.5)",
			popover: "oklch(0.228 0.013 107.4)",
			"popover-foreground": "oklch(0.988 0.003 106.5)",
			primary: "oklch(0.93 0.007 106.5)",
			"primary-foreground": "oklch(0.228 0.013 107.4)",
			secondary: "oklch(0.286 0.016 107.4)",
			"secondary-foreground": "oklch(0.988 0.003 106.5)",
			muted: "oklch(0.286 0.016 107.4)",
			"muted-foreground": "oklch(0.737 0.021 106.9)",
			accent: "oklch(0.286 0.016 107.4)",
			"accent-foreground": "oklch(0.988 0.003 106.5)",
			destructive: "oklch(0.704 0.191 22.216)",
			border: "oklch(1 0 0 / 10%)",
			input: "oklch(1 0 0 / 15%)",
			ring: "oklch(0.58 0.031 107.3)",
			"chart-1": "oklch(0.88 0.011 106.6)",
			"chart-2": "oklch(0.58 0.031 107.3)",
			"chart-3": "oklch(0.466 0.025 107.3)",
			"chart-4": "oklch(0.394 0.023 107.4)",
			"chart-5": "oklch(0.286 0.016 107.4)",
			sidebar: "oklch(0.228 0.013 107.4)",
			"sidebar-foreground": "oklch(0.988 0.003 106.5)",
			"sidebar-primary": "oklch(0.488 0.243 264.376)",
			"sidebar-primary-foreground": "oklch(0.988 0.003 106.5)",
			"sidebar-accent": "oklch(0.286 0.016 107.4)",
			"sidebar-accent-foreground": "oklch(0.988 0.003 106.5)",
			"sidebar-border": "oklch(1 0 0 / 10%)",
			"sidebar-ring": "oklch(0.58 0.031 107.3)",
		},
	},
	{
		name: "mist",
		title: "Mist",
		light: {
			background: "oklch(1 0 0)",
			foreground: "oklch(0.148 0.004 228.8)",
			card: "oklch(1 0 0)",
			"card-foreground": "oklch(0.148 0.004 228.8)",
			popover: "oklch(1 0 0)",
			"popover-foreground": "oklch(0.148 0.004 228.8)",
			primary: "oklch(0.218 0.008 223.9)",
			"primary-foreground": "oklch(0.987 0.002 197.1)",
			secondary: "oklch(0.963 0.002 197.1)",
			"secondary-foreground": "oklch(0.218 0.008 223.9)",
			muted: "oklch(0.963 0.002 197.1)",
			"muted-foreground": "oklch(0.56 0.021 213.5)",
			accent: "oklch(0.963 0.002 197.1)",
			"accent-foreground": "oklch(0.218 0.008 223.9)",
			destructive: "oklch(0.577 0.245 27.325)",
			border: "oklch(0.925 0.005 214.3)",
			input: "oklch(0.925 0.005 214.3)",
			ring: "oklch(0.723 0.014 214.4)",
			"chart-1": "oklch(0.872 0.007 219.6)",
			"chart-2": "oklch(0.56 0.021 213.5)",
			"chart-3": "oklch(0.45 0.017 213.2)",
			"chart-4": "oklch(0.378 0.015 216)",
			"chart-5": "oklch(0.275 0.011 216.9)",
			radius: "0.625rem",
			sidebar: "oklch(0.987 0.002 197.1)",
			"sidebar-foreground": "oklch(0.148 0.004 228.8)",
			"sidebar-primary": "oklch(0.218 0.008 223.9)",
			"sidebar-primary-foreground": "oklch(0.987 0.002 197.1)",
			"sidebar-accent": "oklch(0.963 0.002 197.1)",
			"sidebar-accent-foreground": "oklch(0.218 0.008 223.9)",
			"sidebar-border": "oklch(0.925 0.005 214.3)",
			"sidebar-ring": "oklch(0.723 0.014 214.4)",
		},
		dark: {
			background: "oklch(0.148 0.004 228.8)",
			foreground: "oklch(0.987 0.002 197.1)",
			card: "oklch(0.218 0.008 223.9)",
			"card-foreground": "oklch(0.987 0.002 197.1)",
			popover: "oklch(0.218 0.008 223.9)",
			"popover-foreground": "oklch(0.987 0.002 197.1)",
			primary: "oklch(0.925 0.005 214.3)",
			"primary-foreground": "oklch(0.218 0.008 223.9)",
			secondary: "oklch(0.275 0.011 216.9)",
			"secondary-foreground": "oklch(0.987 0.002 197.1)",
			muted: "oklch(0.275 0.011 216.9)",
			"muted-foreground": "oklch(0.723 0.014 214.4)",
			accent: "oklch(0.275 0.011 216.9)",
			"accent-foreground": "oklch(0.987 0.002 197.1)",
			destructive: "oklch(0.704 0.191 22.216)",
			border: "oklch(1 0 0 / 10%)",
			input: "oklch(1 0 0 / 15%)",
			ring: "oklch(0.56 0.021 213.5)",
			"chart-1": "oklch(0.872 0.007 219.6)",
			"chart-2": "oklch(0.56 0.021 213.5)",
			"chart-3": "oklch(0.45 0.017 213.2)",
			"chart-4": "oklch(0.378 0.015 216)",
			"chart-5": "oklch(0.275 0.011 216.9)",
			sidebar: "oklch(0.218 0.008 223.9)",
			"sidebar-foreground": "oklch(0.987 0.002 197.1)",
			"sidebar-primary": "oklch(0.488 0.243 264.376)",
			"sidebar-primary-foreground": "oklch(0.987 0.002 197.1)",
			"sidebar-accent": "oklch(0.275 0.011 216.9)",
			"sidebar-accent-foreground": "oklch(0.987 0.002 197.1)",
			"sidebar-border": "oklch(1 0 0 / 10%)",
			"sidebar-ring": "oklch(0.56 0.021 213.5)",
		},
	},
	{
		name: "taupe",
		title: "Taupe",
		light: {
			background: "oklch(1 0 0)",
			foreground: "oklch(0.147 0.004 49.3)",
			card: "oklch(1 0 0)",
			"card-foreground": "oklch(0.147 0.004 49.3)",
			popover: "oklch(1 0 0)",
			"popover-foreground": "oklch(0.147 0.004 49.3)",
			primary: "oklch(0.214 0.009 43.1)",
			"primary-foreground": "oklch(0.986 0.002 67.8)",
			secondary: "oklch(0.96 0.002 17.2)",
			"secondary-foreground": "oklch(0.214 0.009 43.1)",
			muted: "oklch(0.96 0.002 17.2)",
			"muted-foreground": "oklch(0.547 0.021 43.1)",
			accent: "oklch(0.96 0.002 17.2)",
			"accent-foreground": "oklch(0.214 0.009 43.1)",
			destructive: "oklch(0.577 0.245 27.325)",
			border: "oklch(0.922 0.005 34.3)",
			input: "oklch(0.922 0.005 34.3)",
			ring: "oklch(0.714 0.014 41.2)",
			"chart-1": "oklch(0.868 0.007 39.5)",
			"chart-2": "oklch(0.547 0.021 43.1)",
			"chart-3": "oklch(0.438 0.017 39.3)",
			"chart-4": "oklch(0.367 0.016 35.7)",
			"chart-5": "oklch(0.268 0.011 36.5)",
			radius: "0.625rem",
			sidebar: "oklch(0.986 0.002 67.8)",
			"sidebar-foreground": "oklch(0.147 0.004 49.3)",
			"sidebar-primary": "oklch(0.214 0.009 43.1)",
			"sidebar-primary-foreground": "oklch(0.986 0.002 67.8)",
			"sidebar-accent": "oklch(0.96 0.002 17.2)",
			"sidebar-accent-foreground": "oklch(0.214 0.009 43.1)",
			"sidebar-border": "oklch(0.922 0.005 34.3)",
			"sidebar-ring": "oklch(0.714 0.014 41.2)",
		},
		dark: {
			background: "oklch(0.147 0.004 49.3)",
			foreground: "oklch(0.986 0.002 67.8)",
			card: "oklch(0.214 0.009 43.1)",
			"card-foreground": "oklch(0.986 0.002 67.8)",
			popover: "oklch(0.214 0.009 43.1)",
			"popover-foreground": "oklch(0.986 0.002 67.8)",
			primary: "oklch(0.922 0.005 34.3)",
			"primary-foreground": "oklch(0.214 0.009 43.1)",
			secondary: "oklch(0.268 0.011 36.5)",
			"secondary-foreground": "oklch(0.986 0.002 67.8)",
			muted: "oklch(0.268 0.011 36.5)",
			"muted-foreground": "oklch(0.714 0.014 41.2)",
			accent: "oklch(0.268 0.011 36.5)",
			"accent-foreground": "oklch(0.986 0.002 67.8)",
			destructive: "oklch(0.704 0.191 22.216)",
			border: "oklch(1 0 0 / 10%)",
			input: "oklch(1 0 0 / 15%)",
			ring: "oklch(0.547 0.021 43.1)",
			"chart-1": "oklch(0.868 0.007 39.5)",
			"chart-2": "oklch(0.547 0.021 43.1)",
			"chart-3": "oklch(0.438 0.017 39.3)",
			"chart-4": "oklch(0.367 0.016 35.7)",
			"chart-5": "oklch(0.268 0.011 36.5)",
			sidebar: "oklch(0.214 0.009 43.1)",
			"sidebar-foreground": "oklch(0.986 0.002 67.8)",
			"sidebar-primary": "oklch(0.488 0.243 264.376)",
			"sidebar-primary-foreground": "oklch(0.986 0.002 67.8)",
			"sidebar-accent": "oklch(0.268 0.011 36.5)",
			"sidebar-accent-foreground": "oklch(0.986 0.002 67.8)",
			"sidebar-border": "oklch(1 0 0 / 10%)",
			"sidebar-ring": "oklch(0.547 0.021 43.1)",
		},
	},
	{
		name: "amber",
		title: "Amber",
		light: {
			primary: "oklch(0.555 0.163 48.998)",
			"primary-foreground": "oklch(0.987 0.022 95.277)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.879 0.169 91.605)",
			"chart-2": "oklch(0.769 0.188 70.08)",
			"chart-3": "oklch(0.666 0.179 58.318)",
			"chart-4": "oklch(0.555 0.163 48.998)",
			"chart-5": "oklch(0.473 0.137 46.201)",
			"sidebar-primary": "oklch(0.666 0.179 58.318)",
			"sidebar-primary-foreground": "oklch(0.987 0.022 95.277)",
		},
		dark: {
			primary: "oklch(0.473 0.137 46.201)",
			"primary-foreground": "oklch(0.987 0.022 95.277)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.879 0.169 91.605)",
			"chart-2": "oklch(0.769 0.188 70.08)",
			"chart-3": "oklch(0.666 0.179 58.318)",
			"chart-4": "oklch(0.555 0.163 48.998)",
			"chart-5": "oklch(0.473 0.137 46.201)",
			"sidebar-primary": "oklch(0.769 0.188 70.08)",
			"sidebar-primary-foreground": "oklch(0.279 0.077 45.635)",
		},
	},
	{
		name: "blue",
		title: "Blue",
		light: {
			primary: "oklch(0.488 0.243 264.376)",
			"primary-foreground": "oklch(0.97 0.014 254.604)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.809 0.105 251.813)",
			"chart-2": "oklch(0.623 0.214 259.815)",
			"chart-3": "oklch(0.546 0.245 262.881)",
			"chart-4": "oklch(0.488 0.243 264.376)",
			"chart-5": "oklch(0.424 0.199 265.638)",
			"sidebar-primary": "oklch(0.546 0.245 262.881)",
			"sidebar-primary-foreground": "oklch(0.97 0.014 254.604)",
		},
		dark: {
			primary: "oklch(0.424 0.199 265.638)",
			"primary-foreground": "oklch(0.97 0.014 254.604)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.809 0.105 251.813)",
			"chart-2": "oklch(0.623 0.214 259.815)",
			"chart-3": "oklch(0.546 0.245 262.881)",
			"chart-4": "oklch(0.488 0.243 264.376)",
			"chart-5": "oklch(0.424 0.199 265.638)",
			"sidebar-primary": "oklch(0.623 0.214 259.815)",
			"sidebar-primary-foreground": "oklch(0.97 0.014 254.604)",
		},
	},
	{
		name: "cyan",
		title: "Cyan",
		light: {
			primary: "oklch(0.52 0.105 223.128)",
			"primary-foreground": "oklch(0.984 0.019 200.873)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.865 0.127 207.078)",
			"chart-2": "oklch(0.715 0.143 215.221)",
			"chart-3": "oklch(0.609 0.126 221.723)",
			"chart-4": "oklch(0.52 0.105 223.128)",
			"chart-5": "oklch(0.45 0.085 224.283)",
			"sidebar-primary": "oklch(0.609 0.126 221.723)",
			"sidebar-primary-foreground": "oklch(0.984 0.019 200.873)",
		},
		dark: {
			primary: "oklch(0.45 0.085 224.283)",
			"primary-foreground": "oklch(0.984 0.019 200.873)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.865 0.127 207.078)",
			"chart-2": "oklch(0.715 0.143 215.221)",
			"chart-3": "oklch(0.609 0.126 221.723)",
			"chart-4": "oklch(0.52 0.105 223.128)",
			"chart-5": "oklch(0.45 0.085 224.283)",
			"sidebar-primary": "oklch(0.715 0.143 215.221)",
			"sidebar-primary-foreground": "oklch(0.302 0.056 229.695)",
		},
	},
	{
		name: "emerald",
		title: "Emerald",
		light: {
			primary: "oklch(0.508 0.118 165.612)",
			"primary-foreground": "oklch(0.979 0.021 166.113)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.845 0.143 164.978)",
			"chart-2": "oklch(0.696 0.17 162.48)",
			"chart-3": "oklch(0.596 0.145 163.225)",
			"chart-4": "oklch(0.508 0.118 165.612)",
			"chart-5": "oklch(0.432 0.095 166.913)",
			"sidebar-primary": "oklch(0.596 0.145 163.225)",
			"sidebar-primary-foreground": "oklch(0.979 0.021 166.113)",
		},
		dark: {
			primary: "oklch(0.432 0.095 166.913)",
			"primary-foreground": "oklch(0.979 0.021 166.113)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.845 0.143 164.978)",
			"chart-2": "oklch(0.696 0.17 162.48)",
			"chart-3": "oklch(0.596 0.145 163.225)",
			"chart-4": "oklch(0.508 0.118 165.612)",
			"chart-5": "oklch(0.432 0.095 166.913)",
			"sidebar-primary": "oklch(0.696 0.17 162.48)",
			"sidebar-primary-foreground": "oklch(0.262 0.051 172.552)",
		},
	},
	{
		name: "fuchsia",
		title: "Fuchsia",
		light: {
			primary: "oklch(0.518 0.253 323.949)",
			"primary-foreground": "oklch(0.977 0.017 320.058)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.833 0.145 321.434)",
			"chart-2": "oklch(0.667 0.295 322.15)",
			"chart-3": "oklch(0.591 0.293 322.896)",
			"chart-4": "oklch(0.518 0.253 323.949)",
			"chart-5": "oklch(0.452 0.211 324.591)",
			"sidebar-primary": "oklch(0.591 0.293 322.896)",
			"sidebar-primary-foreground": "oklch(0.977 0.017 320.058)",
		},
		dark: {
			primary: "oklch(0.452 0.211 324.591)",
			"primary-foreground": "oklch(0.977 0.017 320.058)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.833 0.145 321.434)",
			"chart-2": "oklch(0.667 0.295 322.15)",
			"chart-3": "oklch(0.591 0.293 322.896)",
			"chart-4": "oklch(0.518 0.253 323.949)",
			"chart-5": "oklch(0.452 0.211 324.591)",
			"sidebar-primary": "oklch(0.667 0.295 322.15)",
			"sidebar-primary-foreground": "oklch(0.977 0.017 320.058)",
		},
	},
	{
		name: "green",
		title: "Green",
		light: {
			primary: "oklch(0.527 0.154 150.069)",
			"primary-foreground": "oklch(0.982 0.018 155.826)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.871 0.15 154.449)",
			"chart-2": "oklch(0.723 0.219 149.579)",
			"chart-3": "oklch(0.627 0.194 149.214)",
			"chart-4": "oklch(0.527 0.154 150.069)",
			"chart-5": "oklch(0.448 0.119 151.328)",
			"sidebar-primary": "oklch(0.627 0.194 149.214)",
			"sidebar-primary-foreground": "oklch(0.982 0.018 155.826)",
		},
		dark: {
			primary: "oklch(0.448 0.119 151.328)",
			"primary-foreground": "oklch(0.982 0.018 155.826)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.871 0.15 154.449)",
			"chart-2": "oklch(0.723 0.219 149.579)",
			"chart-3": "oklch(0.627 0.194 149.214)",
			"chart-4": "oklch(0.527 0.154 150.069)",
			"chart-5": "oklch(0.448 0.119 151.328)",
			"sidebar-primary": "oklch(0.723 0.219 149.579)",
			"sidebar-primary-foreground": "oklch(0.982 0.018 155.826)",
		},
	},
	{
		name: "indigo",
		title: "Indigo",
		light: {
			primary: "oklch(0.457 0.24 277.023)",
			"primary-foreground": "oklch(0.962 0.018 272.314)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.785 0.115 274.713)",
			"chart-2": "oklch(0.585 0.233 277.117)",
			"chart-3": "oklch(0.511 0.262 276.966)",
			"chart-4": "oklch(0.457 0.24 277.023)",
			"chart-5": "oklch(0.398 0.195 277.366)",
			"sidebar-primary": "oklch(0.511 0.262 276.966)",
			"sidebar-primary-foreground": "oklch(0.962 0.018 272.314)",
		},
		dark: {
			primary: "oklch(0.398 0.195 277.366)",
			"primary-foreground": "oklch(0.962 0.018 272.314)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.785 0.115 274.713)",
			"chart-2": "oklch(0.585 0.233 277.117)",
			"chart-3": "oklch(0.511 0.262 276.966)",
			"chart-4": "oklch(0.457 0.24 277.023)",
			"chart-5": "oklch(0.398 0.195 277.366)",
			"sidebar-primary": "oklch(0.585 0.233 277.117)",
			"sidebar-primary-foreground": "oklch(0.962 0.018 272.314)",
		},
	},
	{
		name: "lime",
		title: "Lime",
		light: {
			primary: "oklch(0.841 0.238 128.85)",
			"primary-foreground": "oklch(0.405 0.101 131.063)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.897 0.196 126.665)",
			"chart-2": "oklch(0.768 0.233 130.85)",
			"chart-3": "oklch(0.648 0.2 131.684)",
			"chart-4": "oklch(0.532 0.157 131.589)",
			"chart-5": "oklch(0.453 0.124 130.933)",
			"sidebar-primary": "oklch(0.648 0.2 131.684)",
			"sidebar-primary-foreground": "oklch(0.986 0.031 120.757)",
		},
		dark: {
			primary: "oklch(0.768 0.233 130.85)",
			"primary-foreground": "oklch(0.405 0.101 131.063)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.897 0.196 126.665)",
			"chart-2": "oklch(0.768 0.233 130.85)",
			"chart-3": "oklch(0.648 0.2 131.684)",
			"chart-4": "oklch(0.532 0.157 131.589)",
			"chart-5": "oklch(0.453 0.124 130.933)",
			"sidebar-primary": "oklch(0.768 0.233 130.85)",
			"sidebar-primary-foreground": "oklch(0.274 0.072 132.109)",
		},
	},
	{
		name: "orange",
		title: "Orange",
		light: {
			primary: "oklch(0.553 0.195 38.402)",
			"primary-foreground": "oklch(0.98 0.016 73.684)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.837 0.128 66.29)",
			"chart-2": "oklch(0.705 0.213 47.604)",
			"chart-3": "oklch(0.646 0.222 41.116)",
			"chart-4": "oklch(0.553 0.195 38.402)",
			"chart-5": "oklch(0.47 0.157 37.304)",
			"sidebar-primary": "oklch(0.646 0.222 41.116)",
			"sidebar-primary-foreground": "oklch(0.98 0.016 73.684)",
		},
		dark: {
			primary: "oklch(0.47 0.157 37.304)",
			"primary-foreground": "oklch(0.98 0.016 73.684)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.837 0.128 66.29)",
			"chart-2": "oklch(0.705 0.213 47.604)",
			"chart-3": "oklch(0.646 0.222 41.116)",
			"chart-4": "oklch(0.553 0.195 38.402)",
			"chart-5": "oklch(0.47 0.157 37.304)",
			"sidebar-primary": "oklch(0.705 0.213 47.604)",
			"sidebar-primary-foreground": "oklch(0.98 0.016 73.684)",
		},
	},
	{
		name: "pink",
		title: "Pink",
		light: {
			primary: "oklch(0.525 0.223 3.958)",
			"primary-foreground": "oklch(0.971 0.014 343.198)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.823 0.12 346.018)",
			"chart-2": "oklch(0.656 0.241 354.308)",
			"chart-3": "oklch(0.592 0.249 0.584)",
			"chart-4": "oklch(0.525 0.223 3.958)",
			"chart-5": "oklch(0.459 0.187 3.815)",
			"sidebar-primary": "oklch(0.592 0.249 0.584)",
			"sidebar-primary-foreground": "oklch(0.971 0.014 343.198)",
		},
		dark: {
			primary: "oklch(0.459 0.187 3.815)",
			"primary-foreground": "oklch(0.971 0.014 343.198)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.823 0.12 346.018)",
			"chart-2": "oklch(0.656 0.241 354.308)",
			"chart-3": "oklch(0.592 0.249 0.584)",
			"chart-4": "oklch(0.525 0.223 3.958)",
			"chart-5": "oklch(0.459 0.187 3.815)",
			"sidebar-primary": "oklch(0.656 0.241 354.308)",
			"sidebar-primary-foreground": "oklch(0.971 0.014 343.198)",
		},
	},
	{
		name: "purple",
		title: "Purple",
		light: {
			primary: "oklch(0.496 0.265 301.924)",
			"primary-foreground": "oklch(0.977 0.014 308.299)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.827 0.119 306.383)",
			"chart-2": "oklch(0.627 0.265 303.9)",
			"chart-3": "oklch(0.558 0.288 302.321)",
			"chart-4": "oklch(0.496 0.265 301.924)",
			"chart-5": "oklch(0.438 0.218 303.724)",
			"sidebar-primary": "oklch(0.558 0.288 302.321)",
			"sidebar-primary-foreground": "oklch(0.977 0.014 308.299)",
		},
		dark: {
			primary: "oklch(0.438 0.218 303.724)",
			"primary-foreground": "oklch(0.977 0.014 308.299)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.827 0.119 306.383)",
			"chart-2": "oklch(0.627 0.265 303.9)",
			"chart-3": "oklch(0.558 0.288 302.321)",
			"chart-4": "oklch(0.496 0.265 301.924)",
			"chart-5": "oklch(0.438 0.218 303.724)",
			"sidebar-primary": "oklch(0.627 0.265 303.9)",
			"sidebar-primary-foreground": "oklch(0.977 0.014 308.299)",
		},
	},
	{
		name: "red",
		title: "Red",
		light: {
			primary: "oklch(0.505 0.213 27.518)",
			"primary-foreground": "oklch(0.971 0.013 17.38)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.808 0.114 19.571)",
			"chart-2": "oklch(0.637 0.237 25.331)",
			"chart-3": "oklch(0.577 0.245 27.325)",
			"chart-4": "oklch(0.505 0.213 27.518)",
			"chart-5": "oklch(0.444 0.177 26.899)",
			"sidebar-primary": "oklch(0.577 0.245 27.325)",
			"sidebar-primary-foreground": "oklch(0.971 0.013 17.38)",
		},
		dark: {
			primary: "oklch(0.444 0.177 26.899)",
			"primary-foreground": "oklch(0.971 0.013 17.38)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.808 0.114 19.571)",
			"chart-2": "oklch(0.637 0.237 25.331)",
			"chart-3": "oklch(0.577 0.245 27.325)",
			"chart-4": "oklch(0.505 0.213 27.518)",
			"chart-5": "oklch(0.444 0.177 26.899)",
			"sidebar-primary": "oklch(0.637 0.237 25.331)",
			"sidebar-primary-foreground": "oklch(0.971 0.013 17.38)",
		},
	},
	{
		name: "rose",
		title: "Rose",
		light: {
			primary: "oklch(0.514 0.222 16.935)",
			"primary-foreground": "oklch(0.969 0.015 12.422)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.81 0.117 11.638)",
			"chart-2": "oklch(0.645 0.246 16.439)",
			"chart-3": "oklch(0.586 0.253 17.585)",
			"chart-4": "oklch(0.514 0.222 16.935)",
			"chart-5": "oklch(0.455 0.188 13.697)",
			"sidebar-primary": "oklch(0.586 0.253 17.585)",
			"sidebar-primary-foreground": "oklch(0.969 0.015 12.422)",
		},
		dark: {
			primary: "oklch(0.455 0.188 13.697)",
			"primary-foreground": "oklch(0.969 0.015 12.422)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.81 0.117 11.638)",
			"chart-2": "oklch(0.645 0.246 16.439)",
			"chart-3": "oklch(0.586 0.253 17.585)",
			"chart-4": "oklch(0.514 0.222 16.935)",
			"chart-5": "oklch(0.455 0.188 13.697)",
			sidebar: "oklch(0.21 0.006 285.885)",
			"sidebar-primary": "oklch(0.645 0.246 16.439)",
			"sidebar-primary-foreground": "oklch(0.969 0.015 12.422)",
		},
	},
	{
		name: "sky",
		title: "Sky",
		light: {
			primary: "oklch(0.5 0.134 242.749)",
			"primary-foreground": "oklch(0.977 0.013 236.62)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.828 0.111 230.318)",
			"chart-2": "oklch(0.685 0.169 237.323)",
			"chart-3": "oklch(0.588 0.158 241.966)",
			"chart-4": "oklch(0.5 0.134 242.749)",
			"chart-5": "oklch(0.443 0.11 240.79)",
			"sidebar-primary": "oklch(0.588 0.158 241.966)",
			"sidebar-primary-foreground": "oklch(0.977 0.013 236.62)",
		},
		dark: {
			primary: "oklch(0.443 0.11 240.79)",
			"primary-foreground": "oklch(0.977 0.013 236.62)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.828 0.111 230.318)",
			"chart-2": "oklch(0.685 0.169 237.323)",
			"chart-3": "oklch(0.588 0.158 241.966)",
			"chart-4": "oklch(0.5 0.134 242.749)",
			"chart-5": "oklch(0.443 0.11 240.79)",
			"sidebar-primary": "oklch(0.685 0.169 237.323)",
			"sidebar-primary-foreground": "oklch(0.293 0.066 243.157)",
		},
	},
	{
		name: "teal",
		title: "Teal",
		light: {
			primary: "oklch(0.511 0.096 186.391)",
			"primary-foreground": "oklch(0.984 0.014 180.72)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.855 0.138 181.071)",
			"chart-2": "oklch(0.704 0.14 182.503)",
			"chart-3": "oklch(0.6 0.118 184.704)",
			"chart-4": "oklch(0.511 0.096 186.391)",
			"chart-5": "oklch(0.437 0.078 188.216)",
			"sidebar-primary": "oklch(0.6 0.118 184.704)",
			"sidebar-primary-foreground": "oklch(0.984 0.014 180.72)",
		},
		dark: {
			primary: "oklch(0.437 0.078 188.216)",
			"primary-foreground": "oklch(0.984 0.014 180.72)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.855 0.138 181.071)",
			"chart-2": "oklch(0.704 0.14 182.503)",
			"chart-3": "oklch(0.6 0.118 184.704)",
			"chart-4": "oklch(0.511 0.096 186.391)",
			"chart-5": "oklch(0.437 0.078 188.216)",
			"sidebar-primary": "oklch(0.704 0.14 182.503)",
			"sidebar-primary-foreground": "oklch(0.277 0.046 192.524)",
		},
	},
	{
		name: "violet",
		title: "Violet",
		light: {
			primary: "oklch(0.491 0.27 292.581)",
			"primary-foreground": "oklch(0.969 0.016 293.756)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.811 0.111 293.571)",
			"chart-2": "oklch(0.606 0.25 292.717)",
			"chart-3": "oklch(0.541 0.281 293.009)",
			"chart-4": "oklch(0.491 0.27 292.581)",
			"chart-5": "oklch(0.432 0.232 292.759)",
			"sidebar-primary": "oklch(0.541 0.281 293.009)",
			"sidebar-primary-foreground": "oklch(0.969 0.016 293.756)",
		},
		dark: {
			primary: "oklch(0.432 0.232 292.759)",
			"primary-foreground": "oklch(0.969 0.016 293.756)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.811 0.111 293.571)",
			"chart-2": "oklch(0.606 0.25 292.717)",
			"chart-3": "oklch(0.541 0.281 293.009)",
			"chart-4": "oklch(0.491 0.27 292.581)",
			"chart-5": "oklch(0.432 0.232 292.759)",
			"sidebar-primary": "oklch(0.606 0.25 292.717)",
			"sidebar-primary-foreground": "oklch(0.969 0.016 293.756)",
		},
	},
	{
		name: "yellow",
		title: "Yellow",
		light: {
			primary: "oklch(0.852 0.199 91.936)",
			"primary-foreground": "oklch(0.421 0.095 57.708)",
			secondary: "oklch(0.967 0.001 286.375)",
			"secondary-foreground": "oklch(0.21 0.006 285.885)",
			"chart-1": "oklch(0.905 0.182 98.111)",
			"chart-2": "oklch(0.795 0.184 86.047)",
			"chart-3": "oklch(0.681 0.162 75.834)",
			"chart-4": "oklch(0.554 0.135 66.442)",
			"chart-5": "oklch(0.476 0.114 61.907)",
			"sidebar-primary": "oklch(0.681 0.162 75.834)",
			"sidebar-primary-foreground": "oklch(0.987 0.026 102.212)",
		},
		dark: {
			primary: "oklch(0.795 0.184 86.047)",
			"primary-foreground": "oklch(0.421 0.095 57.708)",
			secondary: "oklch(0.274 0.006 286.033)",
			"secondary-foreground": "oklch(0.985 0 0)",
			"chart-1": "oklch(0.905 0.182 98.111)",
			"chart-2": "oklch(0.795 0.184 86.047)",
			"chart-3": "oklch(0.681 0.162 75.834)",
			"chart-4": "oklch(0.554 0.135 66.442)",
			"chart-5": "oklch(0.476 0.114 61.907)",
			"sidebar-primary": "oklch(0.795 0.184 86.047)",
			"sidebar-primary-foreground": "oklch(0.987 0.026 102.212)",
		},
	},
];

const THEMES_BY_NAME: ReadonlyMap<string, ThemeDef> = new Map(
	THEME_DEFS.map((t) => [t.name, t]),
);

export function findTheme(name: string): ThemeDef | undefined {
	const canonical = name === "gray" ? "neutral" : name;
	return THEMES_BY_NAME.get(canonical);
}

interface FontMeta {
	family: string;
	importName: string;
	fallback: "sans-serif" | "serif" | "monospace";
}

const FONT_META: Readonly<Record<FontName, FontMeta>> = {
	inter: { family: "Inter", importName: "Inter", fallback: "sans-serif" },
	"noto-sans": { family: "Noto Sans", importName: "Noto_Sans", fallback: "sans-serif" },
	"nunito-sans": { family: "Nunito Sans", importName: "Nunito_Sans", fallback: "sans-serif" },
	figtree: { family: "Figtree", importName: "Figtree", fallback: "sans-serif" },
	roboto: { family: "Roboto", importName: "Roboto", fallback: "sans-serif" },
	raleway: { family: "Raleway", importName: "Raleway", fallback: "sans-serif" },
	"dm-sans": { family: "DM Sans", importName: "DM_Sans", fallback: "sans-serif" },
	"public-sans": { family: "Public Sans", importName: "Public_Sans", fallback: "sans-serif" },
	outfit: { family: "Outfit", importName: "Outfit", fallback: "sans-serif" },
	"jetbrains-mono": {
		family: "JetBrains Mono",
		importName: "JetBrains_Mono",
		fallback: "monospace",
	},
	geist: { family: "Geist", importName: "Geist", fallback: "sans-serif" },
	"geist-mono": { family: "Geist Mono", importName: "Geist_Mono", fallback: "monospace" },
	lora: { family: "Lora", importName: "Lora", fallback: "serif" },
	merriweather: { family: "Merriweather", importName: "Merriweather", fallback: "serif" },
	"playfair-display": {
		family: "Playfair Display",
		importName: "Playfair_Display",
		fallback: "serif",
	},
	"noto-serif": { family: "Noto Serif", importName: "Noto_Serif", fallback: "serif" },
	"roboto-slab": { family: "Roboto Slab", importName: "Roboto_Slab", fallback: "serif" },
	oxanium: { family: "Oxanium", importName: "Oxanium", fallback: "sans-serif" },
	manrope: { family: "Manrope", importName: "Manrope", fallback: "sans-serif" },
	"space-grotesk": {
		family: "Space Grotesk",
		importName: "Space_Grotesk",
		fallback: "sans-serif",
	},
	montserrat: { family: "Montserrat", importName: "Montserrat", fallback: "sans-serif" },
	"ibm-plex-sans": {
		family: "IBM Plex Sans",
		importName: "IBM_Plex_Sans",
		fallback: "sans-serif",
	},
	"source-sans-3": {
		family: "Source Sans 3",
		importName: "Source_Sans_3",
		fallback: "sans-serif",
	},
	"instrument-sans": {
		family: "Instrument Sans",
		importName: "Instrument_Sans",
		fallback: "sans-serif",
	},
	"eb-garamond": { family: "EB Garamond", importName: "EB_Garamond", fallback: "serif" },
	"instrument-serif": {
		family: "Instrument Serif",
		importName: "Instrument_Serif",
		fallback: "serif",
	},
};

export function fontCssFamily(font: FontName): string {
	const meta = FONT_META[font];
	switch (meta.fallback) {
		case "monospace":
			return `'${meta.family}', ui-monospace, SFMono-Regular, monospace`;
		case "serif":
			return `'${meta.family}', ui-serif, Georgia, serif`;
		default:
			return `'${meta.family}', ui-sans-serif, system-ui, sans-serif`;
	}
}

const RADIUS_VALUES: Readonly<Record<RadiusName, string>> = {
	default: "0.625rem",
	none: "0",
	small: "0.45rem",
	medium: "0.625rem",
	large: "0.875rem",
};

const CHART_VAR_KEYS = ["chart-1", "chart-2", "chart-3", "chart-4", "chart-5"] as const;

export interface ResolvedThemeVars {
	theme: Record<string, string>;
	light: Record<string, string>;
	dark: Record<string, string>;
}

/**
 * Resolves full `theme`, `light`, and `dark` CSS custom property maps for a `PresetConfig`.
 *
 * - `gray` falls back to `neutral` (`DEC-C2-01`).
 * - Accent `theme` overlays `baseColor`.
 * - `chartColor` overlays `chart-1..chart-5` (V1 presets map baseColor via `V1_CHART_COLOR_MAP`).
 * - `radius` sets `light.radius`.
 * - `menuAccent === "bold"` promotes `accent`/`accent-foreground` to `primary`/`primary-foreground`.
 */
export function resolveThemeVars(config: PresetConfig): ResolvedThemeVars {
	const neutral = THEMES_BY_NAME.get("neutral")!;
	const baseDef = findTheme(config.baseColor) ?? neutral;

	const light: Record<string, string> = { ...baseDef.light };
	const dark: Record<string, string> = { ...baseDef.dark };

	const themeDef = findTheme(config.theme);
	if (themeDef && themeDef.name !== baseDef.name) {
		Object.assign(light, themeDef.light);
		Object.assign(dark, themeDef.dark);
	}

	const effectiveChart =
		config.chartColor ??
		v1ChartColorForBase(config.baseColor) ??
		v1ChartColorForBase(baseDef.name) ??
		config.theme;
	const chartDef = findTheme(effectiveChart);
	if (chartDef) {
		for (const key of CHART_VAR_KEYS) {
			if (chartDef.light[key] !== undefined) {
				light[key] = chartDef.light[key];
			}
			if (chartDef.dark[key] !== undefined) {
				dark[key] = chartDef.dark[key];
			}
		}
	}

	light.radius = RADIUS_VALUES[config.radius];

	if (config.menuAccent === "bold") {
		light.accent = light.primary;
		light["accent-foreground"] = light["primary-foreground"];
		dark.accent = dark.primary;
		dark["accent-foreground"] = dark["primary-foreground"];
	}

	const theme: Record<string, string> = {
		"font-sans": fontCssFamily(config.font),
	};
	if (config.fontHeading !== "inherit") {
		theme["font-heading"] = fontCssFamily(config.fontHeading);
	}

	return { theme, light, dark };
}

export type InitOnlyMode = "theme" | "font";

export interface ResolvedInitParams {
	code: string;
	config: PresetConfig;
	rtl: boolean;
	only?: InitOnlyMode;
}

export type ParseInitParamsResult =
	| { ok: true; value: ResolvedInitParams }
	| { ok: false; error: string };

function isMember<T extends string>(table: readonly T[], value: string): value is T {
	return (table as readonly string[]).includes(value);
}

/**
 * Parses and strictly validates `/init` and `/init.md` query parameters.
 * Fails closed on invalid preset codes or unknown/invalid query parameter values.
 */
export function parseInitParams(searchParams: URLSearchParams): ParseInitParamsResult {
	let config: PresetConfig = { ...DEFAULT_PRESET_CONFIG };

	const rawPreset = searchParams.get("preset");
	if (rawPreset !== null && rawPreset !== "") {
		if (!isPresetCode(rawPreset)) {
			return {
				ok: false,
				error: `Invalid preset code "${rawPreset}". Expected a V1 (a*) or V2 (b*) Base62 code.`,
			};
		}
		const decoded = decodePreset(rawPreset);
		if (decoded === null) {
			return {
				ok: false,
				error: `Failed to decode preset code "${rawPreset}".`,
			};
		}
		config = decoded;
	}

	const rawStyle = searchParams.get("style");
	if (rawStyle !== null) {
		const { style: stripped } = parsePresetStyle(rawStyle);
		if (stripped === undefined || !isMember(STYLES, stripped)) {
			return {
				ok: false,
				error: `Invalid style "${rawStyle}". Allowed values: ${STYLES.join(", ")}.`,
			};
		}
		config.style = stripped;
	}

	const rawBaseColor = searchParams.get("baseColor");
	if (rawBaseColor !== null) {
		if (!isMember(BASE_COLORS, rawBaseColor)) {
			return {
				ok: false,
				error: `Invalid baseColor "${rawBaseColor}". Allowed values: ${BASE_COLORS.join(", ")}.`,
			};
		}
		config.baseColor = rawBaseColor;
	}

	const rawTheme = searchParams.get("theme");
	if (rawTheme !== null) {
		if (!isMember(THEMES, rawTheme)) {
			return {
				ok: false,
				error: `Invalid theme "${rawTheme}". Allowed values: ${THEMES.join(", ")}.`,
			};
		}
		config.theme = rawTheme;
	}

	const rawChartColor = searchParams.get("chartColor");
	if (rawChartColor !== null) {
		if (!isMember(CHART_COLORS, rawChartColor)) {
			return {
				ok: false,
				error: `Invalid chartColor "${rawChartColor}". Allowed values: ${CHART_COLORS.join(", ")}.`,
			};
		}
		config.chartColor = rawChartColor;
	}

	const rawRadius = searchParams.get("radius");
	if (rawRadius !== null) {
		if (!isMember(RADII, rawRadius)) {
			return {
				ok: false,
				error: `Invalid radius "${rawRadius}". Allowed values: ${RADII.join(", ")}.`,
			};
		}
		config.radius = rawRadius;
	}

	const rawFont = searchParams.get("font");
	if (rawFont !== null) {
		if (!isMember(FONTS, rawFont)) {
			return {
				ok: false,
				error: `Invalid font "${rawFont}". Allowed values: ${FONTS.join(", ")}.`,
			};
		}
		config.font = rawFont;
	}

	const rawFontHeading = searchParams.get("fontHeading");
	if (rawFontHeading !== null) {
		if (!isMember(FONT_HEADINGS, rawFontHeading)) {
			return {
				ok: false,
				error: `Invalid fontHeading "${rawFontHeading}". Allowed values: ${FONT_HEADINGS.join(", ")}.`,
			};
		}
		config.fontHeading = rawFontHeading;
	}

	const rawMenuColor = searchParams.get("menuColor");
	if (rawMenuColor !== null) {
		if (!isMember(MENU_COLORS, rawMenuColor)) {
			return {
				ok: false,
				error: `Invalid menuColor "${rawMenuColor}". Allowed values: ${MENU_COLORS.join(", ")}.`,
			};
		}
		config.menuColor = rawMenuColor;
	}

	const rawMenuAccent = searchParams.get("menuAccent");
	if (rawMenuAccent !== null) {
		if (!isMember(MENU_ACCENTS, rawMenuAccent)) {
			return {
				ok: false,
				error: `Invalid menuAccent "${rawMenuAccent}". Allowed values: ${MENU_ACCENTS.join(", ")}.`,
			};
		}
		config.menuAccent = rawMenuAccent;
	}

	const rawIconLibrary = searchParams.get("iconLibrary");
	if (rawIconLibrary !== null) {
		if (!isMember(ICON_LIBRARIES, rawIconLibrary)) {
			return {
				ok: false,
				error: `Invalid iconLibrary "${rawIconLibrary}". Allowed values: ${ICON_LIBRARIES.join(", ")}.`,
			};
		}
		config.iconLibrary = rawIconLibrary;
	}

	let rtl = false;
	const rawRtl = searchParams.get("rtl");
	if (rawRtl !== null) {
		if (rawRtl === "true") {
			rtl = true;
		} else if (rawRtl === "false") {
			rtl = false;
		} else {
			return {
				ok: false,
				error: `Invalid rtl "${rawRtl}". Allowed values: true, false.`,
			};
		}
	}

	let only: InitOnlyMode | undefined;
	const rawOnly = searchParams.get("only");
	if (rawOnly !== null) {
		if (rawOnly === "theme" || rawOnly === "font") {
			only = rawOnly;
		} else {
			return {
				ok: false,
				error: `Invalid only "${rawOnly}". Allowed values: theme, font.`,
			};
		}
	}

	return {
		ok: true,
		value: {
			code: encodePreset(config),
			config,
			rtl,
			only,
		},
	};
}

export const SITE_ORIGIN = "https://shadcn-dioxus-site.gocoder7.workers.dev";
export const REGISTRY_ITEM_SCHEMA_URL = `${SITE_ORIGIN}/schema/registry-item.json`;
export const COMPONENTS_SCHEMA_URL = `${SITE_ORIGIN}/schema/components.json`;

export interface RegistryBaseItem {
	$schema: string;
	name: string;
	extends?: string;
	type: "registry:base" | "registry:theme" | "registry:font";
	config?: {
		style: StyleName;
		tailwind: {
			baseColor: BaseColorName;
			cssVariables: boolean;
		};
		iconLibrary: IconLibraryName;
		rtl: boolean;
		menuColor: MenuColor;
		menuAccent: MenuAccent;
	};
	dependencies?: string[];
	registryDependencies?: string[];
	meta?: {
		preset: string;
		font: FontName;
		fontHeading: FontHeadingName;
	};
	font?: {
		family: string;
		provider: "google";
		import: string;
		variable: string;
		subsets: string[];
	};
	cssVars: {
		theme?: Record<string, string>;
		light?: Record<string, string>;
		dark?: Record<string, string>;
	};
}

/**
 * Builds the `RegistryItem` JSON payload for `GET /init`.
 * Respects `?only=theme` and `?only=font` slices.
 */
export function buildRegistryBase(params: ResolvedInitParams): RegistryBaseItem {
	const { code, config, rtl, only } = params;
	const cssVars = resolveThemeVars(config);

	if (only === "theme") {
		return {
			$schema: REGISTRY_ITEM_SCHEMA_URL,
			name: config.theme,
			type: "registry:theme",
			cssVars: {
				light: cssVars.light,
				dark: cssVars.dark,
			},
		};
	}

	if (only === "font") {
		const meta = FONT_META[config.font];
		return {
			$schema: REGISTRY_ITEM_SCHEMA_URL,
			name: `font-${config.font}`,
			type: "registry:font",
			font: {
				family: meta.family,
				provider: "google",
				import: meta.importName,
				variable: meta.fallback === "monospace" ? "--font-mono" : "--font-sans",
				subsets: ["latin"],
			},
			cssVars: {
				theme: cssVars.theme,
			},
		};
	}

	return {
		$schema: REGISTRY_ITEM_SCHEMA_URL,
		name: config.style,
		extends: "none",
		type: "registry:base",
		config: {
			style: config.style,
			tailwind: {
				baseColor: config.baseColor,
				cssVariables: true,
			},
			iconLibrary: config.iconLibrary,
			rtl,
			menuColor: config.menuColor,
			menuAccent: config.menuAccent,
		},
		dependencies: ["monoxus@0.4.2", "tw_merge@0.1"],
		registryDependencies: ["utils"],
		meta: {
			preset: code,
			font: config.font,
			fontHeading: config.fontHeading,
		},
		cssVars: {
			theme: cssVars.theme,
			light: cssVars.light,
			dark: cssVars.dark,
		},
	};
}

function formatCssVarLines(vars: Record<string, string>): string {
	return Object.entries(vars)
		.map(([key, value]) => `  --${key}: ${value};`)
		.join("\n");
}

/**
 * Builds the `text/markdown; charset=utf-8` initialization guide for `GET /init.md`.
 */
export function buildInitMarkdown(params: ResolvedInitParams): string {
	const { code, config, rtl } = params;
	const cssVars = resolveThemeVars(config);
	const canonicalBase =
		config.baseColor === "gray" ? "neutral" : config.baseColor;
	const chartColor =
		config.chartColor ??
		v1ChartColorForBase(config.baseColor) ??
		v1ChartColorForBase(canonicalBase) ??
		config.theme;

	const componentsJson = {
		$schema: COMPONENTS_SCHEMA_URL,
		style: config.style,
		tailwind: {
			css: "assets/input.css",
			baseColor: config.baseColor,
			cssVariables: true,
		},
		iconLibrary: config.iconLibrary,
		rtl,
		menuColor: config.menuColor,
		menuAccent: config.menuAccent,
		aliases: {
			components: "crate::components",
			utils: "crate::lib::utils",
			ui: "crate::components::ui",
			lib: "crate::lib",
			hooks: "crate::hooks",
			srcRoot: "src",
		},
	};

	const axesRows = [
		`| style | \`${config.style}\` |`,
		`| baseColor | \`${config.baseColor}\` |`,
		`| theme | \`${config.theme}\` |`,
		`| chartColor | \`${chartColor}\` |`,
		`| radius | \`${config.radius}\` |`,
		`| font | \`${config.font}\` |`,
		`| fontHeading | \`${config.fontHeading}\` |`,
		`| menuColor | \`${config.menuColor}\` |`,
		`| menuAccent | \`${config.menuAccent}\` |`,
		`| iconLibrary | \`${config.iconLibrary}\` |`,
		`| rtl | \`${rtl}\` |`,
	].join("\n");

	return [
		`# shadcn-dioxus Init Preset (\`${code}\`)`,
		"",
		"## CLI Quickstart",
		"",
		"```bash",
		`shadcn-dioxus init --preset ${code}`,
		"```",
		"",
		"Or initialize directly from the registry endpoint:",
		"",
		"```bash",
		`shadcn-dioxus init ${SITE_ORIGIN}/init?preset=${code}`,
		"```",
		"",
		"## Resolved Preset Axes",
		"",
		"| Axis | Value |",
		"| --- | --- |",
		axesRows,
		"",
		"## `components.json`",
		"",
		"```json",
		JSON.stringify(componentsJson, null, 2),
		"```",
		"",
		"## CSS Variables",
		"",
		"```css",
		"@theme inline {",
		formatCssVarLines(cssVars.theme),
		"}",
		"",
		":root {",
		formatCssVarLines(cssVars.light),
		"}",
		"",
		".dark {",
		formatCssVarLines(cssVars.dark),
		"}",
		"```",
		"",
	].join("\n");
}
