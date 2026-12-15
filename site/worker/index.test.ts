// Run with: node --test worker/*.test.ts
import assert from "node:assert/strict";
import { test } from "node:test";
import worker, { type Env } from "./index.ts";
import { COMPONENTS_SCHEMA_URL, REGISTRY_ITEM_SCHEMA_URL, SITE_ORIGIN } from "./preset.ts";

type MockRoute = (request: Request) => Response;

function createMockEnv(
	routes: Record<string, MockRoute>,
	fallback: MockRoute = () =>
		new Response("<!doctype html><html><body>Not Found</body></html>", {
			status: 404,
			headers: { "Content-Type": "text/html; charset=utf-8" },
		}),
): { env: Env; seenUrls: string[] } {
	const seenUrls: string[] = [];
	const env: Env = {
		ASSETS: {
			async fetch(request: Request): Promise<Response> {
				const url = new URL(request.url);
				seenUrls.push(url.pathname);
				const handler = routes[url.pathname];
				return handler ? handler(request) : fallback(request);
			},
		},
	};
	return { env, seenUrls };
}

const DEFAULT_ROUTES: Record<string, MockRoute> = {
	"/docs/components/button": () =>
		new Response("<!doctype html><html><body>Button HTML</body></html>", {
			status: 200,
			headers: { "Content-Type": "text/html; charset=utf-8" },
		}),
	"/docs/components/button.md": () =>
		new Response("# Button\n\nDisplays a button or a component that looks like a button.\n", {
			status: 200,
			headers: { "Content-Type": "text/plain; charset=utf-8" },
		}),
	"/examples/dashboard": () =>
		new Response("<!doctype html><html><body>Dashboard Example</body></html>", {
			status: 200,
			headers: { "Content-Type": "text/html; charset=utf-8" },
		}),
	"/charts/area": () =>
		new Response("<!doctype html><html><body>Area Charts</body></html>", {
			status: 200,
			headers: { "Content-Type": "text/html; charset=utf-8" },
		}),
	"/r/index.json": () =>
		new Response('{"items":[]}', {
			status: 200,
			headers: { "Content-Type": "application/json; charset=utf-8" },
		}),
};

test("GET /docs returns 308 redirect to /docs/installation", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(new Request("https://shadcn-dioxus.workers.dev/docs"), env);
	assert.equal(res.status, 308);
	assert.equal(res.headers.get("Location"), "/docs/installation");
	assert.deepEqual(seenUrls, []);
});

test("GET /examples and /examples/ return 308 redirect to /examples/dashboard preserving query strings", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);

	const res1 = await worker.fetch(new Request("https://shadcn-dioxus.workers.dev/examples"), env);
	assert.equal(res1.status, 308);
	assert.equal(res1.headers.get("Location"), "/examples/dashboard");

	const res2 = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/examples/?theme=blue"),
		env,
	);
	assert.equal(res2.status, 308);
	assert.equal(res2.headers.get("Location"), "/examples/dashboard?theme=blue");

	assert.deepEqual(seenUrls, []);
});

test("GET /examples/dashboard is not redirected and passes through to ASSETS", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/examples/dashboard"),
		env,
	);
	assert.equal(res.status, 200);
	assert.match(await res.text(), /Dashboard Example/);
	assert.deepEqual(seenUrls, ["/examples/dashboard"]);
});

test("GET /charts and /charts/ return 308 redirect to /charts/area preserving query strings", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);

	const res1 = await worker.fetch(new Request("https://shadcn-dioxus.workers.dev/charts"), env);
	assert.equal(res1.status, 308);
	assert.equal(res1.headers.get("Location"), "/charts/area");

	const res2 = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/charts/?theme=blue"),
		env,
	);
	assert.equal(res2.status, 308);
	assert.equal(res2.headers.get("Location"), "/charts/area?theme=blue");

	assert.deepEqual(seenUrls, []);
});

test("GET /charts/area is not redirected and passes through to ASSETS", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/charts/area"),
		env,
	);
	assert.equal(res.status, 200);
	assert.match(await res.text(), /Area Charts/);
	assert.deepEqual(seenUrls, ["/charts/area"]);
});

test("OPTIONS /r/index.json returns 204 with CORS headers without hitting ASSETS", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/r/index.json", {
			method: "OPTIONS",
		}),
		env,
	);
	assert.equal(res.status, 204);
	assert.equal(res.headers.get("Access-Control-Allow-Origin"), "*");
	assert.equal(res.headers.get("Access-Control-Allow-Methods"), "GET, OPTIONS");
	assert.equal(res.headers.get("Access-Control-Allow-Headers"), "Content-Type");
	assert.deepEqual(seenUrls, []);
});

