<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";

import PRismButton from "@/components/ui/PRismButton.vue";
import PRismCallout from "@/components/ui/PRismCallout.vue";
import ReauthDialog from "./ReauthDialog.vue";
import RemoveAccountDialog from "./RemoveAccountDialog.vue";
import { useAccountsStore, type Account } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";

const DAY_MS = 24 * 60 * 60 * 1000;

const accountsStore = useAccountsStore();
const syncStore = useSyncStore();

// Per-account re-auth (issue #59): when non-null, the `ReauthDialog` opens
// targeting this account. Triggered from the card and from the danger banner;
// closes via Cancel / Esc / a successful sign-in.
const reauthTarget = ref<Account | null>(null);

// Per-account remove confirmation (issue #386): `window.confirm` is unreliable
// in the Tauri 2 webview, so the Remove action drives a Reka-based dialog
// mirroring the re-auth flow.
const removeTarget = ref<Account | null>(null);

interface ReauthRequiredPayload {
  readonly account_id: number;
  readonly label: string;
}

// Accounts whose token GitHub rejected. Read from the sync store because the
// `auth://reauth-required` event only reaches this panel while it's open.
const expiredAccountIds = computed<ReadonlySet<number>>(
  () =>
    new Set(
      syncStore.accounts
        .filter((state) => state.phase === "unauthorized")
        .map((state) => state.account_id),
    ),
);

// Banners the user has hidden. The account's card keeps its warning.
const dismissedAccountIds = ref<Set<number>>(new Set());
let unlistenReauth: UnlistenFn | null = null;

// Tracks per-account `<img>` load failures (404 / stale URL / offline) so the
// initials swatch takes over on the next render. Keyed on `account.id` rather
// than URL so a refreshed avatar via the next sync cycle resets cleanly when
// the row is re-rendered.
const imageFailures = reactive<Set<number>>(new Set());

const bannerAccounts = computed(() =>
  accountsStore.accounts.filter(
    (a) => expiredAccountIds.value.has(a.id) && !dismissedAccountIds.value.has(a.id),
  ),
);

const cards = computed(() =>
  accountsStore.accounts.map((account) => {
    const signedOut = expiredAccountIds.value.has(account.id);
    return { account, signedOut, expiry: signedOut ? null : tokenExpiry(account) };
  }),
);

const sublabel = computed(() => {
  const n = accountsStore.count;
  return `${n} ACCOUNT${n === 1 ? "" : "S"}`;
});

function paletteClass(id: number): string {
  // Cycle the seeded palette swatches from primitives.css so each account
  // gets a stable but visually distinct mark when the real avatar is absent.
  const slot = ((id - 1) % 9) + 1;
  return `av-${slot}`;
}

function showAvatarImage(account: Account): boolean {
  return (
    typeof account.avatar_url === "string"
    && account.avatar_url.length > 0
    && !imageFailures.has(account.id)
  );
}

function onAvatarError(account: Account): void {
  imageFailures.add(account.id);
}

