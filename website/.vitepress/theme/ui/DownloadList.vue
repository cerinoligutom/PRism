<script setup lang="ts">
import { withBase } from "vitepress";
import { data as release } from "../../data/release.data";
import type { DownloadFile, DownloadKind } from "../../../../scripts/lib/downloads";

interface DownloadLink {
  readonly label: string;
  readonly kind: DownloadKind;
  readonly extension: string;
}

interface SystemColumn {
  readonly title: string;
  readonly requirement: string;
  readonly why?: string;
  readonly links: readonly DownloadLink[];
}

const SYSTEMS: readonly SystemColumn[] = [
  {
    title: "macOS",
    requirement: "13.3 or later. Signed, and checked by Apple.",
    links: [
      { label: "Apple silicon", kind: "macos-arm", extension: ".dmg" },
      { label: "Intel", kind: "macos-intel", extension: ".dmg" },
    ],
  },
  {
    title: "Windows",
    requirement: "10 or later.",
    why: "Why Windows warns you",
    links: [
      { label: "For you alone", kind: "windows-user", extension: ".exe" },
      { label: "For everyone on the computer", kind: "windows-all", extension: ".msi" },
    ],
  },
  {
    title: "Linux",
    requirement: "Ubuntu 24.04, Debian 13, Fedora 40 or later.",
    links: [
      { label: "Ubuntu and Debian", kind: "linux-deb", extension: ".deb" },
      { label: "Fedora", kind: "linux-rpm", extension: ".rpm" },
      { label: "Any other", kind: "linux-appimage", extension: "AppImage" },
    ],
  },
];

const whyWindows = withBase("/docs/install#windows");

function sizeInMb(file: DownloadFile): number {
  return Math.round(file.bytes / 1_000_000);
}
</script>

<template>
  <div class="downloads">
    <div class="get">
      <div v-for="system in SYSTEMS" :key="system.title" class="get__system">
        <h3 class="get__title">{{ system.title }}</h3>
        <p class="get__requirement">
          {{ system.requirement
          }}<template v-if="system.why"
            >{{ " " }}<a class="get__why" :href="whyWindows">{{ system.why }}</a></template
          >
        </p>
        <ul class="get__files">
          <li v-for="link in system.links" :key="link.kind">
            <a class="get__file" :href="release.files[link.kind].url">
              <span>{{ link.label }}</span
              ><span>{{ link.extension }}, {{ sizeInMb(release.files[link.kind]) }} MB</span>
            </a>
          </li>
        </ul>
      </div>
    </div>
  </div>
</template>

<style scoped>
.downloads {
  container-type: inline-size;
  container-name: downloads;
}

.get {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  margin-top: 2rem;
  border-top: 1px solid var(--border-2);
}

.get__system {
  padding: 1.75rem 2rem 0 0;
}

.get__system + .get__system {
  padding-left: 2rem;
  border-left: 1px solid var(--border-1);
}

.get__title {
  font-size: 1.5rem;
  letter-spacing: -0.02em;
  font-weight: 700;
  line-height: 1.55;
}

.get__requirement {
  font-size: 0.9375rem;
  color: var(--text-faint);
  margin-top: 0.2rem;
}

.get__why {
  text-decoration: underline;
  text-underline-offset: 0.2em;
}

.get__files {
  margin-top: 1.25rem;
  display: grid;
  gap: 0.3rem;
  padding: 0;
  list-style: none;
}

.get__file {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.55rem 0;
  font-weight: 560;
  color: var(--text-strong);
  text-decoration: none;
  font-size: 1.0625rem;
}

.get__file:hover span:first-child {
  text-decoration: underline;
  text-underline-offset: 0.25em;
}

.get__file span:last-child {
  color: var(--text-faint);
  font-weight: 400;
  font-size: 0.875rem;
}

@media (max-width: 40rem) {
  .get__file {
    font-size: 1rem;
  }
}

/* The home page's wrap is 55.8rem wide at the 62rem window breakpoint. */
@container downloads (max-width: 55.8rem) {
  .get {
    grid-template-columns: minmax(0, 1fr);
  }

  .get__system,
  .get__system + .get__system {
    padding: 1.5rem 0;
    border-left: 0;
  }

  .get__system + .get__system {
    border-top: 1px solid var(--border-1);
  }
}
</style>
