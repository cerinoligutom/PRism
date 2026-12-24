<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from "vue";
import { Copy, ExternalLink, LoaderCircle } from "@lucide/vue";

import type { Account, SignInPrompt, SignInTarget } from "@/api/types";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import { useOpenLink } from "@/composables/useOpenLink";
import { accountErrorInfo } from "@/lib/accountErrors";
import { detectOs } from "@/lib/platform";
import {
  CODE_LEAD,
  CODE_TEXT,
  CODE_TITLE,
  COPIED_TEXT,
  COPY_FAILED_TEXT,
  WELCOME_TEXT,
  WELCOME_TITLE,
  codeGroups,
  readOnlyText,
} from "@/lib/signIn";
import { useAccountsStore } from "@/stores/accounts";

interface Props {
  target: SignInTarget;
  layout?: "welcome" | "dialog";
  autoStart?: boolean;
}

const props = withDefaults(defineProps<Props>(), {
  layout: "welcome",
  autoStart: false,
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
const { openLink } = useOpenLink();
const readOnly = readOnlyText(detectOs());
const phase = ref<Phase>({ kind: "start" });
const handoff = ref<Handoff>("none");
const opened = ref(false);
const root = ref<HTMLElement | null>(null);
const actions = useTemplateRef<HTMLElement>("actions");
let attemptId = 0;
let active = false;

const canRetry = computed<boolean>(
  () => phase.value.kind === "error" && phase.value.retryable,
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
  await openLink(current.prompt.verification_uri);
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

function focusNextStep(): void {
  const foot = root.value?.closest(".dialog")?.querySelector(".dialog__foot");
  const next =
    actions.value?.querySelector("button") ??
    foot?.querySelector<HTMLButtonElement>(".btn-primary") ??
    foot?.querySelector("button");
  next?.focus();
}

/** Every step replaces the button of the one before, which had the focus. */
watch(
  () => phase.value.kind,
  focusNextStep,
  { flush: "post" },
);

onBeforeUnmount(() => {
  if (!active) return;
  attemptId += 1;
  active = false;
  void accounts.cancelSignIn();
});

onMounted(() => {
  if (props.autoStart) void start();
});

defineExpose({ start, canRetry });
</script>

<template>
  <div ref="root" class="sign-in" :class="`sign-in--${layout}`">
    <template v-if="layout === 'welcome'">
      <h1 class="welcome__title">{{ heading }}</h1>
      <p class="welcome__text" aria-live="polite">{{ subtitle }}</p>
    </template>
    <p v-else-if="phase.kind === 'code'" class="welcome__text sign-in__lead" role="status">
      {{ handoffText || CODE_LEAD }}
    </p>

    <div ref="actions" class="welcome__act">
      <template v-if="phase.kind === 'start' || phase.kind === 'starting'">
        <PRismButton
          v-if="layout === 'welcome' || phase.kind === 'start'"
          variant="primary"
          :size="layout === 'welcome' ? 'lg' : 'md'"
          :disabled="phase.kind === 'starting'"
          :aria-busy="phase.kind === 'starting'"
          @click="start"
        >
          <LoaderCircle
            v-if="phase.kind === 'starting'"
            class="icon icon--sm icon--spin"
            aria-hidden="true"
          />
          Sign in with GitHub
        </PRismButton>
        <span v-else class="waiting-line" role="status" aria-live="polite">
          <LoaderCircle class="icon icon--sm icon--spin" aria-hidden="true" />
          Getting a code from GitHub
        </span>
        <p v-if="layout === 'welcome'" class="welcome__small">{{ readOnly }}</p>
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
          <Copy v-if="!opened" class="icon icon--sm" aria-hidden="true" />
          {{ opened ? "Open GitHub again" : "Copy the code and open GitHub" }}
          <ExternalLink v-if="opened" class="icon icon--xs" aria-hidden="true" />
        </PRismButton>
        <span class="waiting-line" role="status" aria-live="polite">
          <LoaderCircle class="icon icon--sm icon--spin" aria-hidden="true" />
          Waiting for you to approve it on GitHub
        </span>
        <PRismButton v-if="layout === 'welcome'" variant="ghost" size="sm" @click="cancel">
          Cancel
        </PRismButton>
      </template>

      <template v-else>
        <PRismCallout variant="danger" class="sign-in__callout" role="alert">
          {{ phase.message }}
        </PRismCallout>
        <PRismButton
          v-if="layout === 'welcome' && phase.retryable"
          variant="primary"
          size="lg"
          @click="start"
        >
          Try again
        </PRismButton>
      </template>
    </div>
  </div>
</template>

<style scoped>
.sign-in {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
}

.sign-in--dialog {
  width: 100%;
  align-items: stretch;
  text-align: left;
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

.sign-in__lead {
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

.sign-in--dialog .welcome__text {
  margin-top: 0;
  font-size: var(--fs-12);
  text-align: left;
}

.sign-in--dialog .welcome__act {
  margin-top: 18px;
}

.sign-in--dialog .welcome__act:has(.sign-in__callout) {
  margin-top: 0;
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

.sign-in__callout {
  width: 100%;
  text-align: left;
}
</style>
