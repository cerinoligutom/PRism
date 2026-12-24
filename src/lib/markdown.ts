import { marked } from "marked";

/** Render Markdown to HTML for `PRismMarkdown` to clean and show. */
export function renderMarkdown(markdown: string): string {
  if (markdown.trim().length === 0) return "";
  const rendered = marked.parse(markdown, {
    gfm: true,
    breaks: false,
    async: false,
  });
  return typeof rendered === "string" ? rendered : "";
}
