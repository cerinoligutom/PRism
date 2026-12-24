/** Plain text from GitHub's HTML, for one-line previews and aria labels. */
export function htmlToText(html: string): string {
  if (typeof DOMParser !== "undefined") {
    const doc = new DOMParser().parseFromString(html, "text/html");
    return normalise(doc.body.textContent ?? "");
  }
  return normalise(
    html
      .replace(/<[^>]*>/g, " ")
      .replace(/&nbsp;/g, " ")
      .replace(/&amp;/g, "&")
      .replace(/&lt;/g, "<")
      .replace(/&gt;/g, ">")
      .replace(/&quot;/g, '"')
      .replace(/&#39;/g, "'"),
  );
}

function normalise(text: string): string {
  return text.replace(/\s+/g, " ").trim();
}

export function truncateText(text: string, max: number): string {
  if (text.length <= max) return text;
  return `${text.slice(0, Math.max(0, max - 1)).trimEnd()}...`;
}

export function excerptFromHtml(html: string, max: number): string {
  return truncateText(htmlToText(html), max);
}
