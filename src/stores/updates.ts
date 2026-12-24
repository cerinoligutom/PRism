import { defineStore } from "pinia";
import { computed, ref } from "vue";

import { backend } from "@/api";
import type { Update } from "@/api/types";
import { nowSeconds } from "@/lib/format";

export const UPDATE_CHECK_FAILED_MESSAGE =
  "Couldn't check for updates. Try again later.";
export const UPDATE_INSTALL_FAILED_MESSAGE =
  "Couldn't install the update. Try again, or download it from GitHub.";
export const PRISM_RELEASES_URL = "https://github.com/cerinoligutom/PRism/releases";

export type UpdateState =
  | { readonly kind: "nothing" }
  | { readonly kind: "checking" }
  | { readonly kind: "up_to_date"; readonly since: number }
  | { readonly kind: "available"; readonly update: Update; readonly since: number }
  | { readonly kind: "installing"; readonly update: Update; readonly since: number }
  | { readonly kind: "check_failed"; readonly message: string }
  | {
      readonly kind: "install_failed";
      readonly update: Update;
      readonly since: number;
      readonly message: string;
    };

export const useUpdatesStore = defineStore("updates", () => {
  const state = ref<UpdateState>({ kind: "nothing" });
  let stopListener: (() => void) | null = null;

  const availableVersion = computed<string | null>(() => {
    switch (state.value.kind) {
      case "available":
      case "installing":
      case "install_failed":
        return state.value.update.version;
      default:
        return null;
    }
  });

  const currentUpdate = computed<Update | null>(() => {
    switch (state.value.kind) {
      case "available":
      case "installing":
      case "install_failed":
        return state.value.update;
      default:
        return null;
    }
  });

  const installing = computed<boolean>(() => state.value.kind === "installing");

  function start(): void {
    if (stopListener !== null) return;
    stopListener = backend.on("update-available", (update) => {
      if (state.value.kind === "installing") return;
      state.value = { kind: "available", update, since: nowSeconds() };
    });
  }

  function stop(): void {
    stopListener?.();
    stopListener = null;
  }

  async function check(): Promise<void> {
    if (state.value.kind === "checking" || state.value.kind === "installing") {
      return;
    }
    state.value = { kind: "checking" };
    try {
      const update = await backend.checkForUpdate();
      const since = nowSeconds();
      state.value =
        update === null
          ? { kind: "up_to_date", since }
          : { kind: "available", update, since };
    } catch {
      state.value = { kind: "check_failed", message: UPDATE_CHECK_FAILED_MESSAGE };
    }
  }

  async function install(): Promise<void> {
    const current = state.value;
    if (current.kind === "installing") return;
    if (current.kind !== "available" && current.kind !== "install_failed") return;
    const update = current.update;
    const since = current.since;
    state.value = { kind: "installing", update, since };
    try {
      await backend.installUpdate();
    } catch {
      state.value = {
        kind: "install_failed",
        update,
        since,
        message: UPDATE_INSTALL_FAILED_MESSAGE,
      };
    }
  }

  return {
    state,
    availableVersion,
    currentUpdate,
    installing,
    start,
    stop,
    check,
    install,
  };
});
