import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { Channel, invoke } from "@tauri-apps/api/core";

import { useAppearanceStore } from "@/stores/appearance";
import { useDashboardStore } from "@/stores/dashboard";
import { useReposStore } from "@/stores/repos";
import { useSyncStore } from "@/stores/sync";

export interface Account {
  readonly id: number;
  readonly label: string;
  readonly host: string;
  readonly login: string;
  readonly scopes: readonly string[];
  readonly expires_at: string | null;
  /**
   * GitHub avatar URL for `login`, resolved at read time by the backend via
   * `LEFT JOIN users` (ADR 0013). `null` when no sync cycle has yet populated
   * the `users` row for this login, in which case the UI falls back to the
   * palette swatch.
   */
  readonly avatar_url: string | null;
}

/** What a sign-in is for. Mirrors `SignInTarget` in `src-tauri/src/auth/sign_in.rs`. */
export type SignInTarget =
  | { readonly kind: "new"; readonly label: string }
  | { readonly kind: "existing"; readonly account_id: number };

/** What someone needs to approve the sign-in on GitHub. */
export interface SignInPrompt {
  readonly user_code: string;
  readonly verification_uri: string;
}

type AuthCommandError =
  | { kind: "network" }
  | { kind: "cancelled" }
  | { kind: "declined" }
  | { kind: "code_expired" }
  | { kind: "unknown_client" }
  | { kind: "device_flow_disabled" }
  | { kind: "refused"; code: string }
  | { kind: "missing_scopes"; missing: readonly string[] }
  | { kind: "not_found" }
  | { kind: "unsupported_host"; host: string }
  | { kind: "login_mismatch"; expected_login: string; actual_login: string }
  | { kind: "duplicate_account"; existing_label: string; login: string }
  | { kind: "keychain_unavailable"; hint: string }
  | { kind: "keychain_access_denied" }
  | { kind: "internal" };

function isAuthCommandError(raw: unknown): raw is AuthCommandError {
  return typeof raw === "object" && raw !== null && "kind" in raw;
}

/**
 * Translates the structured Rust error into a single user-facing message.
 * The shape comes from `#[serde(tag = "kind", rename_all = "snake_case")]`
 * on `AuthCommandError` in `src-tauri/src/auth/commands.rs`.
 */
function formatAuthError(raw: unknown): string {
  if (isAuthCommandError(raw)) {
    switch (raw.kind) {
      case "network":
        return "Couldn't reach GitHub. Check your connection, then try again.";
      case "cancelled":
        return "Sign-in cancelled.";
      case "declined":
        return "The request was declined on GitHub, so nothing changed.";
      case "code_expired":
        return "The code expired before it was approved. Try again for a new one.";
      case "unknown_client":
        return "GitHub doesn't recognise this version of PRism, so it can't sign you in. Install the latest version, then try again.";
      case "device_flow_disabled":
        return "Signing in with a code is turned off for PRism on GitHub. Please report this on PRism's issue tracker.";
      case "refused":
        return `GitHub refused the sign-in (${raw.code}). Try again in a few minutes.`;
      case "missing_scopes":
        return `GitHub didn't grant all the access PRism needs (missing ${raw.missing.join(", ")}). Try again and approve everything it asks for.`;
      case "not_found":
        return "This account is no longer connected.";
      case "unsupported_host":
        return `PRism can only sign in to github.com, so it can't renew access to ${raw.host}.`;
      case "login_mismatch":
        return `GitHub signed you in as ${raw.actual_login}, but this account is ${raw.expected_login}. Switch to ${raw.expected_login} on github.com, then try again.`;
      case "duplicate_account":
        return `${raw.login} is already connected (${raw.existing_label}). To add a different account, switch to it on github.com, then try again.`;
      case "keychain_unavailable":
        // Hint copy is OS-specific and assembled by the Rust keychain layer
        // (`backend_unavailable_hint`); render it verbatim so the frontend
        // doesn't need to know the host platform.
        return `Couldn't reach the OS credential store. ${raw.hint}`;
      case "keychain_access_denied":
        return "The OS credential store refused access. Approve the keychain prompt, or re-grant PRism access in your system settings.";
      case "internal":
        return "Something went wrong saving the account. Check the application logs.";
    }
  }
  return typeof raw === "string" ? raw : "Unexpected error.";
}

export const useAccountsStore = defineStore("accounts", () => {
  const accounts = ref<Account[]>([]);
  const loading = ref(false);
  const lastError = ref<string | null>(null);

  const isEmpty = computed(() => accounts.value.length === 0);
  const count = computed(() => accounts.value.length);

  async function refresh(): Promise<void> {
    loading.value = true;
    lastError.value = null;
    try {
      accounts.value = await invoke<Account[]>("list_accounts");
    } catch (err) {
      lastError.value = formatAuthError(err);
    } finally {
      loading.value = false;
    }
  }

  /**
   * Connects an account, or signs an existing one in again. `onPrompt` gets
   * the code to enter on GitHub, then the promise stays pending until that's
   * approved or refused. Resolves `null` if the sign-in was cancelled.
   *
   * Failures are thrown and leave `lastError` alone: the sign-in UI shows them
   * next to the code, and the accounts panel would repeat them behind it.
   */
  async function signIn(
    target: SignInTarget,
    onPrompt: (prompt: SignInPrompt) => void,
  ): Promise<Account | null> {
    try {
      const account = await invoke<Account>("sign_in", {
        target,
        onPrompt: new Channel<SignInPrompt>(onPrompt),
      });
      await refresh();
      return account;
    } catch (err) {
      if (isAuthCommandError(err) && err.kind === "cancelled") return null;
      throw new Error(formatAuthError(err));
    }
  }

  /** Stops the sign-in in progress, if there is one. */
  async function cancelSignIn(): Promise<void> {
    await invoke<void>("cancel_sign_in");
  }

  /** GitHub's page for reviewing or revoking PRism's access. */
  async function githubAccessUrl(): Promise<string> {
    return await invoke<string>("github_access_url");
  }

  async function removeAccount(id: number): Promise<void> {
    loading.value = true;
    lastError.value = null;
    try {
      await invoke<void>("remove_account", { id });
      accounts.value = accounts.value.filter((a) => a.id !== id);
      // The Rust worker prunes its per-account sync map in `on_removed` but
      // doesn't emit a follow-up status event, so the frontend's mirror has
      // no other signal to drop the dead account. Without these cleanups the
      // status bar reads its phase from a stale entry (e.g. green "Live"
      // after the last account is gone) and the persisted dashboard scope
      // can dangle until `DashboardView` remounts.
      const sync = useSyncStore();
      const repos = useReposStore();
      const appearance = useAppearanceStore();
      const dashboard = useDashboardStore();
      sync.forgetAccount(id);
      repos.forgetAccount(id);
      if (appearance.accountScope === id) appearance.setAccountScope(null);
      if (dashboard.accountScope === id) dashboard.accountScope = null;
    } catch (err) {
      lastError.value = formatAuthError(err);
      throw new Error(lastError.value);
    } finally {
      loading.value = false;
    }
  }

  function clearError(): void {
    lastError.value = null;
  }

  return {
    accounts,
    loading,
    lastError,
    isEmpty,
    count,
    refresh,
    signIn,
    cancelSignIn,
    githubAccessUrl,
    removeAccount,
    clearError,
  };
});
