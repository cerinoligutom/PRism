<script setup lang="ts">
/**
 * One sign-in attempt. Mounting starts it and unmounting cancels it, so a host
 * renders this only while someone is signing in.
 */
import { onBeforeUnmount, onMounted, ref, useId } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";

import PRismButton from "@/components/ui/PRismButton.vue";
import {
  useAccountsStore,
  type Account,
  type SignInPrompt,
  type SignInTarget,
} from "@/stores/accounts";

interface Props {
  target: SignInTarget;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  success: [account: Account];
  /** The host should unmount this, which stops the sign-in. */
  cancel: [];
}>();

type SignInState =
  | { readonly kind: "starting" }
  | { readonly kind: "waiting"; readonly prompt: SignInPrompt }
  | { readonly kind: "failed"; readonly message: string };

const accountsStore = useAccountsStore();
const codeId = useId();
const state = ref<SignInState>({ kind: "starting" });
/** How the last "Copy code and open GitHub" went. */
const handoffNote = ref("");

// Every state has different buttons, so keyboard focus has to be moved along.
const vFocus = { mounted: (el: HTMLElement) => el.focus() };

async function start(): Promise<void> {
  state.value = { kind: "starting" };
  handoffNote.value = "";
  try {
    const account = await accountsStore.signIn(props.target, (prompt) => {
      state.value = { kind: "waiting", prompt };
    });
    if (account === null) emit("cancel");
    else emit("success", account);
  } catch (err) {
    state.value = {
      kind: "failed",
      message: err instanceof Error ? err.message : "Couldn't sign in.",
    };
  }
}

async function copyCodeAndOpen(prompt: SignInPrompt): Promise<void> {
  try {
    await navigator.clipboard.writeText(prompt.user_code);
    handoffNote.value = "Code copied. Paste it on the page that opened.";
  } catch {
    handoffNote.value = "Couldn't copy the code, so type it on the page that opened.";
  }
  try {
    await openUrl(prompt.verification_uri);
  } catch {
    handoffNote.value = `Couldn't open your browser. Go to ${prompt.verification_uri} and enter the code.`;
  }
}

onMounted(start);
onBeforeUnmount(() => {
  void accountsStore.cancelSignIn();
});
</script>

<template>
  <div class="flex flex-col gap-5">
    <div v-if="state.kind === 'waiting'" class="flex flex-col items-center gap-3 text-center text-balance">
      <p class="text-fg-mute">Enter this code on GitHub to approve PRism.</p>
      <p :id="codeId" class="font-mono text-3xl tracking-widest text-fg-strong select-all">
        {{ state.prompt.user_code }}
      </p>
      <PRismButton
        v-focus
        variant="primary"
        size="lg"
        :aria-describedby="codeId"
        @click="copyCodeAndOpen(state.prompt)"
      >
        Copy code and open GitHub
      </PRismButton>
      <div role="status" class="text-fg-mute empty:-mt-3">{{ handoffNote }}</div>
    </div>

    <p v-else-if="state.kind === 'failed'" role="alert" class="text-danger">
      {{ state.message }}
    </p>

    <div class="flex items-center justify-end gap-2">
      <span v-if="state.kind !== 'failed'" class="mr-auto flex items-center gap-2 text-fg-mute">
        <span class="dot dot-info dot-pulse" aria-hidden="true"></span>
        {{ state.kind === "starting" ? "Getting a code from GitHub…" : "Waiting for your approval…" }}
      </span>
      <PRismButton @click="emit('cancel')">Cancel</PRismButton>
      <PRismButton v-if="state.kind === 'failed'" v-focus variant="primary" @click="start">
        Try again
      </PRismButton>
    </div>
  </div>
</template>
