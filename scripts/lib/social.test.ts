import { describe, expect, it } from "vitest";

import { SOCIAL_HEIGHT, SOCIAL_WIDTH, socialHtml } from "./social.ts";

describe("social card", () => {
  const html = socialHtml(Buffer.from("picture"), Buffer.from("font"));

  it("is 1200 by 630 with the website's dark background", () => {
    expect(SOCIAL_WIDTH).toBe(1200);
    expect(SOCIAL_HEIGHT).toBe(630);
    expect(html).toContain("width: 1200px;");
    expect(html).toContain("height: 630px;");
    expect(html).toContain("background: #0c0c10;");
  });

  it("shows the logo, the heading and the window", () => {
    expect(html).toContain("See where<br>you're needed.");
    expect(html).toContain('class="logo"');
    expect(html).toContain(`src="data:image/webp;base64,${Buffer.from("picture").toString("base64")}"`);
    expect(html).toContain(`url("data:font/woff2;base64,${Buffer.from("font").toString("base64")}")`);
  });
});