function initials(account: Account): string {
  const source = account.label || account.login;
  return source
    .split(/[\s\-_/]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((part) => part[0]?.toUpperCase() ?? "")
    .join("") || "?";
}

/**
 * Only a token added before GitHub sign-in has an expiry date, because a
 * sign-in renews itself.
 */
function tokenExpiry(account: Account): { text: string; soon: boolean } | null {
  const daysLeft = Math.ceil((Date.parse(account.expires_at ?? "") - Date.now()) / DAY_MS);
  if (Number.isNaN(daysLeft)) return null;
  if (daysLeft <= 0) return { text: "token has expired", soon: true };
  return {
    text: `token expires in ${daysLeft} day${daysLeft === 1 ? "" : "s"}`,
    soon: daysLeft <= 14,
  };
}

function openRemove(account: Account): void {
  removeTarget.value = account;
}

function closeRemove(): void {
  removeTarget.value = null;
}

async function confirmRemove(): Promise<void> {
  const account = removeTarget.value;
  if (account === null) return;
  try {
    // Schema cascades on `accounts.id` deletion (init.sql, 0002), so the
    // user's per-account read / archive state in `pull_request_viewer_relations`
    // is dropped alongside the saved sign-in.
    await accountsStore.removeAccount(account.id);
  } catch {
    // Store has already populated lastError for the banner.
  } finally {
    removeTarget.value = null;
  }
}

function dismissReauth(account: Account): void {
  dismissedAccountIds.value.add(account.id);
}

function openReauth(account: Account): void {
  reauthTarget.value = account;
}

function closeReauth(): void {
  reauthTarget.value = null;
}

function onReauthSuccess(accountId: number): void {
  // Hide the banner now rather than waiting for the woken worker to report
  // back. If GitHub rejects the new sign-in too, the banner re-appears via the
  // `auth://reauth-required` event.
  dismissedAccountIds.value.add(accountId);
}

async function reviewAccess(): Promise<void> {
  try {
    await openUrl(await accountsStore.githubAccessUrl());
  } catch (err) {
    // eslint-disable-next-line no-console
    console.warn("failed to open GitHub's access page", err);
  }
}

onMounted(async () => {
  await accountsStore.refresh();
  try {
    // A fresh rejection brings back a banner the user had dismissed.
    unlistenReauth = await listen<ReauthRequiredPayload>("auth://reauth-required", (event) => {
      dismissedAccountIds.value.delete(event.payload.account_id);
    });
  } catch {
    // Tauri event bus unavailable (e.g. running outside the desktop shell).
    unlistenReauth = null;
  }
});

onUnmounted(() => {
  unlistenReauth?.();
});
</script>

<template>
  <div class="accounts-panel">
    <header class="accounts-panel__header">
      <h1 class="accounts-panel__title">Accounts</h1>
      <span class="accounts-panel__sub">{{ sublabel }}</span>
    </header>

    <PRismCallout
      v-for="account in bannerAccounts"
      :key="`banner-${account.id}`"
      variant="danger"
      class="accounts-panel__banner"
    >
      <template #icon>
        <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2">
          <path d="M8 3v6M8 11v.5" />
          <circle cx="8" cy="8" r="6.5" />
        </svg>
      </template>
      <div class="accounts-panel__banner-body">
        <div>
          <div class="accounts-panel__banner-title">
            <strong>{{ account.label }}</strong> is signed out.
          </div>
          <div class="accounts-panel__banner-desc">
            GitHub no longer accepts its sign-in, so its PRs have stopped syncing.
          </div>
        </div>
        <div class="accounts-panel__banner-actions">
          <PRismButton @click="dismissReauth(account)">Dismiss</PRismButton>
          <PRismButton variant="primary" @click="openReauth(account)">
            Sign in again
          </PRismButton>
        </div>
      </div>
    </PRismCallout>

    <section class="accounts-panel__section">
      <div class="accounts-panel__section-head">
        <div class="accounts-panel__section-head-text">
          <h3 class="accounts-panel__section-title">GitHub accounts</h3>
          <span class="accounts-panel__section-desc">
            Sign-ins are kept in the OS keychain, never on disk or in logs.
          </span>
        </div>
      </div>

      <div v-if="accountsStore.loading && accountsStore.isEmpty" class="accounts-panel__loading">
        Loading accounts…
      </div>

      <div v-else-if="accountsStore.isEmpty" class="accounts-panel__empty">
        <p class="accounts-panel__empty-copy">No accounts connected yet.</p>
        <PRismButton to="/onboarding" variant="primary">Connect an account</PRismButton>
      </div>

      <div v-else class="accounts-panel__list">
        <article
          v-for="{ account, signedOut, expiry } in cards"
          :key="account.id"
          class="account-card"
          :class="{ 'account-card--expired': signedOut }"
        >
          <span
            class="avatar account-card__avatar"
            :class="[showAvatarImage(account) ? 'account-card__avatar--image' : paletteClass(account.id)]"
          >
            <img
              v-if="showAvatarImage(account)"
              :src="account.avatar_url ?? undefined"
              :alt="account.login || account.label"
              class="account-card__avatar-img"
              loading="lazy"
              decoding="async"
              @error="onAvatarError(account)"
            />
            <template v-else>{{ initials(account) }}</template>
          </span>
          <div class="account-card__info">
            <div class="account-card__label">
              {{ account.label || account.login }}
              <span class="account-card__host">{{ account.host }}</span>
            </div>
            <div class="account-card__sub">
              <span v-if="signedOut" class="account-card__sub-err">Signed out</span>
              <span v-else class="account-card__sub-ok">Signed in</span>
              <span class="account-card__sep">·</span>
              <span class="account-card__login">{{ account.login }}</span>
              <template v-if="account.scopes.length > 0">
                <span class="account-card__sep">·</span>
                <span class="account-card__scopes">{{ account.scopes.join(", ") }}</span>
              </template>
              <template v-if="expiry">
                <span class="account-card__sep">·</span>
                <strong :class="{ 'account-card__warning': expiry.soon }">{{ expiry.text }}</strong>
              </template>
            </div>
          </div>
          <div class="account-card__actions">
            <PRismButton size="sm" @click="openRemove(account)">Remove</PRismButton>
            <PRismButton
              size="sm"
              :variant="signedOut ? 'primary' : 'default'"
              @click="openReauth(account)"
            >
              Sign in again
            </PRismButton>
          </div>
        </article>

      </div>

      <div v-if="!accountsStore.isEmpty" class="accounts-panel__list-footer">
        <p class="accounts-panel__access-hint">
          Missing an organisation's pull requests? An owner may need to approve PRism. If it
          uses single sign-on, sign in to it in your browser, then sign in again here.
        </p>
        <PRismButton size="sm" @click="reviewAccess">Review access on GitHub</PRismButton>
        <PRismButton to="/onboarding" variant="primary" size="sm">
          + Add account
        </PRismButton>
      </div>

      <div v-if="accountsStore.lastError" class="accounts-panel__error">
        {{ accountsStore.lastError }}
      </div>
    </section>

    <ReauthDialog
      :account="reauthTarget"
      @close="closeReauth"
      @success="onReauthSuccess"
    />
    <RemoveAccountDialog
      :account="removeTarget"
      @close="closeRemove"
      @confirm="confirmRemove"
    />
  </div>
</template>

<style scoped>
.accounts-panel__header {
  display: flex;
  align-items: baseline;
  gap: var(--s-3);
  margin-bottom: var(--s-6);
}

.accounts-panel__title {
  margin: 0;
  font-size: var(--fs-24);
  font-weight: 600;
  color: var(--text-strong);
  letter-spacing: -0.5px;
}

.accounts-panel__sub {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-faint);
  letter-spacing: 0.5px;
}

