import { detectOs, keychainName, type OsName } from "@/lib/platform";

const SOMETHING_WRONG = "Something went wrong. Try again.";

export interface AccountErrorInfo {
  readonly message: string;
  readonly retryable: boolean;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function text(value: unknown, fallback = ""): string {
  return typeof value === "string" ? value : fallback;
}

/**
 * Turn an `AccountError` from the backend into the sentence shown to the
 * person, and say whether trying again can help. `cancelled` returns null
 * because choosing to stop isn't a failure to report.
 */
export function accountErrorInfo(
  error: unknown,
  os: OsName = detectOs(),
): AccountErrorInfo | null {
  if (!isRecord(error)) return { message: SOMETHING_WRONG, retryable: true };
  const kind = text(error.kind);
  switch (kind) {
    case "cancelled":
      return null;
    case "network":
      return {
        message: "PRism couldn't reach GitHub. Check your connection and try again.",
        retryable: true,
      };
    case "declined":
      return { message: "The request was declined on GitHub.", retryable: true };
    case "code_expired":
      return {
        message: "The code expired before it was approved. Start again to get a new one.",
        retryable: true,
      };
    case "build_not_accepted":
      return {
        message: "GitHub doesn't accept this version of PRism. A newer one may fix that.",
        retryable: false,
      };
    case "refused":
      return {
        message: `GitHub refused the sign-in (${text(error.code, "unknown")}).`,
        retryable: true,
      };
    case "missing_scopes": {
      const missing = Array.isArray(error.missing)
        ? error.missing.filter((item): item is string => typeof item === "string")
        : [];
      const scopes = missing.length > 0 ? missing.join(", ") : "repo";
      return {
        message: `GitHub didn't grant ${scopes}, which PRism needs. Try again and approve everything it asks for.`,
        retryable: true,
      };
    }
    case "different_login": {
      const actual = text(error.actual, "another account");
      const expected = text(error.expected, "this account");
      return {
        message: `You signed in as ${actual}, but this account is ${expected}. Switch to ${expected} on GitHub and try again.`,
        retryable: true,
      };
    }
    case "already_connected": {
      const login = text(error.login, "This account");
      const label = text(error.label);
      const connected =
        label.length === 0 || label === login
          ? `${login} is already connected.`
          : `${login} is already connected as ${label}.`;
      return {
        message: `${connected} Switch to the other account on GitHub and try again.`,
        retryable: true,
      };
    }
    case "not_found":
      return { message: "This account isn't connected any more.", retryable: false };
    case "keychain_unavailable": {
      const hint = text(error.hint).trim();
      const base = `PRism can't reach ${keychainName(os)}.`;
      return {
        message: hint.length === 0 ? base : `${base} ${hint}`,
        retryable: true,
      };
    }
    case "keychain_denied": {
      const name = keychainName(os);
      const capitalised = `${name.charAt(0).toUpperCase()}${name.slice(1)}`;
      return {
        message: `${capitalised} refused access. Allow it for PRism and try again.`,
        retryable: true,
      };
    }
    default:
      return { message: SOMETHING_WRONG, retryable: true };
  }
}

/** The sentence for an account failure, or null when it was cancelled. */
export function accountErrorMessage(
  error: unknown,
  os?: OsName,
): string | null {
  return accountErrorInfo(error, os)?.message ?? null;
}
