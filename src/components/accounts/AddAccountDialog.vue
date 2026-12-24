<script setup lang="ts">
import { ref, useId, watch } from "vue";

import type { Account } from "@/api/types";
import SignInFlow from "@/components/accounts/SignInFlow.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismDialog from "@/components/ui/PRismDialog.vue";
import PRismField from "@/components/ui/PRismField.vue";
import PRismInput from "@/components/ui/PRismInput.vue";

const open = defineModel<boolean>("open", { required: true });

const emit = defineEmits<{ connected: [account: Account] }>();

const step = ref<"form" | "code">("form");
const name = ref("");
const formId = useId();
const flow = ref<InstanceType<typeof SignInFlow> | null>(null);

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
  <PRismDialog v-model:open="open" title="Add an account">
    <template v-if="step === 'form'">
      <form :id="formId" @submit.prevent="continueToCode">
        <p class="account-dialog__text">
          Sign out of GitHub in your browser first, or switch to the other account
          there. GitHub connects the one that's signed in.
        </p>
        <PRismField
          label="Name"
          help="Without a name PRism shows the login"
          class="account-dialog__field"
        >
          <template #default="{ id, describedBy, invalid }">
            <PRismInput
              v-model="name"
              :id="id"
              :aria-describedby="describedBy"
              :aria-invalid="invalid"
              placeholder="Such as Work"
              autocomplete="off"
              :spellcheck="false"
            />
          </template>
        </PRismField>
      </form>
    </template>
    <SignInFlow
      v-else
      ref="flow"
      :target="{ kind: 'new', label: name }"
      layout="dialog"
      auto-start
      @signed-in="onSignedIn"
    />
    <template #footer>
      <PRismButton @click="open = false">Cancel</PRismButton>
      <PRismButton
        v-if="step === 'form'"
        variant="primary"
        type="submit"
        :form="formId"
      >
        Continue
      </PRismButton>
      <PRismButton
        v-else-if="flow?.canRetry"
        variant="primary"
        @click="flow?.start()"
      >
        Try again
      </PRismButton>
    </template>
  </PRismDialog>
</template>

<style scoped>
.account-dialog__text {
  margin: 0;
}

.account-dialog__field {
  margin-top: 12px;
}
</style>
