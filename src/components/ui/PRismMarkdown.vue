<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import DOMPurify, { type Config as DOMPurifyConfig } from "dompurify";
import {
  bundledLanguages,
  getSingletonHighlighter,
  type BundledLanguage,
  type Highlighter,
} from "shiki";

/**
 * Renders GitHub's pre-rendered comment HTML safely and consistently.
 *
 * Three branches:
 *   1. `html` populated -> DOMPurify-sanitise + render via `v-html`, then
 *      lazy-highlight fenced code blocks via Shiki against the
 *      `github-light` / `github-dark` dual-theme palette so the same DOM
 *      tracks the app theme via CSS variables.
 *   2. `html` empty + `fallback` populated -> pre-wrap the plain text. Matches
 *      the legacy `.thread-comment__text` / `.review-card__text` behaviour for
 *      rows persisted before ADR 0014's `body_html` columns landed.
 *   3. Both empty -> render the `empty` slot (default: italic muted "No
 *      content." line).
 *
 * Anchor clicks are intercepted via event delegation and routed through
 * Tauri's `openUrl`; relative URLs resolve against the comment's own page, as
 * they do on GitHub. See ADR 0014 and issue #138.
 */

interface Props {
  /** GitHub's `bodyHTML`. Null / empty triggers the fallback branch. */
  html?: string | null;
  /** Plain-text body, rendered with `white-space: pre-wrap` when `html`
   *  is null / empty. Lets legacy rows degrade gracefully. */
  fallback?: string | null;
  /** The comment's address on GitHub, which its relative links start from. */
  url?: string | null;
}

const props = withDefaults(defineProps<Props>(), {
  html: null,
  fallback: null,
  url: null,
});

const HTML_EMPTY = (value: string | null | undefined): boolean =>
  value === null || value === undefined || value.trim() === "";

const hasHtml = computed<boolean>(() => !HTML_EMPTY(props.html));
const hasFallback = computed<boolean>(() => !HTML_EMPTY(props.fallback));

// DOMPurify config. Allow the GitHub-specific custom element + task-list
// inputs; block scripts / styles / iframes / event handlers. The default
// allow-list covers most of what `bodyHTML` produces; adding `g-emoji`
// (and the few attrs it carries) brings emoji shortcodes through.
const SANITISE_CONFIG: DOMPurifyConfig = {
  ADD_TAGS: ["g-emoji"],
  ADD_ATTR: [
    // GitHub emoji custom-element attrs
    "alias",
    "fallback-src",
    "tone",
    // Standard markdown attrs DOMPurify allows by default, listed for clarity
    "class",
    "href",
    "src",
    "alt",
    "title",
    "align",
    "width",
    "height",
    // Task-list checkboxes ship `disabled` + `checked`; DOMPurify allows
    // them on `input` by default but list explicitly so config drift is
    // obvious.
    "disabled",
    "checked",
    "type",
  ],
  FORBID_TAGS: ["script", "style", "iframe"],
  // `RETURN_TRUSTED_TYPE: false` keeps the return value a string so the
  // `v-html` binding can swap it in directly.
};

/**
 * Strip empty `<p>` elements (and `<p><br></p>` / `<p>&nbsp;</p>` variants)
 * from the sanitised HTML. GitHub's `bodyHTML` emits these for double-blank
 * lines in the source markdown; each one eats `line-height` + a margin even
 * with the tightened `--s-1` paragraph spacing. Pruning at the string level
 * (before `v-html` writes the DOM) ensures Vue doesn't re-inject the empty
 * paragraphs on a re-render. Image / media-only paragraphs are preserved.
 */
function stripEmptyParagraphs(doc: Document): void {
  const paras = doc.querySelectorAll("p");
  for (const p of Array.from(paras)) {
    const text = p.textContent?.trim() ?? "";
    if (text !== "") continue;
    if (
      p.querySelector("img, picture, video, audio, iframe, svg, canvas") !==
      null
    ) {
      continue;
    }
    p.remove();
  }
}

