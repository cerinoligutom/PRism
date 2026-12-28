<script setup lang="ts">
import { Search } from "@lucide/vue";
import { useSiteSearch } from "./useSearch";

const {
  query,
  results,
  active,
  activeResultId,
  showNothing,
  pageOf,
  open,
  close,
  onClose,
  onDialogClick,
  choose,
  setActive,
  onInputKeydown,
} = useSiteSearch();

defineExpose({ open });
</script>

<template>
  <dialog
    ref="dialog"
    class="search needs-js"
    aria-label="Search the docs"
    @click="onDialogClick"
    @cancel.prevent="close"
    @close="onClose"
  >
    <div class="search__panel">
      <div class="search__field">
        <Search class="i search__icon" aria-hidden="true" />
        <input
          ref="input"
          v-model="query"
          class="search__input"
          type="search"
          role="combobox"
          aria-label="Search the docs"
          aria-autocomplete="list"
          aria-controls="site-search-results"
          :aria-expanded="results.length > 0 ? 'true' : 'false'"
          :aria-activedescendant="activeResultId"
          autocomplete="off"
          autocapitalize="off"
          spellcheck="false"
          placeholder="Search the docs"
          @keydown="onInputKeydown"
        />
        <kbd class="search__esc" aria-hidden="true">esc</kbd>
      </div>
      <ul
        v-show="results.length > 0"
        id="site-search-results"
        ref="resultsList"
        class="search__results"
        role="listbox"
        aria-label="Results"
      >
        <li
          v-for="(hit, position) in results"
          :id="`site-search-option-${position}`"
          :key="hit.id"
          class="search__option"
          :class="{ 'search__option--active': position === active }"
          role="option"
          :aria-selected="position === active ? 'true' : 'false'"
          @click="choose(hit)"
          @mouseenter="setActive(position)"
        >
          <span v-if="pageOf(hit) !== ''" class="search__page">{{ pageOf(hit) }}</span>
          <span class="search__title">{{ hit.title }}</span>
        </li>
      </ul>
      <div role="status">
        <p v-if="showNothing" class="search__nothing">Nothing found for "{{ query.trim() }}"</p>
      </div>
    </div>
  </dialog>
</template>

<style scoped>
.search {
  inset: 12vh auto auto 50%;
  translate: -50% 0;
  width: min(calc(100% - 2 * var(--edge)), 40rem);
  max-width: none;
  max-height: min(70vh, 34rem);
  margin: 0;
  padding: 0;
  border: 1px solid var(--border-2);
  border-radius: 10px;
  background: var(--bg-1);
  color: var(--text);
  box-shadow: var(--shadow-3);
  overflow: hidden;
  opacity: 0;
  transition:
    opacity 0.12s var(--settle),
    scale 0.12s var(--settle),
    display 0.12s var(--settle),
    overlay 0.12s var(--settle);
  transition-behavior: allow-discrete;
}

.search[open] {
  opacity: 1;
  transition-duration: 0.16s;
}

.search::backdrop {
  background: var(--bg-overlay);
  opacity: 0;
  transition:
    opacity 0.12s var(--settle),
    display 0.12s var(--settle),
    overlay 0.12s var(--settle);
  transition-behavior: allow-discrete;
}

.search[open]::backdrop {
  opacity: 1;
  transition-duration: 0.16s;
}

@starting-style {
  .search[open],
  .search[open]::backdrop {
    opacity: 0;
  }
}

@media (prefers-reduced-motion: no-preference) {
  .search { scale: 0.98; }
  .search[open] { scale: 1; }

  @starting-style {
    .search[open] { scale: 0.98; }
  }
}

.search__panel {
  display: flex;
  flex-direction: column;
  max-height: inherit;
}

.search__field {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  flex: none;
  height: 3.25rem;
  padding: 0 0.9rem;
  border-bottom: 1px solid var(--border-1);
}

.search__icon {
  color: var(--text-faint);
}

.search__input {
  flex: 1;
  min-width: 0;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--text-strong);
  font: inherit;
  font-size: 1rem;
  outline: none;
}

.search__input::placeholder {
  color: var(--text-faint);
}

.search__esc {
  flex: none;
}

/* A phone with larger text: the room is for what's typed. */
@media (width < 20rem) {
  .search__esc {
    display: none;
  }
}

.search__results {
  min-height: 0;
  margin: 0;
  padding: 0.35rem;
  overflow-y: auto;
  list-style: none;
}

.search__option {
  display: flex;
  flex-direction: column;
  gap: 0.1rem;
  padding: 0.55rem 0.75rem;
  border-radius: 6px;
  cursor: pointer;
}

.search__option--active {
  background: var(--bg-3);
}

.search__page {
  font-size: 0.8125rem;
  color: var(--text-faint);
}

.search__title {
  font-size: 0.9375rem;
  font-weight: 560;
  color: var(--text-strong);
}

.search__nothing {
  margin: 0;
  padding: 1rem 1.1rem 1.2rem;
  font-size: 0.9375rem;
  color: var(--text-faint);
}
</style>
