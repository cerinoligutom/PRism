const JWT_PARAM = /[?&](?:amp;)?jwt=([^&#\s]+)/i;
const URL_ATTRIBUTE = /\s(?:src|srcset|poster)\s*=\s*(?:"([^"]*)"|'([^']*)')/gi;
const JWT_TOKEN_VALUE = /([?&](?:amp;)?jwt=)[^"'&<>\s]+/gi;

function tokenFromUrl(src: string): string | null {
  try {
    const url = new URL(src);
    const token = url.searchParams.get("jwt");
    if (token !== null) return token;
  } catch {
    // Relative or malformed addresses fall back to reading the query directly.
  }
  const match = JWT_PARAM.exec(src);
  if (match === null) return null;
  const value = match[1] ?? "";
  try {
    return decodeURIComponent(value);
  } catch {
    return value;
  }
}

function expiryFromToken(token: string): number | null {
  const parts = token.split(".");
  if (parts.length < 2) return null;
  const payload = parts[1] ?? "";
  if (payload === "") return null;
  try {
    const base64 = payload.replace(/-/g, "+").replace(/_/g, "/");
    const padded = base64 + "=".repeat((4 - (base64.length % 4)) % 4);
    const binary = atob(padded);
    const bytes = Uint8Array.from(binary, (char) => char.charCodeAt(0));
    const parsed: unknown = JSON.parse(new TextDecoder().decode(bytes));
    if (typeof parsed !== "object" || parsed === null || !("exp" in parsed)) return null;
    const exp = parsed.exp;
    if (typeof exp !== "number" || !Number.isFinite(exp)) return null;
    return exp;
  } catch {
    return null;
  }
}

/** The expiry in unix seconds, or null when the address has no readable token. */
export function imageTokenExpiry(src: string): number | null {
  const token = tokenFromUrl(src);
  if (token === null) return null;
  return expiryFromToken(token);
}

/** Anything that can't be read counts as still valid. */
export function imageTokenExpired(src: string, now: number): boolean {
  const expiry = imageTokenExpiry(src);
  return expiry !== null && now >= expiry;
}

function urlsInHtml(html: string): string[] {
  const urls: string[] = [];
  const mediaTag = /<(?:img|source|video)\b[^>]*>/gi;
  for (const tag of html.match(mediaTag) ?? []) {
    URL_ATTRIBUTE.lastIndex = 0;
    let match = URL_ATTRIBUTE.exec(tag);
    while (match !== null) {
      const value = (match[1] ?? match[2] ?? "").replace(/&amp;/g, "&");
      if ((match[0] ?? "").toLowerCase().startsWith("srcset")) {
        for (const candidate of value.split(",")) {
          const url = candidate.trim().split(/\s+/)[0];
          if (url !== undefined && url !== "") urls.push(url);
        }
      } else if (value !== "") {
        urls.push(value);
      }
      match = URL_ATTRIBUTE.exec(tag);
    }
  }
  return urls;
}

export function htmlHasExpiredImageToken(html: string, now: number): boolean {
  return urlsInHtml(html).some((url) => imageTokenExpired(url, now));
}

/** Replace token values so two versions of the same HTML compare equal. */
export function normaliseImageTokens(html: string): string {
  return html.replace(JWT_TOKEN_VALUE, "$1<token>");
}

export function onlyImageTokensDiffer(shown: string, next: string): boolean {
  return shown !== next && normaliseImageTokens(shown) === normaliseImageTokens(next);
}

/**
 * Keep the shown HTML when only image tokens changed and none had expired when
 * it was shown: those images have loaded, and replacing them would flicker.
 */
export function shouldReplaceImageHtml(shown: string, next: string, shownAt: number): boolean {
  if (shown === next) return false;
  if (!onlyImageTokensDiffer(shown, next)) return true;
  return htmlHasExpiredImageToken(shown, shownAt);
}