test("GET /r/index.json fetches ASSETS and attaches explicit CORS headers", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/r/index.json", {
			method: "GET",
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Access-Control-Allow-Origin"), "*");
	assert.equal(res.headers.get("Access-Control-Allow-Methods"), "GET, OPTIONS");
	assert.equal(res.headers.get("Access-Control-Allow-Headers"), "Content-Type");
	assert.equal(await res.text(), '{"items":[]}');
	assert.deepEqual(seenUrls, ["/r/index.json"]);
});

test("HEAD /r/index.json fetches ASSETS and attaches explicit CORS headers", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/r/index.json", {
			method: "HEAD",
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Access-Control-Allow-Origin"), "*");
	assert.equal(res.headers.get("Access-Control-Allow-Methods"), "GET, OPTIONS");
	assert.equal(res.headers.get("Access-Control-Allow-Headers"), "Content-Type");
	assert.deepEqual(seenUrls, ["/r/index.json"]);
});

test("GET /docs/components/button with Accept: text/html serves HTML with Vary: Accept", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/docs/components/button", {
			headers: { Accept: "text/html,application/xhtml+xml" },
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.match(res.headers.get("Content-Type") ?? "", /text\/html/);
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.match(await res.text(), /Button HTML/);
	assert.deepEqual(seenUrls, ["/docs/components/button"]);
});

test("GET /docs/components/button with Accept: text/markdown serves button.md with Vary: Accept", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/docs/components/button", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Content-Type"), "text/markdown; charset=utf-8");
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.match(await res.text(), /^# Button/);
	assert.deepEqual(seenUrls, ["/docs/components/button.md"]);
});

test("GET /docs/components/button/ (trailing slash) with Accept: text/x-markdown serves button.md", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/docs/components/button/", {
			headers: { Accept: "text/x-markdown" },
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Content-Type"), "text/markdown; charset=utf-8");
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.match(await res.text(), /^# Button/);
	assert.deepEqual(seenUrls, ["/docs/components/button.md"]);
});

test("GET /docs/components/button.md serves .md directly without re-negotiation", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/docs/components/button.md", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.match(await res.text(), /^# Button/);
	assert.deepEqual(seenUrls, ["/docs/components/button.md"]);
});

test("GET /docs/components/does-not-exist with Accept: text/markdown falls through to 404", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/docs/components/does-not-exist", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 404);
	assert.match(res.headers.get("Content-Type") ?? "", /text\/html/);
	assert.equal(res.headers.get("Vary"), "Accept");
	assert.deepEqual(seenUrls, [
		"/docs/components/does-not-exist.md",
		"/docs/components/does-not-exist",
	]);
});

test("never mislabels 200 HTML fallback as text/markdown when .md asset returns text/html", async () => {
	const { env } = createMockEnv({
		"/docs/components/missing.md": () =>
			new Response("<!doctype html><html><body>Fallback</body></html>", {
				status: 200,
				headers: { "Content-Type": "text/html; charset=utf-8" },
			}),
	});
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/docs/components/missing", {
			headers: { Accept: "text/markdown" },
		}),
		env,
	);
	assert.equal(res.status, 404);
	assert.doesNotMatch(res.headers.get("Content-Type") ?? "", /text\/markdown/);
	assert.equal(res.headers.get("Vary"), "Accept");
});

test("preserves existing Vary tokens without duplicating Accept", async () => {
	const { env } = createMockEnv({
		"/docs/components/already-vary": () =>
			new Response("<html></html>", {
				status: 200,
				headers: {
					"Content-Type": "text/html; charset=utf-8",
					Vary: "Accept",
				},
			}),
		"/docs/components/encoding-vary": () =>
			new Response("<html></html>", {
				status: 200,
				headers: {
					"Content-Type": "text/html; charset=utf-8",
					Vary: "Accept-Encoding",
				},
			}),
	});

	const res1 = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/docs/components/already-vary"),
		env,
	);
	assert.equal(res1.headers.get("Vary"), "Accept");

	const res2 = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/docs/components/encoding-vary"),
		env,
	);
	assert.equal(res2.headers.get("Vary"), "Accept-Encoding, Accept");
});

test("OPTIONS /init returns 204 with CORS headers without hitting ASSETS", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init", {
			method: "OPTIONS",
		}),
		env,
	);
	assert.equal(res.status, 204);
	assert.equal(res.headers.get("Access-Control-Allow-Origin"), "*");
	assert.equal(res.headers.get("Access-Control-Allow-Methods"), "GET, OPTIONS");
	assert.equal(res.headers.get("Access-Control-Allow-Headers"), "Content-Type");
	assert.deepEqual(seenUrls, []);
});