.accounts-panel__banner {
  margin-bottom: var(--s-6);
}

.accounts-panel__banner-body {
  display: flex;
  align-items: center;
  gap: var(--s-4);
  width: 100%;
}

.accounts-panel__banner-title {
  font-size: var(--fs-13);
  font-weight: 600;
  color: var(--text-strong);
}

.accounts-panel__banner-desc {
  font-size: var(--fs-12);
  color: var(--text-mute);
  margin-top: 2px;
}

.accounts-panel__banner-actions {
  display: flex;
  gap: var(--s-2);
  margin-left: auto;
  flex-shrink: 0;
}

.accounts-panel__section {
  margin-bottom: var(--s-7);
}

.accounts-panel__section-head {
  display: flex;
  align-items: center;
  gap: var(--s-3);
  padding-bottom: 10px;
  border-bottom: 1px solid var(--border-1);
  margin-bottom: var(--s-4);
}

.accounts-panel__section-head-text {
  display: flex;
  align-items: baseline;
  gap: var(--s-3);
  min-width: 0;
}

.accounts-panel__section-title {
  margin: 0;
  font-size: var(--fs-16);
  font-weight: 600;
  color: var(--text-strong);
}

.accounts-panel__section-desc {
  font-size: var(--fs-12);
  color: var(--text-mute);
}

