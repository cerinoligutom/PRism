<script setup lang="ts">
import { computed, shallowRef, watch } from "vue";
import {
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from "reka-ui";

import GitHubSignIn from "@/components/GitHubSignIn.vue";
import { type Account } from "@/stores/accounts";

interface Props {
  /** When non-null, the dialog opens targeting this account. */
  account: Account | null;
}

const props = defineProps<Props>();

const emit = defineEmits<{
  close: [];
  /** Fired after a successful sign-in so the host can clear any reauth banner. */
  success: [accountId: number];
}>();

// `DialogRoot.open` is two-way bound. When the host clears `account` we report
// closed; when the user presses Esc, Reka emits `update:open(false)` and we
// relay through `close`.
const open = computed<boolean>({
  get: () => props.account !== null,
  set: (next) => {
    if (!next) emit("close");
  },
});

// The dialog fades out after the host clears `account`, so its content keeps
// the last one until it's gone.
const shownAccount = shallowRef(props.account);
watch(
  () => props.account,
  (account) => {
    if (account !== null) shownAccount.value = account;
  },
);

function handleSuccess(account: Account): void {
  emit("success", account.id);
  emit("close");
}
</script>

<template>
  <DialogRoot v-model:open="open">
    <DialogPortal>
      <DialogOverlay class="reauth-modal__overlay" />
      <!-- The click that brings PRism back to the front mustn't end the sign-in. -->
      <DialogContent
        v-if="shownAccount"
        class="reauth-modal"
        @pointer-down-outside.prevent
      >
        <header class="reauth-modal__header">
          <DialogTitle class="reauth-modal__title">
            Sign in again
            <span class="reauth-modal__title-account">{{ shownAccount.label || shownAccount.login }}</span>
          </DialogTitle>
          <DialogDescription class="reauth-modal__desc">
            GitHub uses whichever account your browser is signed in to, so make sure
            that's <code>{{ shownAccount.login }}</code>.
          </DialogDescription>
        </header>

        <GitHubSignIn
          :key="shownAccount.id"
          class="reauth-modal__body"
          :target="{ kind: 'existing', account_id: shownAccount.id }"
          @success="handleSuccess"
          @cancel="emit('close')"
        />
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>

<style scoped>
.reauth-modal__overlay {
  position: fixed;
  inset: 0;
  background: rgb(0 0 0 / 0.5);
  /* Layered above the PR drawer (z-index 60-70) and tooltips (50) so the
     re-auth surface always wins focus when invoked from any settings view. */
  z-index: 80;
  animation: reauth-modal-fade-in 0.14s ease-out;
}

.reauth-modal__overlay[data-state="closed"] {
  animation: reauth-modal-fade-out 0.14s ease-in;
}

.reauth-modal {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  width: min(440px, calc(100vw - 32px));
  background: var(--bg-1);
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  box-shadow: var(--shadow-3);
  z-index: 90;
  display: flex;
  flex-direction: column;
  animation: reauth-modal-pop-in 0.16s ease-out;
}

.reauth-modal[data-state="closed"] {
  animation: reauth-modal-pop-out 0.12s ease-in;
}

.reauth-modal__header {
  padding: var(--s-5) var(--s-5) var(--s-3);
  border-bottom: 1px solid var(--border-1);
}

.reauth-modal__title {
  margin: 0;
  font-size: var(--fs-14);
  font-weight: 600;
  color: var(--text-strong);
  letter-spacing: -0.2px;
  display: flex;
  align-items: baseline;
  gap: var(--s-2);
  flex-wrap: wrap;
}

.reauth-modal__title-account {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-mute);
  letter-spacing: 0;
  font-weight: 400;
}

.reauth-modal__desc {
  margin: 6px 0 0;
  font-size: var(--fs-12);
  color: var(--text-mute);
  line-height: var(--lh-body);
}

.reauth-modal__desc code {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text);
  background: var(--bg-3);
  padding: 1px 5px;
  border-radius: var(--r-1);
}

.reauth-modal__body {
  padding: var(--s-4) var(--s-5) var(--s-5);
}

@keyframes reauth-modal-fade-in {
  from { opacity: 0; }
  to { opacity: 1; }
}

@keyframes reauth-modal-fade-out {
  from { opacity: 1; }
  to { opacity: 0; }
}

@keyframes reauth-modal-pop-in {
  from {
    opacity: 0;
    transform: translate(-50%, calc(-50% + 6px));
  }
  to {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
}

@keyframes reauth-modal-pop-out {
  from {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
  to {
    opacity: 0;
    transform: translate(-50%, calc(-50% + 6px));
  }
}
</style>
