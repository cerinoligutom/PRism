<script setup lang="ts">
import { computed, ref, useId, watch } from "vue";

import type { Account } from "@/api/types";
import SignInFlow from "@/components/accounts/SignInFlow.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";
import PRismInput from "@/components/ui/PRismInput.vue";

const open = defineModel<boolean>("open", { required: true });

const emit = defineEmits<{ connected: [account: Account] }>();

const step = ref<"form" | "code">("form");
const name = ref("");
const formId = useId();

const title = computed(() =>
  step.value === "form" ? "Add an account" : "Enter this code on GitHub",
);

watch(open, (isOpen) => {
  step.value = "form";
  if (isOpen) name.value = "";
});

function continueToCode(): void {
  step.value = "code";
}

function onSignedIn(account: Account): void {
  open.value = false;
  emit("connected", account);
}
</script>

<template>
  <PRismDialog v-model:open="open" :title="title">
    <template v-if="step === 'form'">
      <form :id="formId" @submit.prevent="continueToCode">
        <p class="account-dialog__text">
          Sign out of GitHub in your browser first, or switch to the other account
          there. GitHub connects the one that's signed in.
        </p>
        <label class="field">
          Name
          <PRismInput
            v-model="name"
            placeholder="Such as Work"
            autocomplete="off"
            :spellcheck="false"
          />
          <small>Without a name PRism shows the login.</small>
        </label>
      </form>
    </template>
    <SignInFlow
      v-else
      :target="{ kind: 'new', label: name }"
      layout="dialog"
      auto-start
      @signed-in="onSignedIn"
    />
    <template v-if="step === 'form'" #footer>
      <PRismButton @click="open = false">Cancel</PRismButton>
      <PRismButton variant="primary" type="submit" :form="formId">
        Continue
      </PRismButton>
    </template>
  </PRismDialog>
</template>

<style scoped>
.account-dialog__text {
  margin: 0;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-top: 12px;
  font-size: var(--fs-12);
  font-weight: 500;
  color: var(--text);
}

.field small {
  font-size: var(--fs-11);
  font-weight: 400;
  color: var(--text-faint);
}
</style>
