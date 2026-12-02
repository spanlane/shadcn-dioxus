/**
 * Edge worker for shadcn-dioxus-site.
 *
 * Runs only for paths listed in `wrangler.jsonc` `assets.run_worker_first`:
 * 1. Resolves canonical `/docs` redirects (`worker/redirects.ts`).
 * 2. Serves dynamic design-system presets at `/init` (JSON `RegistryItem`)
 *    and `/init.md` (Markdown guide) with CORS and fail-closed validation (`DEC-C2-04`).
 * 3. Handles CORS preflight (`OPTIONS` -> 204) and attaches explicit CORS
 *    headers to `GET`/`HEAD` responses on `/r/*` (`DEC-C1-03`).
 * 4. Negotiates Markdown (`Accept: text/markdown` or `text/x-markdown`) on
 *    extensionless `/docs/*` routes by serving `<pathname>.md` from `ASSETS`.
 * 5. Falls through to `env.ASSETS.fetch(request)` for all other requests.
 */

import { buildInitMarkdown, buildRegistryBase, parseInitParams } from "./preset.ts";
import { resolveRedirect } from "./redirects.ts";

export interface Env {
	ASSETS: { fetch(request: Request): Promise<Response> };
}

const MARKDOWN_TYPES = ["text/markdown", "text/x-markdown"];

const REGISTRY_CORS_HEADERS: ReadonlyArray<readonly [string, string]> = [
	["Access-Control-Allow-Origin", "*"],
	["Access-Control-Allow-Methods", "GET, OPTIONS"],
	["Access-Control-Allow-Headers", "Content-Type"],
];

function withRegistryCors(response: Response): Response {
	const headers = new Headers(response.headers);
	for (const [key, value] of REGISTRY_CORS_HEADERS) {
		headers.set(key, value);
	}
	return new Response(response.body, {
		status: response.status,
		statusText: response.statusText,
		headers,
	});
}

function withVaryAccept(response: Response): Response {
	const headers = new Headers(response.headers);
	const existingVary = headers.get("Vary");
	const hasAccept = existingVary
		?.split(",")
		.some((token) => token.trim().toLowerCase() === "accept");
	if (!hasAccept) {
		headers.append("Vary", "Accept");
	}
	return new Response(response.body, {
		status: response.status,
		statusText: response.statusText,
		headers,
	});
}

function corsPreflightResponse(): Response {
	const headers = new Headers();
	for (const [key, value] of REGISTRY_CORS_HEADERS) {
		headers.set(key, value);
	}
	return new Response(null, { status: 204, headers });
}

function handleInitRequest(request: Request, url: URL, markdown: boolean): Response {
	if (request.method === "OPTIONS") {
		return corsPreflightResponse();
	}
	if (request.method !== "GET" && request.method !== "HEAD") {
		const headers = new Headers({
			Allow: "GET, HEAD, OPTIONS",
			"Content-Type": "application/json; charset=utf-8",
		});
		for (const [key, value] of REGISTRY_CORS_HEADERS) {
			headers.set(key, value);
		}
		return new Response(JSON.stringify({ error: "Method not allowed" }), {
			status: 405,
			headers,
		});
	}

	const parsed = parseInitParams(url.searchParams);
	if (!parsed.ok) {
		const headers = new Headers({
			"Content-Type": "application/json; charset=utf-8",
		});
		for (const [key, value] of REGISTRY_CORS_HEADERS) {
			headers.set(key, value);
		}
		return new Response(
			request.method === "HEAD" ? null : JSON.stringify({ error: parsed.error }),
			{ status: 400, headers },
		);
	}

	const body = markdown
		? buildInitMarkdown(parsed.value)
		: JSON.stringify(buildRegistryBase(parsed.value), null, 2);
	const headers = new Headers({
		"Content-Type": markdown
			? "text/markdown; charset=utf-8"
			: "application/json; charset=utf-8",
		"Cache-Control": "public, max-age=300",
	});
	for (const [key, value] of REGISTRY_CORS_HEADERS) {
		headers.set(key, value);
	}
	return new Response(request.method === "HEAD" ? null : body, {
		status: 200,
		headers,
	});
}

const worker = {
	async fetch(request: Request, env: Env): Promise<Response> {
		const url = new URL(request.url);

		const redirect = resolveRedirect(url);
		if (redirect) {
			return new Response(null, {
				status: redirect.status,
				headers: { Location: redirect.location },
			});
		}

		if (url.pathname === "/init" || url.pathname === "/init/") {
			return handleInitRequest(request, url, false);
		}
		if (url.pathname === "/init.md") {
			return handleInitRequest(request, url, true);
		}

		const isRegistryPath = url.pathname.startsWith("/r/");
		if (isRegistryPath) {
			if (request.method === "OPTIONS") {
				return corsPreflightResponse();
			}
			const response = await env.ASSETS.fetch(request);
			if (request.method === "GET" || request.method === "HEAD") {
				return withRegistryCors(response);
			}
			return response;
		}

		const isDocsPath = url.pathname.startsWith("/docs/");

		if ((request.method === "GET" || request.method === "HEAD") && isDocsPath) {
			const accept = request.headers.get("accept") ?? "";
			const trimmedPath = url.pathname.replace(/\/+$/, "");
			const lastSegment = trimmedPath.slice(trimmedPath.lastIndexOf("/") + 1);
			const wantsMarkdown = MARKDOWN_TYPES.some((type) => accept.includes(type));

			if (wantsMarkdown && lastSegment !== "" && !lastSegment.includes(".")) {
				const markdownUrl = new URL(url);
				markdownUrl.pathname = `${trimmedPath}.md`;
				const markdown = await env.ASSETS.fetch(new Request(markdownUrl, request));
				const contentType = markdown.headers.get("content-type")?.toLowerCase() ?? "";
				if (markdown.ok && !contentType.includes("text/html")) {
					const headers = new Headers(markdown.headers);
					headers.set("Content-Type", "text/markdown; charset=utf-8");
					return withVaryAccept(
						new Response(markdown.body, {
							status: markdown.status,
							statusText: markdown.statusText,
							headers,
						}),
					);
				}
			}
		}

		const response = await env.ASSETS.fetch(request);
		return isDocsPath ? withVaryAccept(response) : response;
	},
};

export default worker;
