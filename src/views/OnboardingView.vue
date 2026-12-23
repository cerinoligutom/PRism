<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { useRouter } from "vue-router";

import GitHubSignIn from "@/components/GitHubSignIn.vue";
import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import PRismInput from "@/components/ui/PRismInput.vue";
import { useAccountsStore, type Account } from "@/stores/accounts";
import { useSyncStore, type AccountSyncState } from "@/stores/sync";
import { useSyncActivityStore } from "@/stores/syncActivity";

type StepIndex = 1 | 2 | 3;

const router = useRouter();
const accountsStore = useAccountsStore();
const syncStore = useSyncStore();
const syncActivityStore = useSyncActivityStore();

const currentStep = ref<StepIndex>(1);
const label = ref("");
const signingIn = ref(false);
const newAccount = ref<Account | null>(null);

// Lands on the way forward when the step opens, and again after a cancelled
// sign-in, whose own buttons have gone.
const vFocus = { mounted: (el: HTMLElement) => el.focus() };

const syncStateForNewAccount = computed<AccountSyncState | null>(() => {
  if (newAccount.value === null) return null;
  return syncStore.accounts.find((a) => a.account_id === newAccount.value!.id) ?? null;
});

// Latest enrichment progress for the new account, drawn from the activity
// feed (`sync://activity`). The store is bound by StatusBar at app mount, so
// we just consume the rolling buffer here. We walk most-recent-first and stop
// at the first terminal event for our account so progress from a prior cycle
// doesn't bleed into a new one.
const enrichmentProgress = computed<{ current: number; total: number } | null>(() => {
  const id = newAccount.value?.id ?? null;
  if (id === null) return null;
  for (const evt of syncActivityStore.events) {
    if (evt.account_id !== id) continue;
    if (evt.kind === "cycle_completed" || evt.kind === "cycle_failed") return null;
    if (evt.kind === "phase_progress" && evt.phase === "enrichment") {
      return { current: evt.current, total: evt.total };
    }
  }
  return null;
});

// `prs_visited` from the most-recent `cycle_completed` for the new account.
// Drives the "N pull requests synced" suffix once the first cycle finishes.
const lastSyncedCount = computed<number | null>(() => {
  const id = newAccount.value?.id ?? null;
  if (id === null) return null;
  for (const evt of syncActivityStore.events) {
    if (evt.account_id !== id) continue;
    if (evt.kind === "cycle_completed") return evt.prs_visited;
  }
  return null;
});

const syncDisplay = computed<{ label: string; spinning: boolean }>(() => {
  const state = syncStateForNewAccount.value;
  const host = newAccount.value?.host ?? "github.com";
  // No state yet — the worker hot-add hook fires as the sign-in returns,
  // but the sync-status event may not have arrived this tick.
  if (state === null || state.phase === "idle") {
    return { label: "Starting first sync…", spinning: true };
  }
  if (state.phase === "syncing") {
    const progress = enrichmentProgress.value;
    const suffix = progress !== null ? ` (${progress.current} of ${progress.total})` : "";
    return { label: `Fetching relevant PRs from ${host}${suffix}`, spinning: true };
  }
  if (state.phase === "synced") {
    const count = lastSyncedCount.value;
    if (count === null) {
      return { label: "First sync complete", spinning: false };
    }
    if (count === 0) {
      return { label: "First sync complete · no relevant PRs found", spinning: false };
    }
    const noun = count === 1 ? "pull request" : "pull requests";
    return { label: `First sync complete · ${count} ${noun} synced`, spinning: false };
  }
  if (state.phase === "unauthorized") {
    return { label: "GitHub rejected the sign-in — try again from Settings", spinning: false };
  }
  if (state.phase === "rate_limited") {
    return { label: "Rate-limited — sync paused", spinning: false };
  }
  return { label: state.message ?? "Sync error — see status bar", spinning: false };
});

function goTo(step: StepIndex): void {
  currentStep.value = step;
}

function handleSignedIn(account: Account): void {
  signingIn.value = false;
  newAccount.value = account;
  void syncStore.refreshSnapshot();
  goTo(3);
}

function handleAddAnother(): void {
  label.value = "";
  newAccount.value = null;
  goTo(2);
}

function handleFinish(): void {
  void router.push({ name: "dashboard.authored" });
}

