import {
  bundledLanguages,
  createJavaScriptRegexEngine,
  getSingletonHighlighter,
  type BundledLanguage,
} from "shiki";

const THEMES = { light: "github-light", dark: "github-dark" } as const;

const EXTENSION_LANGUAGES: Record<string, BundledLanguage> = {
  rs: "rust",
  ts: "typescript",
  tsx: "tsx",
  js: "javascript",
  jsx: "jsx",
  mjs: "javascript",
  cjs: "javascript",
  vue: "vue",
  css: "css",
  scss: "scss",
  html: "html",
  htm: "html",
  xml: "xml",
  json: "json",
  jsonc: "jsonc",
  md: "markdown",
  markdown: "markdown",
  py: "python",
  go: "go",
  sql: "sql",
  toml: "toml",
  yml: "yaml",
  yaml: "yaml",
  sh: "bash",
  bash: "bash",
  zsh: "bash",
  java: "java",
  c: "c",
  h: "c",
  cpp: "cpp",
  hpp: "cpp",
  cc: "cpp",
  cs: "csharp",
  rb: "ruby",
  php: "php",
  swift: "swift",
  kt: "kotlin",
  kts: "kotlin",
  lua: "lua",
  r: "r",
  dart: "dart",
  ex: "elixir",
  exs: "elixir",
  scala: "scala",
  zig: "zig",
  svelte: "svelte",
};

/**
 * Loads a language and returns a function that highlights code in it. The
 * markup carries the colours of both themes, and `markdown.css` picks one.
 *
 * Shiki's default engine is WebAssembly, which the app's content security
 * policy doesn't allow.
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

/** A Shiki language for a file path, or null when PRism doesn't have it. */
export function languageForPath(path: string): BundledLanguage | null {
  const slash = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  const dot = path.lastIndexOf(".");
  if (dot <= slash + 1) return null;
  const extension = path.slice(dot + 1).toLowerCase();
  const language = EXTENSION_LANGUAGES[extension];
  if (language === undefined || !(language in bundledLanguages)) return null;
  return language;
}

export interface CodeToken {
  readonly text: string;
  readonly light: string | null;
  readonly dark: string | null;
  readonly italic: boolean;
  readonly bold: boolean;
  readonly underline: boolean;
}

function toCodeToken(token: {
  readonly content: string;
  readonly variants: Readonly<Record<string, { readonly color?: string; readonly fontStyle?: number } | undefined>>;
}): CodeToken {
  const light = token.variants.light;
  const dark = token.variants.dark;
  const fontStyle = light?.fontStyle ?? dark?.fontStyle ?? 0;
  return {
    text: token.content,
    light: light?.color ?? null,
    dark: dark?.color ?? null,
    italic: (fontStyle & 1) !== 0,
    bold: (fontStyle & 2) !== 0,
    underline: (fontStyle & 4) !== 0,
  };
}

/**
 * Highlights a hunk one line at a time, so each line keeps its diff row.
 * The caller renders the tokens with the theme variables from markdown.css.
 */
export async function loadLineHighlighter(
  lang: BundledLanguage,
): Promise<(lines: readonly string[]) => readonly (readonly CodeToken[])[]> {
  const highlighter = await getSingletonHighlighter({
    themes: Object.values(THEMES),
    langs: [lang],
    engine: createJavaScriptRegexEngine(),
  });
  return (lines) => {
    const tokens = highlighter.codeToTokensWithThemes(lines.join("\n"), {
      lang,
      themes: THEMES,
    });
    return lines.map((_, index) => (tokens[index] ?? []).map(toCodeToken));
  };
}