/**
 * Give every link its full address. The webview would look for a relative one
 * in PRism, for example when it's opened or copied from the context menu.
 */
function completeLinks(doc: Document): void {
  const base = props.url ?? "https://github.com";
  for (const anchor of Array.from(doc.querySelectorAll("a[href]"))) {
    const href = anchor.getAttribute("href") ?? "";
    if (href.startsWith("#")) continue; // intra-document anchors
    try {
      anchor.setAttribute("href", new URL(href, base).href);
    } catch {
      continue; // not a valid address, so there's nothing to complete
    }
  }
}

const sanitised = computed<string>(() => {
  if (!hasHtml.value) return "";
  // DOMPurify v3 returns `string | TrustedHTML | ...` depending on the
  // RETURN_TRUSTED_TYPE flag. Default (`false`) returns a plain string;
  // narrow via the explicit return type rather than chasing the union
  // each call site.
  const out = DOMPurify.sanitize(props.html ?? "", SANITISE_CONFIG);
  const purified = typeof out === "string" ? out : String(out);
  const doc = new DOMParser().parseFromString(purified, "text/html");
  stripEmptyParagraphs(doc);
  completeLinks(doc);
  return doc.body.innerHTML;
});

// Container element ref used for: (1) anchor click delegation, (2) walking
// `<pre><code>` blocks to highlight with Shiki, (3) listening for the
// theme-change event so the rendered Shiki CSS variable palette updates.
const rootEl = ref<HTMLDivElement | null>(null);

// Track which languages have been requested so we don't redundantly load
// the grammar from the bundled-language registry.
const loadedLangs = new Set<BundledLanguage>();
let highlighter: Highlighter | null = null;

async function ensureHighlighter(): Promise<Highlighter> {
  if (highlighter !== null) return highlighter;
  highlighter = await getSingletonHighlighter({
    themes: ["github-light", "github-dark"],
    langs: [],
  });
  return highlighter;
}

function normaliseLang(raw: string): BundledLanguage | null {
  // GitHub emits `language-foo` on the inner `<code>` element. Map to a
  // bundled language key; return null when unknown so we skip highlight.
  const key = raw.trim().toLowerCase().replace(/^language-/, "");
  if (key === "") return null;
  return key in bundledLanguages ? (key as BundledLanguage) : null;
}