onMounted(() => {
  void syncStore.bind();
  // Skip the welcome step when there's already at least one account -
  // re-entering onboarding from Settings -> Accounts is purely an
  // "add another account" flow; the welcome copy is for first-run only.
  if (accountsStore.accounts.length > 0) {
    currentStep.value = 2;
  }
});

onUnmounted(() => {
  // Leave the sync store bound for other views — it's a singleton.
});
</script>

<template>
  <section class="onboarding">
    <header class="onboarding__header">
      <ol class="onboarding-progress" aria-label="Onboarding progress">
        <li
          v-for="step in [1, 2, 3] as StepIndex[]"
          :key="step"
          class="onboarding-progress__item"
          :class="{
            'onboarding-progress__item--active': currentStep === step,
            'onboarding-progress__item--done': currentStep > step,
          }"
          :aria-current="currentStep === step ? 'step' : undefined"
        >
          <span class="onboarding-progress__num">
            <template v-if="currentStep > step">
              <svg width="10" height="10" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round">
                <path d="M3 8.5l3 3 7-7" />
              </svg>
            </template>
            <template v-else>{{ step }}</template>
          </span>
          <span class="onboarding-progress__label">
            {{ step === 1 ? "Welcome" : step === 2 ? "Connect" : "First sync" }}
          </span>
        </li>
      </ol>
    </header>

    <div class="onboarding__body">
      <!-- STEP 1: Welcome -->
      <section v-if="currentStep === 1" class="onboarding-step onboarding-step--1">
        <div class="onboarding-step__head">
          <span class="onboarding-step__num onboarding-step__num--active">1</span>
          Welcome
        </div>
        <h2 class="onboarding-step__title">Every PR you touch, in one quiet place.</h2>
        <p class="onboarding-step__lede">
          PRism is a local desktop app that watches every pull request you care about and
          shows you their real state at a glance — conversation depth, reviewer status,
          time-in-status. Nothing leaves your machine.
        </p>

        <div class="onboarding-bullets">
          <div class="onboarding-bullet">
            <span class="onboarding-bullet__icon" style="color: var(--success)">
              <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                <path d="M8 1.5l5 2.5v3.5c0 3-2.2 5.4-5 6-2.8-.6-5-3-5-6V4l5-2.5z" />
              </svg>
            </span>
            <div>
              <h4 class="onboarding-bullet__title">Local-first, read-only</h4>
              <p class="onboarding-bullet__copy">
                Your sign-in lives in the OS keychain. PRism never writes to GitHub — every
                action opens GitHub in your browser.
              </p>
            </div>
          </div>
          <div class="onboarding-bullet">
            <span class="onboarding-bullet__icon" style="color: var(--info)">
              <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
                <path d="M2 8h3l2-5 2 10 2-5h3" />
              </svg>
            </span>
            <div>
              <h4 class="onboarding-bullet__title">Auto-tracking</h4>
              <p class="onboarding-bullet__copy">
                The moment you comment, get a review request, or are @mentioned, PRism picks
                it up.
              </p>
            </div>
          </div>
          <div class="onboarding-bullet">
            <span class="onboarding-bullet__icon" style="color: var(--accent)">
              <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8">
                <circle cx="8" cy="8" r="5.5" />
                <circle cx="8" cy="8" r="2" fill="currentColor" />
              </svg>
            </span>
            <div>
              <h4 class="onboarding-bullet__title">Conversation depth</h4>
              <p class="onboarding-bullet__copy">
                See unresolved threads, oldest open age, and average response time — beyond a
                bare comment count.
              </p>
            </div>
          </div>
        </div>

        <div class="onboarding-step__foot">
          <PRismButton variant="primary" size="lg" @click="goTo(2)">
            Connect GitHub
          </PRismButton>
        </div>
      </section>

      <!-- STEP 2: Sign in -->
      <section v-else-if="currentStep === 2" class="onboarding-step onboarding-step--2">
        <div class="onboarding-step__head">
          <span class="onboarding-step__num onboarding-step__num--active">2</span>
          Connect an account
        </div>
        <h2 class="onboarding-step__title">Sign in with GitHub.</h2>
        <p class="onboarding-step__lede">
          PRism gives you a short code to enter on GitHub. Approve it there and your pull
          requests start syncing here.
          <template v-if="!accountsStore.isEmpty">
            GitHub uses whichever account your browser is signed in to, so
            <strong>switch accounts there first</strong> if you need to.
          </template>
        </p>

        <GitHubSignIn
          v-if="signingIn"
          class="card"
          :target="{ kind: 'new', label }"
          @success="handleSignedIn"
          @cancel="signingIn = false"
        />
        <form v-else class="onboarding-form" @submit.prevent="signingIn = true">
          <div class="onboarding-field">
            <label for="onb-label" class="onboarding-field__label">Account label (optional)</label>
            <PRismInput
              id="onb-label"
              v-model="label"
              size="lg"
              placeholder="e.g. Work, Personal"
              :spellcheck="false"
              autocomplete="off"
              aria-describedby="onb-label-hint"
            />
            <p id="onb-label-hint" class="onboarding-field__hint">
              Leave it blank to use your GitHub username.
            </p>
          </div>

          <div class="onboarding-step__foot">
            <PRismButton @click="goTo(1)">Back</PRismButton>
            <PRismButton v-focus variant="primary" size="lg" type="submit">
              Sign in with GitHub
            </PRismButton>
          </div>
        </form>

        <PRismCallout variant="accent">
          <template #icon>
            <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
              <path d="M8 1.5l5 2.5v3.5c0 3-2.2 5.4-5 6-2.8-.6-5-3-5-6V4l5-2.5z" />
            </svg>
          </template>
          <strong>PRism never writes to GitHub.</strong>
          GitHub will still ask you to approve write access, because it has no read-only
          option for private repositories. Your sign-in goes straight into the OS keychain —
          never to disk, never to a log.
        </PRismCallout>

        <PRismCallout variant="info">
          <template #icon>
            <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8">
              <circle cx="8" cy="8" r="6" />
              <path d="M8 7v4M8 5v.5" />
            </svg>
          </template>
          <strong>Working in an organisation?</strong>
          If it uses single sign-on, sign in to it in your browser first. If GitHub says it
          restricts apps, request access on the approval page. Its private pull requests stay
          hidden here until an owner approves PRism.
        </PRismCallout>
      </section>

      <!-- STEP 3: First sync -->
      <section v-else class="onboarding-step onboarding-step--3">
        <div class="onboarding-step__head">
          <span class="onboarding-step__num onboarding-step__num--active">3</span>
          You're in
        </div>
        <h2 class="onboarding-step__title">Account connected.</h2>
        <p class="onboarding-step__lede">
          <strong>{{ newAccount?.login }}</strong> on
          <code>{{ newAccount?.host }}</code> is saved. Until the full org / repo picker
          lands, every PR you're involved in on github.com appears in the dashboard.
        </p>

        <div class="onboarding-sync">
          <div
            v-if="syncDisplay.spinning"
            class="onboarding-sync__ring"
            aria-hidden="true"
          ></div>
          <div v-else class="onboarding-sync__dot" aria-hidden="true">
            <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
              <circle cx="8" cy="8" r="6" />
              <path d="M5.5 8l2 2 3-3.5" />
            </svg>
          </div>
          <div class="onboarding-sync__text">{{ syncDisplay.label }}</div>
        </div>

        <PRismCallout variant="info">
          <template #icon>
            <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.8">
              <circle cx="8" cy="8" r="6" />
              <path d="M8 7v4M8 5v.5" />
            </svg>
          </template>
          The first sync may be slower than later ones; subsequent fetches use conditional
          requests so most responses are 304 Not Modified.
        </PRismCallout>

        <div class="onboarding-step__foot">
          <PRismButton @click="handleAddAnother">Add another account</PRismButton>
          <PRismButton variant="primary" size="lg" @click="handleFinish">
            Go to dashboard
          </PRismButton>
        </div>
      </section>
    </div>
  </section>
