// Addresses in the built website: how a link or a file address maps to a file
// in the output folder, and which ones come from somewhere else.

const ORIGIN = "https://site.invalid";
const SCHEME = /^[a-z][a-z0-9+.-]*:/i;

/** Base addresses always start and end with a slash. */
export function normalizeBase(base: string): string {
  const withLead = base.startsWith("/") ? base : `/${base}`;
  return withLead.endsWith("/") ? withLead : `${withLead}/`;
}

/** The base for WEBSITE_URL, such as https://cerinoligutom.github.io/PRism. */
export function baseFromWebsiteUrl(address: string): string {
  return normalizeBase(new URL(address).pathname);
}

function decodePath(value: string): string {
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

/** Inline data and fragments aren't files, so there's nothing to look up. */
export function isInlineResource(address: string): boolean {
  const lower = address.trim().toLowerCase();
  return lower.startsWith("data:") || lower.startsWith("blob:") || lower.startsWith("#");
}

/** Whether an address goes to another site or server. */
export function isRemoteAddress(address: string): boolean {
  const trimmed = address.trim();
  return trimmed.startsWith("//") || SCHEME.test(trimmed);
}

function pageUrl(fromPath: string, base: string): URL {
  return new URL(`${base}${fromPath.replace(/^\/+/, "")}`, ORIGIN);
}

function fileFromUrl(url: URL, base: string): string | null {
  const path = decodePath(url.pathname);
  if (path === base.slice(0, -1)) return "index.html";
  if (!path.startsWith(base)) return null;
  const relative = path.slice(base.length);
  if (relative === "" || relative.endsWith("/")) return `${relative}index.html`;
  const name = relative.slice(relative.lastIndexOf("/") + 1);
  return name.includes(".") ? relative : `${relative}.html`;
}

/**
 * Maps an address that belongs to this site to a file below the site's root.
 * Returns null when the address leaves the website, either by starting with a
 * slash but not with its base or by climbing above the base with `..`. `/` is
 * `index.html`, and addresses without an extension have no `.html` in them.
 */
export function resolveLocalPath(address: string, fromPath: string, base: string): string | null {
  const normalizedBase = normalizeBase(base);
  const url = new URL(address.trim(), pageUrl(fromPath, normalizedBase));
  return fileFromUrl(url, normalizedBase);
}

export type LinkTarget =
  | { readonly kind: "local"; readonly path: string; readonly fragment: string }
  | { readonly kind: "leaves" };

/** Resolves a link to a file and the part after `#`. Returns null for another site. */
export function resolveLink(address: string, fromPath: string, base: string): LinkTarget | null {
  const trimmed = address.trim();
  if (isRemoteAddress(trimmed)) return null;
  const normalizedBase = normalizeBase(base);
  const url = new URL(trimmed, pageUrl(fromPath, normalizedBase));
  const path = fileFromUrl(url, normalizedBase);
  if (path === null) return { kind: "leaves" };
  const hash = url.hash.startsWith("#") ? url.hash.slice(1) : url.hash;
  return {
    kind: "local",
    path,
    fragment: decodePath(hash),
  };
}

export type ResourceTarget =
  | { readonly kind: "inline" }
  | { readonly kind: "remote" }
  | { readonly kind: "empty" }
  | { readonly kind: "leaves" }
  | { readonly kind: "local"; readonly path: string };

/** Resolves a picture, script, stylesheet, font or frame address. */
export function resolveResource(
  address: string,
  fromPath: string,
  base: string,
): ResourceTarget {
  const trimmed = address.trim();
  if (trimmed === "") return { kind: "empty" };
  if (isInlineResource(trimmed)) return { kind: "inline" };
  if (isRemoteAddress(trimmed)) return { kind: "remote" };
  const path = resolveLocalPath(trimmed, fromPath, base);
  return path === null ? { kind: "leaves" } : { kind: "local", path };
}

/** Every address in a `srcset` attribute, without its width or density descriptor. */
export function parseSrcset(srcset: string): string[] {
  const addresses: string[] = [];
  let rest = srcset.trim();
  while (rest !== "") {
    const endsAt = rest.startsWith("data:") ? rest.search(/\s/) : rest.search(/[\s,]/);
    const address = endsAt === -1 ? rest : rest.slice(0, endsAt);
    rest = endsAt === -1 ? "" : rest.slice(endsAt);
    const trimmed = address.trim().replace(/,+$/, "");
    if (trimmed !== "") addresses.push(trimmed);
    const comma = rest.indexOf(",");
    if (comma === -1) break;
    rest = rest.slice(comma + 1).trim();
  }
  return addresses;
}

/** Every `url(...)` in a stylesheet, without comments and quotes. */
export function cssUrls(css: string): string[] {
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, "");
  const pattern = /url\(\s*(?:"([^"]*)"|'([^']*)'|([^)'"\s]+))\s*\)/gi;
  const urls: string[] = [];
  for (const match of withoutComments.matchAll(pattern)) {
    const address = match[1] ?? match[2] ?? match[3] ?? "";
    if (address !== "") urls.push(address.replace(/\\(["'()\\ ])/g, "$1"));
  }
  return urls;
}
