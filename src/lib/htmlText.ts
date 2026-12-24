/** Plain text from GitHub's HTML, for one-line previews and aria labels. */
export function htmlToText(html: string): string {
  const doc = new DOMParser().parseFromString(html, "text/html");
  return normalise(doc.body.textContent ?? "");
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