</template>

<style scoped>
.onboarding {
  height: 100%;
  background: var(--bg-1);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.onboarding__header {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: var(--s-5) var(--s-8);
  border-bottom: 1px solid var(--border-1);
  background: var(--bg-1);
  flex: 0 0 auto;
}

.onboarding-progress {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  align-items: center;
  gap: var(--s-5);
}

.onboarding-progress__item {
  display: flex;
  align-items: center;
  gap: var(--s-2);
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  text-transform: uppercase;
  letter-spacing: 1px;
  color: var(--text-faint);
  position: relative;
}

.onboarding-progress__item + .onboarding-progress__item::before {
  content: "";
  width: 28px;
  height: 1px;
  background: var(--border-2);
  margin-right: var(--s-3);
}

.onboarding-progress__num {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  background: var(--bg-3);
  color: var(--text-mute);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: var(--fs-10);
  border: 1px solid var(--border-2);
}

.onboarding-progress__item--active .onboarding-progress__num {
  background: var(--accent);
  color: var(--accent-fg);
  border-color: transparent;
  font-weight: 600;
}

.onboarding-progress__item--active .onboarding-progress__label {
  color: var(--text);
}

.onboarding-progress__item--done .onboarding-progress__num {
  background: var(--success);
  color: #001a08;
  border-color: transparent;
}

.onboarding__body {
  flex: 1 1 auto;
  min-height: 0;
  overflow: auto;
  display: flex;
  justify-content: center;
  /* Don't stretch the step to the body's height, or its column-flex children
   * shrink to fit it. Letting the step take its content height means the
   * body's overflow:auto scrolls the whole thing instead. */
  align-items: flex-start;
}

.onboarding-step {
  width: 100%;
  max-width: 640px;
  padding: var(--s-7) var(--s-8) var(--s-7);
  display: flex;
  flex-direction: column;
  gap: var(--s-5);
  position: relative;
}

.onboarding-step__head {
  display: flex;
  align-items: center;
  gap: 10px;
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  color: var(--text-faint);
  letter-spacing: 1.2px;
  text-transform: uppercase;
}

.onboarding-step__num {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  background: var(--bg-3);
  color: var(--text-mute);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: var(--fs-10);
  border: 1px solid var(--border-2);
}

.onboarding-step__num--active {
  background: var(--accent);
  color: var(--accent-fg);
  border-color: transparent;
  font-weight: 600;
}

.onboarding-step__title {
  margin: 0;
  font-size: 26px;
  font-weight: 600;
  letter-spacing: -0.6px;
  color: var(--text-strong);
  line-height: var(--lh-tight);
}

.onboarding-step__lede {
  color: var(--text-mute);
  font-size: var(--fs-13);
  line-height: var(--lh-body);
  margin: calc(-1 * var(--s-3)) 0 0;
  max-width: 540px;
}

.onboarding-step__lede :deep(strong) {
  color: var(--text);
  font-weight: 600;
}

.onboarding-step__lede :deep(code) {
  color: var(--text);
  font-family: var(--font-mono);
  font-size: var(--fs-12);
}

.onboarding-bullets {
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
  margin-top: var(--s-2);
}

.onboarding-bullet {
  display: grid;
  grid-template-columns: 32px 1fr;
  gap: var(--s-3);
  align-items: flex-start;
}

.onboarding-bullet__icon {
  width: 28px;
  height: 28px;
  border-radius: var(--r-2);
  background: var(--bg-3);
  border: 1px solid var(--border-1);
  display: flex;
  align-items: center;
  justify-content: center;
  flex: 0 0 28px;
}

.onboarding-bullet__title {
  margin: 0 0 4px;
  font-size: var(--fs-13);
  font-weight: 600;
  color: var(--text-strong);
}

.onboarding-bullet__copy {
  margin: 0;
  font-size: var(--fs-12);
  color: var(--text-mute);
  line-height: var(--lh-body);
}

.onboarding-step__foot {
  margin-top: var(--s-3);
  display: flex;
  align-items: center;
  gap: var(--s-3);
  flex-wrap: wrap;
}

.onboarding-form {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin-top: calc(-1 * var(--s-1));
}

.onboarding-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.onboarding-field__label {
  font-family: var(--font-mono);
  font-size: var(--fs-12);
  text-transform: uppercase;
  letter-spacing: 1px;
  color: var(--text-mute);
  display: flex;
  align-items: center;
  gap: var(--s-3);
}

.onboarding-field__hint {
  margin: 2px 0 0;
  color: var(--text-mute);
  font-size: var(--fs-12);
}

.onboarding-sync {
  background: var(--bg-2);
  border: 1px solid var(--border-1);
  border-radius: var(--r-3);
  padding: 12px 14px;
  display: flex;
  align-items: center;
  gap: 10px;
}

.onboarding-sync__ring {
  width: 22px;
  height: 22px;
  border: 2px solid var(--border-2);
  border-top-color: var(--accent);
  border-radius: 50%;
  animation: onboarding-sync-spin 1.4s linear infinite;
}

.onboarding-sync__dot {
  width: 22px;
  height: 22px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--text-mute);
}

@keyframes onboarding-sync-spin {
  to {
    transform: rotate(360deg);
  }
}

.onboarding-sync__text {
  flex: 1;
  font-size: var(--fs-12);
  color: var(--text);
}
</style>
