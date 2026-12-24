<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { CircleX, Copy, LoaderCircle } from "@lucide/vue";

import { backend } from "@/api";
import type { Account, SignInPrompt, SignInTarget } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import { accountErrorInfo } from "@/lib/accountErrors";
import {
  CODE_TEXT,
  CODE_TITLE,
  COPIED_TEXT,
  COPY_FAILED_TEXT,
  READ_ONLY_TEXT,
  WELCOME_TEXT,
  WELCOME_TITLE,
  codeGroups,
} from "@/lib/signIn";
import { useAccountsStore } from "@/stores/accounts";
import { useToastStore } from "@/stores/toast";

interface Props {
  target: SignInTarget;
  layout?: "welcome" | "dialog";
  autoStart?: boolean;
  allowCancel?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  layout: "welcome",
  autoStart: false,
  allowCancel: undefined,
});

const emit = defineEmits<{
  "signed-in": [account: Account];
  cancel: [];
}>();

type Phase =
  | { readonly kind: "start" }
  | { readonly kind: "starting" }
  | { readonly kind: "code"; readonly prompt: SignInPrompt }
  | { readonly kind: "error"; readonly message: string; readonly retryable: boolean };

type Handoff = "none" | "copied" | "copy_failed";

const accounts = useAccountsStore();
const toast = useToastStore();
const phase = ref<Phase>({ kind: "start" });
const handoff = ref<Handoff>("none");
const opened = ref(false);
let attemptId = 0;
let active = false;

const showCancel = computed<boolean>(
  () => props.allowCancel ?? props.layout === "welcome",
);

const groups = computed<string[]>(() =>
  phase.value.kind === "code" ? codeGroups(phase.value.prompt.user_code) : [],
);

const handoffText = computed<string>(() => {
  if (handoff.value === "copied") return COPIED_TEXT;
  if (handoff.value === "copy_failed") return COPY_FAILED_TEXT;
  return "";
});

const heading = computed<string>(() =>
  phase.value.kind === "code" ? CODE_TITLE : WELCOME_TITLE,
);

const subtitle = computed<string>(() => {
  if (phase.value.kind !== "code") return WELCOME_TEXT;
  return handoffText.value.length > 0 ? handoffText.value : CODE_TEXT;
});

async function start(): Promise<void> {
  const id = ++attemptId;
  active = true;
  handoff.value = "none";
  opened.value = false;
  phase.value = { kind: "starting" };
  try {
    const account = await accounts.signIn(props.target, (prompt) => {
      if (id !== attemptId) return;
      phase.value = { kind: "code", prompt };
    });
    if (id !== attemptId) return;
    active = false;
    emit("signed-in", account);
  } catch (error) {
    if (id !== attemptId) return;
    active = false;
    const info = accountErrorInfo(error);
    if (info === null) {
      phase.value = { kind: "start" };
      return;
    }
    phase.value = {
      kind: "error",
      message: info.message,
      retryable: info.retryable,
    };
  }
}

async function copyAndOpen(): Promise<void> {
  const current = phase.value;
  if (current.kind !== "code") return;
  opened.value = true;
  try {
    await navigator.clipboard.writeText(current.prompt.user_code);
    handoff.value = "copied";
  } catch {
    handoff.value = "copy_failed";
  }
  try {
    await backend.openUrl(current.prompt.verification_uri);
  } catch {
    toast.show("Couldn't open GitHub.", { variant: "danger" });
  }
}

async function cancel(): Promise<void> {
  attemptId += 1;
  active = false;
  phase.value = { kind: "start" };
  handoff.value = "none";
  opened.value = false;
  await accounts.cancelSignIn();
  emit("cancel");
}

onBeforeUnmount(() => {
  if (!active) return;
  attemptId += 1;
  active = false;
  void accounts.cancelSignIn();
});

onMounted(() => {
  if (props.autoStart) void start();
});
</script>

