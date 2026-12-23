//! Tauri commands exposed to the frontend.
//!
//! Token material never crosses this boundary. `sign_in` hands the renderer
//! the short code the person types on GitHub and, once approved, the sanitised
//! `Account` metadata. The device code and the tokens stay in the backend.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use thiserror::Error;
use tokio_util::sync::CancellationToken;

/// Hot-add / hot-remove / hot-refresh hook called by the auth commands so the
/// sync worker (or anything else that cares about the account roster) can spin
/// up / tear down per-account resources or wake a parked loop without waiting
/// for the next app restart.
///
/// The trait is defined here in `auth` so this module has no compile-time
/// dependency on `sync` — the implementation lives in `sync::worker`.
pub trait AccountChangeListener: Send + Sync {
    fn on_added(&self, account: &Account);
    fn on_removed(&self, account_id: AccountId);
    /// Fired after someone signs in again to `account_id`. Implementations
    /// nudge the per-account loop so a `SyncPhase::Unauthorized` slot exits its
    /// suspend branch on the next cycle without waiting for the next interval
    /// tick.
    ///
    /// Default impl is a no-op so existing listeners (and the `NoopAccountListener`
    /// used in tests / headless dev) don't need to opt in.
    fn on_token_updated(&self, _account_id: AccountId) {}
}

/// Default listener used when no live worker is wired (tests, headless dev).
pub struct NoopAccountListener;

impl AccountChangeListener for NoopAccountListener {
    fn on_added(&self, _account: &Account) {}
    fn on_removed(&self, _account_id: AccountId) {}
}

use crate::auth::keychain::{KeychainBackend, KeychainError, OsKeychain};
use crate::auth::oauth::{OAuthClient, OAuthError};
use crate::auth::sign_in::{self, SignInPrompt, SignInTarget};
use crate::auth::store::{
    import_legacy_json_if_present, Account, AccountId, AccountStore, SqlAccountStore,
};
use crate::auth::token_source::{AuthError, KeychainTokenSource};
use crate::db::DbHandle;

/// Emitted whenever any sync-path call returns 401, so the frontend can show
/// the re-auth banner. Wired through `emit_reauth_required` so callers
/// outside this module can fire it without depending on Tauri internals.
pub const REAUTH_EVENT: &str = "auth://reauth-required";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReauthRequired {
    pub account_id: AccountId,
    pub label: String,
}

/// User-facing error shape for the `auth::*` commands. Internal errors are
/// folded into a single opaque variant so internal details don't surface to
/// the frontend (CLAUDE.md security rule).
#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AuthCommandError {
    #[error("could not reach github.com.")]
    Network,
    /// The person, or a newer sign-in, stopped this one.
    #[error("sign-in cancelled.")]
    Cancelled,
    #[error("the request was declined on GitHub.")]
    Declined,
    #[error("the code expired before it was approved.")]
    CodeExpired,
    /// The build's client ID is missing or wrong, which only a new build fixes.
    #[error("GitHub doesn't recognise this build of PRism.")]
    UnknownClient,
    #[error("the device flow is turned off for PRism's OAuth app.")]
    DeviceFlowDisabled,
    /// Any other refusal. `code` is GitHub's own error code.
    #[error("GitHub refused the sign-in ({code}).")]
    Refused { code: String },
    #[error("GitHub didn't grant access to {}.", missing.join(", "))]
    MissingScopes { missing: Vec<String> },
    #[error("account not found.")]
    NotFound,
    /// PRism's OAuth app is registered on github.com, so an account on another
    /// host can't sign in again once its token stops working.
    #[error("PRism can only sign in to github.com, not {host}.")]
    UnsupportedHost { host: String },
    /// Someone signed in again, but as a different GitHub user than the one
    /// the account belongs to. Surfaced as a distinct variant so the renderer
    /// can explain it instead of silently switching the identity. Neither
    /// login is a secret.
    #[error("signed in as {actual_login} but this account is {expected_login}.")]
    LoginMismatch {
        expected_login: String,
        actual_login: String,
    },
    /// The GitHub user who approved a new account is already connected. The
    /// `accounts` table's `UNIQUE (host, login)` constraint backs this (ADR
    /// 0016). Carries the existing label so the renderer can name the account.
    #[error("{login} is already connected ({existing_label}).")]
    DuplicateAccount {
        existing_label: String,
        login: String,
    },
    /// The OS credential store backend isn't reachable (libsecret missing on
    /// Linux, macOS keychain locked, Windows Credential Manager service
    /// stopped). Carries a platform-specific hint string assembled by the
    /// keychain layer so the renderer doesn't need to know the host OS.
    #[error("keychain backend unavailable: {hint}")]
    KeychainUnavailable { hint: String },
    /// The keychain refused access (user denied the OS prompt, or the
    /// application's keychain ACL has been revoked).
    #[error("keychain access denied.")]
    KeychainAccessDenied,
    #[error("an unexpected error occurred. Try again, or check the application logs.")]
    Internal,
}

