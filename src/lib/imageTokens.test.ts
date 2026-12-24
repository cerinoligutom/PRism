import { describe, expect, it } from "vitest";

import {
  htmlHasExpiredImageToken,
  imageTokenExpired,
  imageTokenExpiry,
  normaliseImageTokens,
  onlyImageTokensDiffer,
  shouldReplaceImageHtml,
} from "./imageTokens";

function base64url(value: string): string {
  return btoa(value).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

function token(exp: number): string {
  return `header.${base64url(JSON.stringify({ exp }))}.signature`;
}

const NOW = 2_000_000;

describe("image token expiry", () => {
  it("reads exp from the middle base64url part", () => {
    const url = `https://private-user-images.githubusercontent.com/a/b.png?jwt=${token(NOW + 300)}`;
    expect(imageTokenExpiry(url)).toBe(NOW + 300);
    expect(imageTokenExpired(url, NOW)).toBe(false);
    expect(imageTokenExpired(url, NOW + 300)).toBe(true);
  });

  it("treats unreadable or missing tokens as still valid", () => {
    expect(imageTokenExpired("https://example.com/a.png", NOW)).toBe(false);
    expect(imageTokenExpired("https://example.com/a.png?jwt=not-a-token", NOW)).toBe(false);
    expect(
      imageTokenExpired("https://example.com/a.png?jwt=a.bm90LWpzb24.c", NOW),
    ).toBe(false);
    expect(
      imageTokenExpired(`https://example.com/a.png?jwt=${token(Number.NaN)}`, NOW),
    ).toBe(false);
    expect(imageTokenExpiry("https://example.com/a.png?jwt=bad")).toBeNull();
  });

  it("reads tokens from src and srcset attributes in html", () => {
    const expired = token(NOW - 1);
    const html =
      `<p><img src="https://example.com/a.png?jwt=${expired}"></p>` +
      `<picture><source srcset="https://example.com/b.png?jwt=${token(NOW + 100)} 1x"></picture>`;
    expect(htmlHasExpiredImageToken(html, NOW)).toBe(true);
    expect(htmlHasExpiredImageToken(html, NOW - 10_000)).toBe(false);
  });

  it("reads tokens of videos", () => {
    const html = `<video src="https://example.com/a.mp4?jwt=${token(NOW)}" controls></video>`;
    expect(htmlHasExpiredImageToken(html, NOW)).toBe(true);
    expect(htmlHasExpiredImageToken(html, NOW - 1)).toBe(false);
  });
});

describe("image token text changes", () => {
  const shown = `<p><img src="https://example.com/a.png?jwt=${token(NOW + 100)}" alt="shot"></p>`;
  const fresh = `<p><img src="https://example.com/a.png?jwt=${token(NOW + 900)}" alt="shot"></p>`;

  it("normalises tokens and detects token-only changes", () => {
    expect(normaliseImageTokens(shown)).toBe(normaliseImageTokens(fresh));
    expect(onlyImageTokensDiffer(shown, fresh)).toBe(true);
    expect(onlyImageTokensDiffer(shown, shown)).toBe(false);
    expect(onlyImageTokensDiffer(shown, `${fresh}<p>new words</p>`)).toBe(false);
  });

  it("keeps shown html when tokens changed but none had expired", () => {
    expect(shouldReplaceImageHtml(shown, fresh, NOW)).toBe(false);
  });

  it("replaces when a shown image token has expired", () => {
    const expired = `<p><img src="https://example.com/a.png?jwt=${token(NOW - 1)}"></p>`;
    expect(shouldReplaceImageHtml(expired, fresh, NOW)).toBe(true);
  });

  it("replaces when anything other than tokens changed", () => {
    expect(shouldReplaceImageHtml(shown, `${fresh}<p>new words</p>`, NOW)).toBe(true);
    expect(shouldReplaceImageHtml(shown, `${fresh}<p>new words</p>`, NOW + 1000)).toBe(true);
  });
});
