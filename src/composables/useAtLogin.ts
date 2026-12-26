import { onBeforeUnmount, onMounted, ref, type Ref } from "vue";

import { backend } from "@/api";
import type { AtLogin } from "@/api/types";
import { useToastStore } from "@/stores/toast";

export interface AtLoginControl {
  /** `null` until the system has answered once. */
  readonly state: Ref<AtLogin | null>;
  set: (on: boolean) => Promise<void>;
  openSettings: () => Promise<void>;
}

export function useAtLogin(): AtLoginControl {
  const state = ref<AtLogin | null>(null);
  const toast = useToastStore();
  let latest = 0;

  async function refresh(): Promise<void> {
    const ticket = ++latest;
    try {
      const answer = await backend.getAtLogin();
      if (ticket === latest) state.value = answer;
    } catch {
      // Keep the last answer the system gave.
    }
  }

  async function set(on: boolean): Promise<void> {
    const ticket = ++latest;
    try {
      const answer = await backend.setAtLogin(on);
      if (ticket === latest) state.value = answer;
    } catch {
      toast.show("Couldn't change whether PRism opens when you log in.", {
        variant: "danger",
      });
    }
  }

  async function openSettings(): Promise<void> {
    try {
      await backend.openLoginSettings();
    } catch {
      toast.show("Couldn't open System Settings.", { variant: "danger" });
    }
  }

  function onFocus(): void {
    void refresh();
  }

  onMounted(() => {
    void refresh();
    window.addEventListener("focus", onFocus);
  });

  onBeforeUnmount(() => {
    window.removeEventListener("focus", onFocus);
  });

  return { state, set, openSettings };
}