impl From<OAuthError> for AuthCommandError {
    fn from(value: OAuthError) -> Self {
        match value {
            OAuthError::Unreachable(reason) => {
                tracing::warn!(%reason, "sign-in couldn't reach github");
                AuthCommandError::Network
            }
            OAuthError::UnknownClient => {
                tracing::error!("github doesn't know the client ID set in auth/oauth.rs");
                AuthCommandError::UnknownClient
            }
            OAuthError::DeviceFlowDisabled => AuthCommandError::DeviceFlowDisabled,
            OAuthError::Declined => AuthCommandError::Declined,
            OAuthError::CodeExpired => AuthCommandError::CodeExpired,
            OAuthError::Refused(code) => AuthCommandError::Refused { code },
        }
    }
}

/// Threads typed `KeychainError` arms through `AuthError::Keychain` onto the
/// renderer-facing `AuthCommandError`. Everything else carries no actionable
/// user-facing copy beyond "something went wrong", so it folds to `Internal`.
impl From<AuthError> for AuthCommandError {
    fn from(value: AuthError) -> Self {
        match value {
            AuthError::Keychain(KeychainError::BackendUnavailable { hint }) => {
                AuthCommandError::KeychainUnavailable { hint }
            }
            AuthError::Keychain(KeychainError::AccessDenied) => {
                AuthCommandError::KeychainAccessDenied
            }
            other => internal(&other.to_string()),
        }
    }
}

/// Shared handle the Tauri runtime injects into every command. The store
/// and keychain backend are wrapped in `Arc` so testing can swap them
/// without touching the production builder in `lib.rs`.
pub struct AuthState {
    pub store: Arc<dyn AccountStore>,
    pub token_source: Arc<KeychainTokenSource>,
    pub(super) oauth: OAuthClient,
    /// Cancels the sign-in in progress, if there is one.
    sign_in: Mutex<CancellationToken>,
    /// Set once during `lib.rs::setup` after the sync worker is constructed.
    /// Reads return `None` until that wiring happens, which is fine — the
    /// commands fall back to `NoopAccountListener` semantics in that window.
    listener: OnceLock<Arc<dyn AccountChangeListener>>,
}

impl AuthState {
    pub fn new(db: DbHandle, data_dir: &Path) -> Result<Self, String> {
        let store = SqlAccountStore::new(db);
        // One-shot import of any pre-#62 accounts.json the user may still
        // have on disk. Best-effort: errors log but don't block startup.
        if let Err(e) = import_legacy_json_if_present(&store, data_dir) {
            tracing::warn!(err = %e, "legacy accounts.json import failed");
        }
        Ok(Self::from_parts(
            Arc::new(store),
            Arc::new(OsKeychain::new()),
            OAuthClient::github()?,
        ))
    }

    pub(super) fn from_parts(
        store: Arc<dyn AccountStore>,
        keychain: Arc<dyn KeychainBackend>,
        oauth: OAuthClient,
    ) -> Self {
        Self {
            store,
            token_source: Arc::new(KeychainTokenSource::new(keychain, oauth.clone())),
            oauth,
            sign_in: Mutex::new(CancellationToken::new()),
            listener: OnceLock::new(),
        }
    }

