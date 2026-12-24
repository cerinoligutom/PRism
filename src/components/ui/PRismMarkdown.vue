<script setup lang="ts">
import { computed, ref, watch } from "vue";
import DOMPurify, { type Config as DOMPurifyConfig } from "dompurify";
import { bundledLanguages, type BundledLanguage } from "shiki";

import { backend } from "@/api";
import { useOpenLink } from "@/composables/useOpenLink";
import { useOpenPullRequest } from "@/composables/useOpenPullRequest";
import { nowSeconds } from "@/lib/format";
import { loadHighlighter } from "@/lib/highlighter";
import { imageTokenExpired, shouldReplaceImageHtml } from "@/lib/imageTokens";
import { parsePullRequestUrl, type PullRequestLink } from "@/lib/links";

/**
 * Renders GitHub's pre-rendered HTML safely. Sanitises before rendering,
 * highlights fenced code blocks and routes links through the app; relative
 * links resolve against `url`.
 */

interface Props {
  html?: string | null;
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

const SANITISE_CONFIG: DOMPurifyConfig = {
  ADD_TAGS: ["g-emoji"],
  FORBID_TAGS: ["script", "style", "iframe"],
};

/** Blank lines in markdown become empty paragraphs that only add height. */
function stripEmptyParagraphs(doc: Document): void {
  for (const p of Array.from(doc.querySelectorAll("p"))) {
    const text = p.textContent?.trim() ?? "";
    if (text !== "") continue;
    if (p.querySelector("img, picture, video, audio, iframe, svg, canvas") !== null) {
      continue;
    }
    p.remove();
  }
}

function convertEmailReplies(doc: Document): void {
  for (const toggle of Array.from(doc.querySelectorAll(".email-hidden-toggle"))) {
    const reply = toggle.nextElementSibling;
    if (reply === null || !reply.classList.contains("email-hidden-reply")) continue;
    const details = doc.createElement("details");
    details.className = "email-hidden";
    const summary = doc.createElement("summary");
    summary.textContent = "Quoted email";
    details.appendChild(summary);
    details.appendChild(reply);
    toggle.replaceWith(details);
  }
}

/** Relative links need a full address to open and copy correctly. */
function completeLinks(doc: Document, baseUrl: string | null): void {
  const base = baseUrl ?? "https://github.com";
  for (const anchor of Array.from(doc.querySelectorAll("a[href]"))) {
    const href = anchor.getAttribute("href") ?? "";
    if (href.startsWith("#")) continue;
    try {
      anchor.setAttribute("href", new URL(href, base).href);
    } catch {
      continue;
    }
  }
}

/** Wide tables scroll inside their own wrapper rather than the pane. */
function wrapTables(doc: Document): void {
  for (const table of Array.from(doc.querySelectorAll("table"))) {
    if (table.closest(".js-suggested-changes-blob, .Box-body") !== null) continue;
    const parent = table.parentElement;
    if (parent !== null && parent.classList.contains("prism-markdown__table")) continue;
    const wrapper = doc.createElement("div");
    wrapper.className = "prism-markdown__table";
    table.replaceWith(wrapper);
    wrapper.appendChild(table);
  }
}

function removeMermaidLoaders(doc: Document): void {
  for (const loader of Array.from(doc.querySelectorAll(".js-render-enrichment-loader"))) {
    loader.remove();
  }
}

function cssSize(value: string): string {
  return /^\d+$/.test(value) ? `${value}px` : value;
}

function expiredBox(doc: Document, element: Element): HTMLElement {
  const isVideo = element.localName === "video";
  const box = doc.createElement("span");
  box.className = "prism-markdown__expired";
  if (isVideo) box.classList.add("prism-markdown__expired--video");
  const alt = element.getAttribute("alt") ?? "";
  box.textContent = alt;
  box.setAttribute("role", "img");
  box.setAttribute("aria-label", alt || `${isVideo ? "Video" : "Image"} unavailable`);
  const width = element.getAttribute("width");
  const height = element.getAttribute("height");
  if (width !== null && width !== "") box.style.width = cssSize(width);
  if (height !== null && height !== "") box.style.height = cssSize(height);
  return box;
}

function srcsetHasExpiredToken(srcset: string, now: number): boolean {
  return srcset.split(",").some((candidate) => {
    const url = candidate.trim().split(/\s+/)[0];
    return url !== undefined && url !== "" && imageTokenExpired(url, now);
  });
}

function replaceExpiredMedia(doc: Document, now: number): void {
  for (const source of Array.from(doc.querySelectorAll("source[srcset]"))) {
    const srcset = source.getAttribute("srcset") ?? "";
    if (srcsetHasExpiredToken(srcset, now)) source.remove();
  }
  for (const element of Array.from(doc.querySelectorAll("img[src], video[src]"))) {
    const src = element.getAttribute("src") ?? "";
    if (!imageTokenExpired(src, now)) continue;
    element.replaceWith(expiredBox(doc, element));
  }
}

function sanitiseHtml(html: string, baseUrl: string | null, now: number): string {
  const purified = DOMPurify.sanitize(html, SANITISE_CONFIG);
  const doc = new DOMParser().parseFromString(purified, "text/html");
  stripEmptyParagraphs(doc);
  completeLinks(doc, baseUrl);
  convertEmailReplies(doc);
  wrapTables(doc);
  removeMermaidLoaders(doc);
  replaceExpiredMedia(doc, now);
  return doc.body.innerHTML;
}

const displayedHtml = ref("");
const rootEl = ref<HTMLDivElement | null>(null);
let shown: { readonly html: string; readonly url: string | null; readonly at: number } | null =
  null;

function updateDisplayed(): void {
  const html = props.html ?? "";
  const url = props.url ?? null;
  if (
    shown !== null &&
    shown.url === url &&
    !shouldReplaceImageHtml(shown.html, html, shown.at)
  ) {
    return;
  }
  const now = nowSeconds();
  shown = { html, url, at: now };
  displayedHtml.value = hasHtml.value ? sanitiseHtml(html, url, now) : "";
}

watch([() => props.html, () => props.url], updateDisplayed, { immediate: true });

function isBundledLanguage(key: string): key is BundledLanguage {
  return key in bundledLanguages;
}

function normaliseLang(raw: string): BundledLanguage | null {
  const key = raw.trim().toLowerCase().replace(/^language-/, "");
  if (key === "") return null;
  return isBundledLanguage(key) ? key : null;
}

async function highlightBlocks(root: HTMLElement): Promise<void> {
  for (const pre of Array.from(root.querySelectorAll("pre"))) {
    if (pre.classList.contains("shiki")) continue;

    let langRaw: string | null = null;
    const code = pre.querySelector<HTMLElement>(":scope > code[class*='language-']");
    if (code !== null) {
      const cls = Array.from(code.classList).find((c) => c.startsWith("language-"));
      if (cls !== undefined) langRaw = cls.slice("language-".length);
    }
    if (langRaw === null && pre.parentElement !== null) {
      const cls = Array.from(pre.parentElement.classList).find((c) =>
        c.startsWith("highlight-source-"),
      );
      if (cls !== undefined) langRaw = cls.slice("highlight-source-".length);
    }
    if (langRaw === null) langRaw = pre.getAttribute("lang");
    if (langRaw === null) continue;

    const lang = normaliseLang(langRaw);
    if (lang === null) continue;

    const source = pre.textContent ?? "";
    if (source.trim() === "") continue;

    try {
      const highlight = await loadHighlighter(lang);
      const html = highlight(source);
      const wrapper = pre.parentElement;
      const wrapperIsHighlight =
        wrapper !== null &&
        Array.from(wrapper.classList).some((c) => c.startsWith("highlight"));
      if (wrapperIsHighlight && wrapper !== null) {
        wrapper.outerHTML = html;
      } else {
        pre.outerHTML = html;
      }
    } catch (err) {
      console.warn(`couldn't highlight a ${lang} code block`, err);
    }
  }
}

watch(
  [displayedHtml, rootEl],
  async ([currentHtml, el]) => {
    if (el === null) return;
    if (currentHtml === "") return;
    await highlightBlocks(el);
  },
  { immediate: true, flush: "post" },
);

const openPullRequest = useOpenPullRequest();
const { openLink } = useOpenLink();

async function openInPrism(link: PullRequestLink): Promise<boolean> {
  const key = await backend.findPullRequest(link.owner, link.repo, link.number);
  if (key === null) return false;
  await openPullRequest.open(key);
  return true;
}

// Pull request links PRism knows open in the pane; everything else, and
// modified or middle clicks, opens in the browser.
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
    const link = parsePullRequestUrl(href);
    const toBrowser = event.metaKey || event.ctrlKey || event.button === 1;
    if (link !== null && !toBrowser) {
      let opened = false;
      try {
        opened = await openInPrism(link);
      } catch {
        opened = false;
      }
      if (opened) return;
    }
    await openLink(href);
  } catch {
    // A link that cannot open stays harmless.
  }
}
</script>

<template>
  <div
    v-if="hasHtml"
    ref="rootEl"
    class="prism-markdown"
    @click="onClick"
    @auxclick.middle="onClick"
    v-html="displayedHtml"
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
.prism-markdown--fallback-only,
.prism-markdown--empty {
  margin: 2px 0 0;
}
</style>
