<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from "vue";

import {
  languageForPath,
  loadLineHighlighter,
  type CodeToken,
} from "@/lib/highlighter";

const props = defineProps<{
  hunk: string;
  path: string;
}>();

const showAll = ref(false);
const tokens = ref<readonly (readonly CodeToken[])[] | null>(null);
let loader: ((lines: readonly string[]) => readonly (readonly CodeToken[])[]) | null = null;
let loadGeneration = 0;
let disposed = false;

const allLines = computed<readonly string[]>(() => {
  const trimmed = props.hunk.replace(/\n$/, "");
  return trimmed === "" ? [] : trimmed.split("\n");
});

const visibleLines = computed<readonly string[]>(() =>
  allLines.value.length > 8 && !showAll.value ? allLines.value.slice(-8) : allLines.value,
);

const hiddenCount = computed<number>(() => Math.max(0, allLines.value.length - 8));

function refreshTokens(): void {
  if (loader === null) {
    tokens.value = null;
    return;
  }
  tokens.value = loader(visibleLines.value);
}

async function loadForPath(path: string): Promise<void> {
  const generation = ++loadGeneration;
  const language = languageForPath(path);
  if (language === null) {
    loader = null;
    tokens.value = null;
    return;
  }
  try {
    const loaded = await loadLineHighlighter(language);
    if (disposed || generation !== loadGeneration) return;
    loader = loaded;
    refreshTokens();
  } catch {
    if (generation === loadGeneration) {
      loader = null;
      tokens.value = null;
    }
  }
}

watch(
  () => props.path,
  (path) => {
    void loadForPath(path);
  },
  { immediate: true },
);

watch(visibleLines, () => {
  refreshTokens();
});

onBeforeUnmount(() => {
  disposed = true;
});

function lineClass(line: string): string {
  if (line.startsWith("+")) return "a";
  if (line.startsWith("-")) return "d";
  return "";
}

function tokenStyle(token: CodeToken): Record<string, string> {
  const style: Record<string, string> = {};
  if (token.light !== null) style["--shiki-light"] = token.light;
  if (token.dark !== null) style["--shiki-dark"] = token.dark;
  if (token.italic) style["font-style"] = "italic";
  if (token.bold) style["font-weight"] = "600";
  if (token.underline) style["text-decoration"] = "underline";
  return style;
}
</script>

<template>
  <div v-if="allLines.length > 0" class="hunk-wrap">
    <button
      v-if="hiddenCount > 0"
      type="button"
      class="hunk__toggle"
      :aria-expanded="showAll"
      @click="showAll = !showAll"
    >
      {{ showAll ? "Show fewer lines" : "Show more lines" }}
    </button>
    <pre class="hunk"><div
      v-for="(line, lineIndex) in visibleLines"
      :key="lineIndex"
      :class="lineClass(line)"
    ><template v-if="tokens !== null && tokens[lineIndex] !== undefined"><span
      v-for="(token, tokenIndex) in tokens[lineIndex]"
      :key="tokenIndex"
      class="hunk__token"
      :style="tokenStyle(token)"
    >{{ token.text }}</span></template><template v-else>{{ line }}</template></div></pre>
  </div>
</template>

<style scoped>
.hunk-wrap {
  border-block: 1px solid var(--border-1);
}

.hunk {
  margin: 0;
  padding: 7px 0;
  background: var(--bg-0);
  border: 0;
  font: var(--fs-11)/1.6 var(--font-mono);
  overflow-x: auto;
  color: var(--text);
}

:global(:root[data-theme="light"]) .hunk {
  background: var(--bg-1);
}

.hunk div {
  padding: 0 11px;
  white-space: pre;
}

.hunk .a {
  background: var(--success-bg);
}

.hunk .d {
  background: var(--danger-bg);
}

.hunk__toggle {
  display: block;
  width: 100%;
  height: 24px;
  border: 0;
  border-bottom: 1px solid var(--border-1);
  background: var(--bg-2);
  color: var(--text-mute);
  font: 500 var(--fs-10) var(--font-sans);
  cursor: pointer;
  text-align: center;
}

.hunk__toggle:hover {
  color: var(--text);
  background: var(--bg-3);
}
</style>
