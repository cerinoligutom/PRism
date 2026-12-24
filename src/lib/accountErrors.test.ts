import { describe, expect, it } from "vitest";

import { accountErrorInfo, accountErrorMessage } from "./accountErrors";

describe("accountErrorInfo", () => {
  it.each([
    ["network", "PRism couldn't reach GitHub. Check your connection and try again.", true],
    ["declined", "The request was declined on GitHub.", true],
    [
      "code_expired",
      "The code expired before it was approved. Start again to get a new one.",
      true,
    ],
    [
      "build_not_accepted",
      "GitHub doesn't accept this version of PRism. A newer one may fix that.",
      false,
    ],
    ["not_found", "This account isn't connected any more.", false],
    ["internal", "Something went wrong. Try again.", true],
  ] as const)("describes %s", (kind, message, retryable) => {
    expect(accountErrorInfo({ kind }, "macos")).toEqual({ message, retryable });
  });

  it.each([
    ["macos", "the macOS keychain", "The macOS keychain"],
    ["windows", "Windows Credential Manager", "Windows Credential Manager"],
    ["linux", "your desktop's keyring", "Your desktop's keyring"],
  ] as const)("names the sign-in store on %s", (os, name, capitalised) => {
    expect(accountErrorInfo({ kind: "keychain_unavailable", hint: "Unlock it." }, os)).toEqual({
      message: `PRism can't reach ${name}. Unlock it.`,
      retryable: true,
    });
    expect(accountErrorInfo({ kind: "keychain_denied" }, os)).toEqual({
      message: `${capitalised} refused access. Allow it for PRism and try again.`,
      retryable: true,
    });
    expect(accountErrorMessage({ kind: "keychain_denied" }, os)).toBe(
      `${capitalised} refused access. Allow it for PRism and try again.`,
    );
    if (os !== "macos") {
      expect(accountErrorMessage({ kind: "keychain_denied" }, os)).not.toContain("keychain");
    }
  });

  it("fills in the values in refused, scopes, login and keychain errors", () => {
    expect(accountErrorInfo({ kind: "refused", code: "bad_code" })).toEqual({
      message: "GitHub refused the sign-in (bad_code).",
      retryable: true,
    });
    expect(accountErrorInfo({ kind: "missing_scopes", missing: ["repo"] })).toEqual({
      message:
        "GitHub didn't grant repo, which PRism needs. Try again and approve everything it asks for.",
      retryable: true,
    });
    expect(
      accountErrorInfo({
        kind: "different_login",
        expected: "ada",
        actual: "ben",
      }),
    ).toEqual({
      message:
        "You signed in as ben, but this account is ada. Switch to ada on GitHub and try again.",
      retryable: true,
    });
    expect(
      accountErrorInfo({ kind: "keychain_unavailable", hint: "Unlock it." }, "macos"),
    ).toEqual({
      message: "PRism can't reach the macOS keychain. Unlock it.",
      retryable: true,
    });
  });

  it("leaves out the label when it is the same as the login", () => {
    expect(
      accountErrorInfo({ kind: "already_connected", login: "ada", label: "ada" }),
    ).toEqual({
      message:
        "ada is already connected. Switch to the other account on GitHub and try again.",
      retryable: true,
    });
    expect(
      accountErrorInfo({ kind: "already_connected", login: "ada", label: "Work" }),
    ).toEqual({
      message:
        "ada is already connected as Work. Switch to the other account on GitHub and try again.",
      retryable: true,
    });
  });

  it("does not show a failure for a cancelled sign-in", () => {
    expect(accountErrorInfo({ kind: "cancelled" })).toBeNull();
    expect(accountErrorMessage({ kind: "cancelled" })).toBeNull();
  });

  it("falls back to a plain sentence for unknown failures", () => {
    expect(accountErrorInfo({ kind: "something_else" })).toEqual({
      message: "Something went wrong. Try again.",
      retryable: true,
    });
    expect(accountErrorInfo(new Error("boom"))).toEqual({
      message: "Something went wrong. Try again.",
      retryable: true,
    });
  });
});