test("GET /init returns default b0 RegistryItem JSON with CORS headers", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res = await worker.fetch(new Request("https://shadcn-dioxus.workers.dev/init"), env);
	assert.equal(res.status, 200);
	assert.equal(res.headers.get("Content-Type"), "application/json; charset=utf-8");
	assert.equal(res.headers.get("Access-Control-Allow-Origin"), "*");
	assert.deepEqual(seenUrls, []);

	const body = (await res.json()) as Record<string, unknown>;
	assert.equal(body.$schema, REGISTRY_ITEM_SCHEMA_URL);
	assert.equal(body.$schema, `${SITE_ORIGIN}/schema/registry-item.json`);
	assert.equal(body.name, "nova");
	assert.equal(body.extends, "none");
	assert.equal(body.type, "registry:base");
	assert.deepEqual(body.dependencies, ["monoxus@0.4.2", "tw_merge@0.1"]);
	assert.deepEqual(body.registryDependencies, ["utils"]);
	assert.deepEqual(body.meta, {
		preset: "b0",
		font: "inter",
		fontHeading: "inherit",
	});
	const cssVars = body.cssVars as Record<string, Record<string, string>>;
	assert.match(cssVars.light.primary, /^oklch\(/);
	assert.match(cssVars.dark.primary, /^oklch\(/);
	assert.match(cssVars.theme["font-sans"], /Inter/);
});

test("GET /init/ (trailing slash) and HEAD /init?preset=b4rvdY0k5R work with CORS", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);
	const res1 = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init/?preset=b4rvdY0k5R"),
		env,
	);
	assert.equal(res1.status, 200);
	assert.equal(res1.headers.get("Access-Control-Allow-Origin"), "*");
	const body = (await res1.json()) as Record<string, unknown>;
	assert.equal(body.type, "registry:base");

	const res2 = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init?preset=b4rvdY0k5R", {
			method: "HEAD",
		}),
		env,
	);
	assert.equal(res2.status, 200);
	assert.equal(res2.headers.get("Access-Control-Allow-Origin"), "*");
	assert.equal(await res2.text(), "");
	assert.deepEqual(seenUrls, []);
});

test("GET /init?only=theme and /init?only=font return focused registry slices", async () => {
	const { env } = createMockEnv(DEFAULT_ROUTES);

	const themeRes = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init?preset=b0&theme=rose&only=theme"),
		env,
	);
	assert.equal(themeRes.status, 200);
	const themeBody = (await themeRes.json()) as Record<string, unknown>;
	assert.equal(themeBody.type, "registry:theme");
	assert.equal(themeBody.name, "rose");
	assert.equal(themeBody.config, undefined);

	const fontRes = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init?preset=b0&font=geist&only=font"),
		env,
	);
	assert.equal(fontRes.status, 200);
	const fontBody = (await fontRes.json()) as Record<string, unknown>;
	assert.equal(fontBody.type, "registry:font");
	assert.equal(fontBody.name, "font-geist");
	const font = fontBody.font as Record<string, unknown>;
	assert.equal(font.family, "Geist");
	assert.equal(font.provider, "google");
});

test("GET /init returns 400 fail-closed JSON with CORS on invalid preset or query params", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);

	const badPreset = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init?preset=invalid!"),
		env,
	);
	assert.equal(badPreset.status, 400);
	assert.equal(badPreset.headers.get("Content-Type"), "application/json; charset=utf-8");
	assert.equal(badPreset.headers.get("Access-Control-Allow-Origin"), "*");
	const badPresetBody = (await badPreset.json()) as Record<string, unknown>;
	assert.equal(typeof badPresetBody.error, "string");

	const badStyle = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init?style=unknown-style"),
		env,
	);
	assert.equal(badStyle.status, 400);
	const badStyleBody = (await badStyle.json()) as Record<string, unknown>;
	assert.match(String(badStyleBody.error), /Invalid style/);
	assert.deepEqual(seenUrls, []);
});

test("GET /init.md returns text/markdown guide and fails closed on invalid preset", async () => {
	const { env, seenUrls } = createMockEnv(DEFAULT_ROUTES);

	const okRes = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init.md?preset=b4rvdY0k5R"),
		env,
	);
	assert.equal(okRes.status, 200);
	assert.equal(okRes.headers.get("Content-Type"), "text/markdown; charset=utf-8");
	assert.equal(okRes.headers.get("Access-Control-Allow-Origin"), "*");
	const md = await okRes.text();
	assert.match(md, /shadcn-dioxus init --preset b4rvdY0k5R/);
	assert.ok(md.includes(`shadcn-dioxus init ${SITE_ORIGIN}/init?preset=b4rvdY0k5R`));
	assert.ok(md.includes(`"$schema": "${COMPONENTS_SCHEMA_URL}"`));
	assert.ok(md.includes('"css": "assets/input.css"'));
	assert.match(md, /## Resolved Preset Axes/);
	assert.match(md, /## `components\.json`/);
	assert.match(md, /:root \{/);
	assert.match(md, /\.dark \{/);

	const badRes = await worker.fetch(
		new Request("https://shadcn-dioxus.workers.dev/init.md?preset=c999"),
		env,
	);
	assert.equal(badRes.status, 400);
	assert.equal(badRes.headers.get("Content-Type"), "application/json; charset=utf-8");
	assert.deepEqual(seenUrls, []);
});