    /// Wire the account-change listener (e.g. the sync worker). Called once
    /// during app setup. Subsequent calls are ignored.
    pub fn set_listener(&self, listener: Arc<dyn AccountChangeListener>) {
        let _ = self.listener.set(listener);
    }

    pub(super) fn find_account(&self, account_id: AccountId) -> Result<Account, AuthCommandError> {
        self.store
            .list()
            .map_err(|e| internal(&format!("list accounts: {e}")))?
            .into_iter()
            .find(|a| a.id == account_id)
            .ok_or(AuthCommandError::NotFound)
    }

    /// Replace whatever sign-in was in progress and return the new one's
    /// token. Only one code is on screen at a time.
    pub(super) fn start_sign_in(&self) -> CancellationToken {
        let current = CancellationToken::new();
        let previous = std::mem::replace(&mut *self.lock_sign_in(), current.clone());
        previous.cancel();
        current
    }

    pub(super) fn cancel_sign_in(&self) {
        self.lock_sign_in().cancel();
    }

    fn lock_sign_in(&self) -> MutexGuard<'_, CancellationToken> {
        self.sign_in
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn notify_added(&self, account: &Account) {
        if let Some(l) = self.listener.get() {
            l.on_added(account);
        }
    }

    fn notify_removed(&self, account_id: AccountId) {
        if let Some(l) = self.listener.get() {
            l.on_removed(account_id);
        }
    }

    pub(super) fn notify_token_updated(&self, account_id: AccountId) {
        if let Some(l) = self.listener.get() {
            l.on_token_updated(account_id);
        }
    }
}

/// Connect a new account, or sign an existing one in again.
///
/// Sends the code to type on GitHub through `on_prompt`, then stays pending
/// until the person approves or declines it, cancels, or the code expires.
#[tauri::command]
pub async fn sign_in(
    state: State<'_, AuthState>,
    target: SignInTarget,
    on_prompt: Channel<SignInPrompt>,
) -> Result<Account, AuthCommandError> {
    sign_in::run(&state, target, |prompt| {
        if let Err(e) = on_prompt.send(prompt) {
            tracing::warn!(err = %e, "sign-in code didn't reach the window");
        }
    })
    .await
}

/// Stop the sign-in in progress. Does nothing if there isn't one.
#[tauri::command]
pub fn cancel_sign_in(state: State<'_, AuthState>) {
    state.cancel_sign_in();
}

/// Where the person reviews PRism's access on GitHub.
#[tauri::command]
pub fn github_access_url(state: State<'_, AuthState>) -> String {
    state.oauth.access_url()
}

#[tauri::command]
pub fn list_accounts(state: State<'_, AuthState>) -> Result<Vec<Account>, AuthCommandError> {
    state.store.list().map_err(|_| AuthCommandError::Internal)
}

#[tauri::command]
pub fn remove_account(state: State<'_, AuthState>, id: AccountId) -> Result<(), AuthCommandError> {
    let handle = state.find_account(id)?.handle();
    // Remove the keychain entry first; if it fails the metadata stays so the
    // user can retry. The reverse order would leave a token with no owner.
    // `?` flows typed `AuthError` through `From<AuthError>` for the same
    // hint-aware surface `sign_in` returns.
    state.token_source.remove(&handle)?;

    state
        .store
        .remove(id)
        .map_err(|_| AuthCommandError::Internal)?;

    // Stop the sync worker's per-account loop for this id and clear its slot
    // from the state map. Best-effort; the listener swallows failures.
    state.notify_removed(id);

    Ok(())
}

/// Fire-and-forget reauth event the sync worker can call after a 401.
pub fn emit_reauth_required<R: Runtime>(app: &AppHandle<R>, account: &Account) {
    let payload = ReauthRequired {
        account_id: account.id,
        label: account.label.clone(),
    };
    if let Err(e) = app.emit(REAUTH_EVENT, payload) {
        tracing::warn!(event = REAUTH_EVENT, err = %e, "failed to emit reauth event");
    }
}

