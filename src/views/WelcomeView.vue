<script setup lang="ts">
import { useRouter } from "vue-router";

import SignInFlow from "@/components/accounts/SignInFlow.vue";
import PRismLogo from "@/components/ui/PRismLogo.vue";

const router = useRouter();

function onSignedIn(): void {
  void router.replace("/");
}
</script>

<template>
  <main class="welcome">
    <div class="welcome__box">
      <PRismLogo class="welcome__logo" />
      <SignInFlow
        :target="{ kind: 'new', label: '' }"
        layout="welcome"
        @signed-in="onSignedIn"
      />
    </div>
  </main>
</template>

<style scoped>
.welcome {
  display: grid;
  place-items: start center;
  height: 100vh;
  background: var(--bg-1);
  padding: max(24px, calc(50vh - 166px)) 24px 24px;
  overflow: auto;
}

.welcome__box {
  width: 400px;
  max-width: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
}

.welcome__logo {
  width: 56px;
  height: 56px;
  color: var(--text-strong);
  margin-bottom: 20px;
}
</style>
