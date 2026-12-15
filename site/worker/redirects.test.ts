// Run with: node --test worker/redirects.test.ts
import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";
import { REDIRECT_PATHS, REDIRECT_RULES, resolveRedirect } from "./redirects.ts";

const url = (path: string) => new URL(path, "https://shadcn-dioxus.workers.dev");

const EXPECTED: Array<[string, number, string]> = [
	["/docs", 308, "/docs/installation"],
	["/docs/", 308, "/docs/installation"],
	["/examples", 308, "/examples/dashboard"],
	["/examples/", 308, "/examples/dashboard"],
	["/charts", 308, "/charts/area"],
	["/charts/", 308, "/charts/area"],
];

for (const [from, status, to] of EXPECTED) {
	test(`${from} -> ${status} ${to}`, () => {
		assert.deepEqual(resolveRedirect(url(from)), { location: to, status });
	});
}

test("preserves query strings", () => {
	assert.deepEqual(resolveRedirect(url("/docs?tab=cli")), {
		location: "/docs/installation?tab=cli",
		status: 308,
	});
	assert.deepEqual(resolveRedirect(url("/docs/?q=button")), {
		location: "/docs/installation?q=button",
		status: 308,
	});
	assert.deepEqual(resolveRedirect(url("/examples?theme=blue")), {
		location: "/examples/dashboard?theme=blue",
		status: 308,
	});
	assert.deepEqual(resolveRedirect(url("/examples/?tab=tasks")), {
		location: "/examples/dashboard?tab=tasks",
		status: 308,
	});
	assert.deepEqual(resolveRedirect(url("/charts?theme=blue")), {
		location: "/charts/area?theme=blue",
		status: 308,
	});
	assert.deepEqual(resolveRedirect(url("/charts/?tab=bar")), {
		location: "/charts/area?tab=bar",
		status: 308,
	});
});

test("leaves real pages, markdown twins, and registry paths alone", () => {
	for (const path of [
		"/",
		"/docs/installation",
		"/docs/components/button",
		"/docs/installation.md",
		"/examples/dashboard",
		"/charts/area",
		"/r/index.json",
		"/llms.txt",
		"/search-index.json",
	]) {
		assert.equal(resolveRedirect(url(path)), null, path);
	}
});

test("wrangler.jsonc run_worker_first covers every redirect rule, /r/*, /init, /init/, and /init.md", () => {
	const config = fs.readFileSync(new URL("../wrangler.jsonc", import.meta.url), "utf8");
	for (const prefix of [...REDIRECT_PATHS, "/r/*", "/init", "/init/", "/init.md"]) {
		assert.ok(config.includes(`"${prefix}"`), `wrangler.jsonc run_worker_first lacks ${prefix}`);
	}

	const covered = (path: string) =>
		REDIRECT_PATHS.some((prefix) =>
			prefix.endsWith("/*")
				? path === prefix.slice(0, -2) || path.startsWith(prefix.slice(0, -1))
				: path === prefix,
		);

	for (const rule of REDIRECT_RULES) {
		assert.ok(covered(rule.from), `${rule.from} is not covered by run_worker_first`);
		assert.ok(covered(`${rule.from}/`), `${rule.from}/ is not covered by run_worker_first`);
	}
});