pub(super) fn internal(message: &str) -> AuthCommandError {
    tracing::error!(message, "auth internal error");
    AuthCommandError::Internal
}

/// Wires `AuthState` into the running Tauri app. Called from `lib.rs::setup`
/// after the SQLite cache is open so we can share its connection handle.
pub fn install<R: Runtime>(app: &AppHandle<R>, db: DbHandle) -> Result<(), String> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("resolve app data dir: {e}"))?;
    std::fs::create_dir_all(&data_dir).map_err(|e| format!("create app data dir: {e}"))?;
    let state = AuthState::new(db, &data_dir)?;
    app.manage(state);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_token_updated_default_impl_is_a_noop() {
        // The trait default exists so existing listeners (and the test
        // `NoopAccountListener`) don't need to opt in. Exercising it here
        // documents the contract.
        let listener = NoopAccountListener;
        listener.on_token_updated(42);
    }

    // ────── AuthError -> AuthCommandError mapping (issue #240) ──────

    #[test]
    fn backend_unavailable_keeps_its_platform_hint() {
        // The renderer keys on `kind: "keychain_unavailable"` to show a
        // platform-specific install hint. The hint string must survive the
        // From<AuthError> conversion verbatim.
        let err: AuthCommandError = AuthError::Keychain(KeychainError::BackendUnavailable {
            hint: "Install libsecret/gnome-keyring and ensure it's running.".into(),
        })
        .into();
        match err {
            AuthCommandError::KeychainUnavailable { hint } => {
                assert!(hint.contains("libsecret"));
            }
            other => panic!("expected KeychainUnavailable, got {other:?}"),
        }
    }

    #[test]
    fn access_denied_maps_to_a_distinct_arm() {
        let err: AuthCommandError = AuthError::Keychain(KeychainError::AccessDenied).into();
        assert!(matches!(err, AuthCommandError::KeychainAccessDenied));
    }

    #[test]
    fn keychain_errors_without_user_facing_copy_fall_back_to_internal() {
        for error in [
            KeychainError::Corrupted,
            KeychainError::Other("unspecified".into()),
        ] {
            let err: AuthCommandError = AuthError::Keychain(error).into();
            assert!(matches!(err, AuthCommandError::Internal), "got {err:?}");
        }
    }

    // ────── Serialised shapes the renderer keys on ──────

    #[test]
    fn errors_serialise_with_a_snake_case_kind_and_their_fields() {
        let cases = [
            (
                AuthCommandError::KeychainUnavailable { hint: "x".into() },
                serde_json::json!({ "kind": "keychain_unavailable", "hint": "x" }),
            ),
            (
                AuthCommandError::KeychainAccessDenied,
                serde_json::json!({ "kind": "keychain_access_denied" }),
            ),
            (
                AuthCommandError::CodeExpired,
                serde_json::json!({ "kind": "code_expired" }),
            ),
            (
                AuthCommandError::UnknownClient,
                serde_json::json!({ "kind": "unknown_client" }),
            ),
            (
                AuthCommandError::Refused { code: "x".into() },
                serde_json::json!({ "kind": "refused", "code": "x" }),
            ),
            (
                AuthCommandError::MissingScopes {
                    missing: vec!["repo".into()],
                },
                serde_json::json!({ "kind": "missing_scopes", "missing": ["repo"] }),
            ),
            (
                AuthCommandError::LoginMismatch {
                    expected_login: "ada".into(),
                    actual_login: "grace".into(),
                },
                serde_json::json!({
                    "kind": "login_mismatch",
                    "expected_login": "ada",
                    "actual_login": "grace",
                }),
            ),
            (
                AuthCommandError::DuplicateAccount {
                    existing_label: "Work".into(),
                    login: "ada".into(),
                },
                serde_json::json!({
                    "kind": "duplicate_account",
                    "existing_label": "Work",
                    "login": "ada",
                }),
            ),
        ];
        for (error, expected) in cases {
            assert_eq!(serde_json::to_value(&error).unwrap(), expected);
        }
    }
}