async function highlightBlocks(root: HTMLElement): Promise<void> {
  // GitHub's `bodyHTML` wraps fenced code blocks in any of:
  //   1. `<pre><code class="language-X">...</code></pre>` - markdown-it/marked
  //      shape; the language lives on `<code>`.
  //   2. `<div class="highlight highlight-source-X"><pre>...</pre></div>` -
  //      the canonical GitHub shape; the language lives on the wrapper div
  //      and the `<pre>` carries already-highlighted `<span class="pl-...">`
  //      children that we collapse via `textContent` before re-highlighting.
  //   3. `<pre lang="X">...</pre>` - rarer but seen in some renderers.
  // Walk every `<pre>` in the tree and resolve the language from whichever
  // attribute carries it.
  const pres = root.querySelectorAll<HTMLPreElement>("pre");
  if (pres.length === 0) return;
  const hl = await ensureHighlighter();
  for (const pre of Array.from(pres)) {
    // Skip Shiki output (re-runs of this function on the same DOM).
    if (pre.classList.contains("shiki")) continue;

    let langRaw: string | null = null;
    // Pattern 1: child `<code class="language-X">`.
    const code = pre.querySelector<HTMLElement>(":scope > code[class*='language-']");
    if (code !== null) {
      const cls = Array.from(code.classList).find((c) => c.startsWith("language-"));
      if (cls !== undefined) langRaw = cls.slice("language-".length);
    }
    // Pattern 2: parent `<div class="highlight highlight-source-X">`.
    if (langRaw === null && pre.parentElement !== null) {
      const cls = Array.from(pre.parentElement.classList).find((c) =>
        c.startsWith("highlight-source-"),
      );
      if (cls !== undefined) langRaw = cls.slice("highlight-source-".length);
    }
    // Pattern 3: `<pre lang="X">`.
    if (langRaw === null) {
      langRaw = pre.getAttribute("lang");
    }
    if (langRaw === null) continue;

    const lang = normaliseLang(langRaw);
    if (lang === null) continue;

    if (!loadedLangs.has(lang)) {
      try {
        await hl.loadLanguage(lang);
        loadedLangs.add(lang);
      } catch {
        // Loading a bundled grammar can still fail (network-isolated
        // sandbox, etc.); leave the block as plain code rather than
        // surface the failure to the user.
        continue;
      }
    }

    // `textContent` collapses GitHub's inline `<span class="pl-...">`
    // children to the raw code Shiki re-highlights.
    const source = pre.textContent ?? "";
    if (source.trim() === "") continue;

    try {
      const html = hl.codeToHtml(source, {
        lang,
        themes: { light: "github-light", dark: "github-dark" },
        defaultColor: false,
      });
      // Replace the outermost wrapper so Shiki's `<pre class="shiki">`
      // takes over the surrounding markup. If we're inside a
      // `div.highlight-source-X` wrapper, drop the whole div; otherwise
      // just replace the `<pre>` itself.
      const wrapper = pre.parentElement;
      const wrapperIsHighlight =
        wrapper !== null &&
        Array.from(wrapper.classList).some((c) => c.startsWith("highlight"));
      if (wrapperIsHighlight && wrapper !== null) {
        wrapper.outerHTML = html;
      } else {
        pre.outerHTML = html;
      }
    } catch {
      continue;
    }
  }
}

watch(
  [sanitised, rootEl],
  async ([currentHtml, el]) => {
    if (el === null) return;
    if (currentHtml === "") return;
    await highlightBlocks(el);
  },
  { immediate: true, flush: "post" },
);

// Anchor delegation, for the primary button (`click`) and the middle one
// (`auxclick`). Tauri webviews don't follow same-origin links via the
// browser, and even when they do, opening on the host's default browser is
// the desired behaviour for github.com / mention / ref links.
async function onClick(event: MouseEvent): Promise<void> {
  const target = event.target;
  if (!(target instanceof Element)) return;
  const anchor = target.closest("a");
  if (anchor === null) return;
  const href = anchor.getAttribute("href");
  if (href === null || href === "") return;
  event.preventDefault();
  if (!/^(https?|mailto):/.test(href)) return;
  try {
    await openUrl(href);
  } catch (err) {
    // eslint-disable-next-line no-console
    console.warn("failed to open markdown link", err);
  }
}

onBeforeUnmount(() => {
  // The singleton highlighter is shared across mounts, so nothing per-instance
  // to dispose here. Anchor handler is registered via the template, no manual
  // teardown needed.
});
</script>

<template>
  <div
    v-if="hasHtml"
    ref="rootEl"
    class="prism-markdown"
    @click="onClick"
    @auxclick.middle="onClick"
    v-html="sanitised"
  />
  <div
    v-else-if="hasFallback"
    class="prism-markdown prism-markdown--fallback-only"
  >
    <span class="prism-markdown__fallback">{{ fallback }}</span>
  </div>
  <div v-else class="prism-markdown prism-markdown--empty">
    <slot name="empty">
      <span class="prism-markdown__empty">No content.</span>
    </slot>
  </div>
</template>

<style scoped>
/* Layout-level hooks only — the typography / colour rules live in the
 * global `markdown.css` so a future call site that wants to scope the
 * primitive elsewhere can opt in without duplicating styles. */
.prism-markdown--fallback-only,
.prism-markdown--empty {
  /* Match `.thread-comment__text` / `.review-card__text` margin so a swap
   * doesn't shift the surrounding layout. */
  margin: 2px 0 0;
}
</style>