.accounts-panel__loading {
  padding: var(--s-5);
  color: var(--text-mute);
  font-size: var(--fs-12);
}

.accounts-panel__empty {
  padding: var(--s-7) var(--s-6);
  background: var(--bg-2);
  border: 1px dashed var(--border-2);
  border-radius: var(--r-3);
  display: flex;
  flex-direction: column;
  gap: var(--s-3);
  align-items: center;
}

.accounts-panel__empty-copy {
  margin: 0;
  font-size: var(--fs-13);
  color: var(--text-mute);
}

.accounts-panel__list {
  display: flex;
  flex-direction: column;
  gap: 1px;
  background: var(--border-1);
  border-radius: var(--r-3);
  overflow: hidden;
}

.accounts-panel__list-footer {
  margin-top: var(--s-4);
  display: flex;
  align-items: center;
  gap: var(--s-2);
}

.accounts-panel__access-hint {
  margin: 0 auto 0 0;
  font-size: var(--fs-12);
  color: var(--text-mute);
}

.accounts-panel__error {
  margin-top: var(--s-4);
  padding: 10px 14px;
  border-radius: var(--r-2);
  background: var(--danger-bg);
  color: var(--danger);
  font-size: var(--fs-12);
}

/* ────── account-card BEM block ────── */
.account-card {
  background: var(--bg-2);
  padding: 14px 18px;
  display: grid;
  grid-template-columns: 36px 1fr auto;
  gap: var(--s-4);
  align-items: center;
}

/* Tints the card's own surface: the list behind it is border-coloured, and a
   see-through card would pick that up. */
.account-card--expired {
  background-image: linear-gradient(var(--danger-bg), var(--danger-bg));
}

.account-card__avatar {
  width: 36px;
  height: 36px;
  font-size: var(--fs-12);
  border-radius: 8px;
}

/* Real GitHub avatar layered on top of the .avatar primitive. Container loses
 * the palette colour but keeps the same box so swapping image <-> initials
 * doesn't move surrounding content. The padding reset lets the <img> reach
 * the rounded edge; `overflow: hidden` clips it to the border-radius. */
.account-card__avatar--image {
  background: var(--bg-4);
  padding: 0;
  overflow: hidden;
}

.account-card__avatar-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.account-card__label {
  font-size: var(--fs-13);
  font-weight: 600;
  color: var(--text-strong);
  display: flex;
  align-items: center;
  gap: 6px;
}

.account-card__host {
  font-family: var(--font-mono);
  font-size: var(--fs-10);
  color: var(--text-faint);
  font-weight: 400;
  padding: 1px 5px;
  background: var(--bg-3);
  border-radius: var(--r-1);
  letter-spacing: 0.3px;
}

.account-card__sub {
  font-family: var(--font-mono);
  font-size: var(--fs-11);
  color: var(--text-mute);
  margin-top: 3px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 2px;
}

.account-card__sub-ok {
  color: var(--success);
}

.account-card__sub-ok::before,
.account-card__sub-err::before {
  content: "● ";
}

.account-card__sub-err {
  color: var(--danger);
}

.account-card__sep {
  color: var(--text-disabled);
  margin: 0 4px;
}

.account-card__login {
  color: var(--text-mute);
}

.account-card__scopes {
  color: var(--text-mute);
}

.account-card__warning {
  color: var(--warning);
}

.account-card__actions {
  display: flex;
  gap: 6px;
}
</style>
