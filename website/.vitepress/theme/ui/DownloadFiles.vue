<script setup lang="ts">
import { Download as DownloadIcon } from "@lucide/vue";
import type { DownloadFile, DownloadKind } from "../../../../scripts/lib/downloads";
import { data as release } from "../../data/release.data";

export type System = "macos" | "windows" | "linux";

interface Download {
  readonly kind: DownloadKind;
  readonly name: string;
  readonly type: string;
}

defineProps<{ system: System }>();

const DOWNLOADS: Record<System, readonly Download[]> = {
  macos: [
    { kind: "macos-arm", name: "Apple silicon", type: ".dmg" },
    { kind: "macos-intel", name: "Intel", type: ".dmg" },
  ],
  windows: [
    { kind: "windows-user", name: "For you alone", type: ".exe" },
    { kind: "windows-all", name: "For everyone on the computer", type: ".msi" },
  ],
  linux: [
    { kind: "linux-deb", name: "Ubuntu and Debian", type: ".deb" },
    { kind: "linux-rpm", name: "Fedora", type: ".rpm" },
    { kind: "linux-appimage", name: "Any other", type: "AppImage" },
  ],
};

function megabytes(file: DownloadFile): string {
  return `${Math.round(file.bytes / 1_000_000)} MB`;
}
</script>

<template>
  <ul class="files">
    <li v-for="{ kind, name, type } in DOWNLOADS[system]" :key="kind" class="files__item">
      <a class="files__link" :href="release.files[kind].url">
        <span class="files__name">{{ name }}</span>
        <span class="files__facts">
          {{ type }}, {{ megabytes(release.files[kind]) }}
          <DownloadIcon class="i" aria-hidden="true" />
        </span>
      </a>
    </li>
  </ul>
</template>

<style scoped>
.files__link {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.55rem 0;
  color: var(--text-strong);
  font-size: 1.0625rem;
  font-weight: 560;
  text-decoration: none;
}

.files__link:hover .files__name {
  text-decoration: underline;
  text-underline-offset: 0.25em;
}

.files__link:hover .files__facts {
  color: var(--text-strong);
}

.files__facts {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  color: var(--text-faint);
  font-size: 0.875rem;
  font-weight: 400;
  white-space: nowrap;
}

@media (max-width: 40rem) {
  .files__link {
    font-size: 1rem;
  }
}

@media (width < 20rem) {
  .files__link {
    flex-wrap: wrap;
  }
}
</style>