<template>
  <div class="sign-in" :class="`sign-in--${layout}`">
    <template v-if="layout === 'welcome'">
      <h1 class="welcome__title">{{ heading }}</h1>
      <p class="welcome__text" aria-live="polite">{{ subtitle }}</p>
    </template>
    <p
      v-else-if="phase.kind === 'code' && handoffText.length > 0"
      class="welcome__text sign-in__handoff"
      role="status"
    >
      {{ handoffText }}
    </p>

    <div class="welcome__act">
      <template v-if="phase.kind === 'start' || phase.kind === 'starting'">
        <PRismButton
          v-if="layout === 'welcome' || phase.kind === 'start'"
          variant="primary"
          :size="layout === 'welcome' ? 'lg' : 'md'"
          :disabled="phase.kind === 'starting'"
          :aria-busy="phase.kind === 'starting'"
          @click="start"
        >
          Sign in with GitHub
        </PRismButton>
        <span v-else class="waiting-line" role="status" aria-live="polite">
          <LoaderCircle class="icon icon--sm sign-in__spinner" aria-hidden="true" />
          Getting a code from GitHub
        </span>
        <p v-if="layout === 'welcome'" class="welcome__small">{{ READ_ONLY_TEXT }}</p>
      </template>

      <template v-else-if="phase.kind === 'code'">
        <div
          class="code"
          role="group"
          :aria-label="`Code to enter on GitHub: ${phase.prompt.user_code}`"
        >
          <template v-for="(group, groupIndex) in groups" :key="groupIndex">
            <i v-if="groupIndex > 0" aria-hidden="true">-</i>
            <span
              v-for="(character, characterIndex) in group.split('')"
              :key="characterIndex"
              aria-hidden="true"
            >{{ character }}</span>
          </template>
        </div>
        <PRismButton
          variant="primary"
          :size="layout === 'welcome' ? 'lg' : 'md'"
          @click="copyAndOpen"
        >
          <Copy class="icon icon--sm" aria-hidden="true" />
          {{ opened ? "Open GitHub again" : "Copy the code and open GitHub" }}
        </PRismButton>
        <span class="waiting-line" role="status" aria-live="polite">
          <LoaderCircle class="icon icon--sm sign-in__spinner" aria-hidden="true" />
          Waiting for you to approve it on GitHub
        </span>
        <PRismButton v-if="showCancel" variant="ghost" size="sm" @click="cancel">
          Cancel
        </PRismButton>
      </template>

      <template v-else>
        <div class="callout callout--danger" role="alert">
          <CircleX class="icon" aria-hidden="true" />
          <span>{{ phase.message }}</span>
        </div>
        <PRismButton
          v-if="phase.retryable"
          variant="primary"
          :size="layout === 'welcome' ? 'lg' : 'md'"
          @click="start"
        >
          Try again
        </PRismButton>
      </template>
    </div>
  </div>
</template>

<style scoped>
.icon {
  width: 16px;
  height: 16px;
  flex: none;
  stroke: currentColor;
  fill: none;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.icon--sm {
  width: 14px;
  height: 14px;
}

.sign-in {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
}

.sign-in--dialog {
  width: 100%;
  text-align: center;
}

.welcome__title {
  font-size: var(--fs-24);
  line-height: 1.25;
  font-weight: 600;
  color: var(--text-strong);
  text-wrap: balance;
}

.welcome__text {
  margin-top: 8px;
  font-size: var(--fs-13);
  line-height: 1.55;
  color: var(--text-mute);
  text-wrap: pretty;
}

.sign-in__handoff {
  margin-bottom: 4px;
}

.welcome__act {
  margin-top: 24px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 14px;
  width: 100%;
}

.sign-in--dialog .welcome__act {
  margin-top: 18px;
}

.welcome__small {
  font-size: var(--fs-11);
  line-height: 1.55;
  color: var(--text-faint);
  text-wrap: pretty;
  max-width: 400px;
}

.code {
  display: flex;
  gap: 6px;
  font-family: var(--font-mono);
  font-size: var(--fs-24);
  font-weight: 600;
  line-height: 1;
  color: var(--text-strong);
}

.code span {
  width: 38px;
  height: 50px;
  display: grid;
  place-items: center;
  border-radius: var(--r-3);
  background: var(--bg-3);
  border: 1px solid var(--border-2);
}

.code i {
  align-self: center;
  font-style: normal;
  color: var(--text-faint);
  padding: 0 2px;
}

.waiting-line {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: var(--fs-12);
  color: var(--text-mute);
}

.sign-in__spinner {
  animation: sign-in-spin 1.1s linear infinite;
}

.callout {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 12px;
  border-radius: var(--r-3);
  font-size: var(--fs-12);
  line-height: 1.45;
  background: var(--warning-bg);
  color: var(--text);
  text-align: left;
  width: 100%;
}

.callout > .icon {
  color: var(--warning);
}

.callout--danger {
  background: var(--danger-bg);
}

.callout--danger > .icon {
  color: var(--danger);
}

@keyframes sign-in-spin {
  to {
    transform: rotate(360deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .sign-in__spinner {
    animation: none;
  }
}
</style>
