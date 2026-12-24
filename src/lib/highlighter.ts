import {
  createJavaScriptRegexEngine,
  getSingletonHighlighter,
  type BundledLanguage,
} from "shiki";

const THEMES = { light: "github-light", dark: "github-dark" } as const;

/**
 * Loads a language and returns a function that highlights code in it. The
 * markup carries the colours of both themes, and `markdown.css` picks one.
 *
 * Shiki's default engine is WebAssembly, which the app's content security
 * policy doesn't allow (ADR 0014).
 */
export async function loadHighlighter(
  lang: BundledLanguage,
): Promise<(code: string) => string> {
  const highlighter = await getSingletonHighlighter({
    themes: Object.values(THEMES),
    langs: [lang],
    engine: createJavaScriptRegexEngine(),
  });
  return (code) =>
    highlighter.codeToHtml(code, { lang, themes: THEMES, defaultColor: false });
}
