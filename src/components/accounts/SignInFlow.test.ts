import { enableAutoUnmount, flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";

import type { Account, AccountError, SignInPrompt, SignInTarget } from "@/api/types";
import { accountErrorInfo } from "@/lib/accountErrors";
import SignInFlow from "./SignInFlow.vue";

const backendMock = vi.hoisted(() => ({
  listAccounts: vi.fn<() => Promise<Account[]>>(),
  signIn: vi.fn<
    (target: SignInTarget, onPrompt: (prompt: SignInPrompt) => void) => Promise<Account>
  >(),
  cancelSignIn: vi.fn<() => Promise<void>>(),
  openUrl: vi.fn<(url: string) => Promise<void>>(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const ADA: Account = {
  id: 1,
  login: "ada",
  label: "Personal",
  avatar_url: null,
  scopes: [],
};

const PROMPT: SignInPrompt = {
  user_code: "WDJB-MJHT",
  verification_uri: "https://github.com/login/device",
};

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

const writeText = vi.fn<(text: string) => Promise<void>>();

async function mountFlow(options: { autoStart?: boolean; layout?: "welcome" | "dialog" } = {}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const wrapper = mount(SignInFlow, {
    props: {
      target: { kind: "new", label: "" },
      autoStart: options.autoStart ?? false,
      layout: options.layout ?? "welcome",
    },
    global: { plugins: [pinia] },
    attachTo: document.body,
  });
  return { wrapper };
}

function focusedText(): string | undefined {
  return document.activeElement?.textContent?.trim();
}

enableAutoUnmount(afterEach);

describe("SignInFlow", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.listAccounts.mockResolvedValue([ADA]);
    backendMock.cancelSignIn.mockResolvedValue(undefined);
    backendMock.openUrl.mockResolvedValue(undefined);
    writeText.mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
  });

  it("waits with the button busy until the code arrives, then shows the code", async () => {
    const pending = deferred<Account>();
    let prompt: ((value: SignInPrompt) => void) | null = null;
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      prompt = onPrompt;
      return pending.promise;
    });
    const { wrapper } = await mountFlow();
    expect(wrapper.text()).toContain("See where you're needed");
    const button = wrapper.get(".welcome__act button");
    await button.trigger("click");
    await nextTick();
    expect(wrapper.find(".welcome__act button").attributes("aria-disabled")).toBe("true");
    expect(wrapper.find(".welcome__act button").attributes("aria-busy")).toBe("true");
    expect(wrapper.find(".welcome__act button .icon--spin").exists()).toBe(true);
    expect(backendMock.signIn).toHaveBeenCalledWith(
      { kind: "new", label: "" },
      expect.any(Function),
    );
    if (prompt === null) throw new Error("sign-in did not ask for a code");
    (prompt as (value: SignInPrompt) => void)(PROMPT);
    await nextTick();
    expect(wrapper.text()).toContain("Enter this code on GitHub");
    expect(wrapper.text()).toContain("GitHub asks for it, then for your approval.");
    expect(wrapper.get(".code").attributes("aria-label")).toContain("WDJB-MJHT");
    expect(wrapper.text()).toContain("Copy the code and open GitHub");
    expect(wrapper.get(".waiting-line").text()).toContain(
      "Waiting for you to approve it on GitHub",
    );
    expect(wrapper.get(".waiting-line").attributes("role")).toBe("status");

    pending.resolve(ADA);
    await flushPromises();
    expect(wrapper.emitted("signed-in")?.[0]).toEqual([ADA]);
    expect(backendMock.listAccounts).toHaveBeenCalledOnce();
  });

  it("copies the code, opens GitHub and remembers that it opened", async () => {
    const pending = deferred<Account>();
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      onPrompt(PROMPT);
      return pending.promise;
    });
    const { wrapper } = await mountFlow();
    await wrapper.get(".welcome__act button").trigger("click");
    await nextTick();
    await wrapper.get(".welcome__act button").trigger("click");
    await flushPromises();
    expect(writeText).toHaveBeenCalledWith("WDJB-MJHT");
    expect(backendMock.openUrl).toHaveBeenCalledWith(PROMPT.verification_uri);
    expect(wrapper.text()).toContain(
      "The code is copied. Paste it on the page that opened.",
    );
    const copyButton = wrapper.findAll(".welcome__act button")[0];
    expect(copyButton?.text()).toBe("Open GitHub again");
    expect(copyButton?.find(".lucide-external-link").exists()).toBe(true);
    expect(copyButton?.find(".lucide-copy").exists()).toBe(false);
  });

  it("still opens GitHub when copying fails and says to type the code", async () => {
    const pending = deferred<Account>();
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      onPrompt(PROMPT);
      return pending.promise;
    });
    writeText.mockRejectedValueOnce(new Error("denied"));
    const { wrapper } = await mountFlow();
    await wrapper.get(".welcome__act button").trigger("click");
    await nextTick();
    await wrapper.get(".welcome__act button").trigger("click");
    await flushPromises();
    expect(backendMock.openUrl).toHaveBeenCalledOnce();
    expect(wrapper.text()).toContain("Type this code on the page that opened.");
  });

  it("cancels the sign-in and returns to the start without an error", async () => {
    const pending = deferred<Account>();
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      onPrompt(PROMPT);
      return pending.promise;
    });
    const { wrapper } = await mountFlow();
    await wrapper.get(".welcome__act button").trigger("click");
    await nextTick();
    const cancel = wrapper.findAll(".welcome__act button").find((item) =>
      item.text() === "Cancel",
    );
    await cancel?.trigger("click");
    await flushPromises();
    expect(backendMock.cancelSignIn).toHaveBeenCalledOnce();
    expect(wrapper.text()).toContain("Sign in with GitHub");
    pending.reject({ kind: "cancelled" } satisfies AccountError);
    await flushPromises();
    expect(wrapper.find('[role="alert"]').exists()).toBe(false);
  });

  it("cancels an active sign-in when it is removed", async () => {
    const pending = deferred<Account>();
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      onPrompt(PROMPT);
      return pending.promise;
    });
    const { wrapper } = await mountFlow();
    await wrapper.get(".welcome__act button").trigger("click");
    await nextTick();
    wrapper.unmount();
    expect(backendMock.cancelSignIn).toHaveBeenCalledOnce();
  });

  it.each([
    ["network", { kind: "network" }],
    ["declined", { kind: "declined" }],
    ["code_expired", { kind: "code_expired" }],
    ["build_not_accepted", { kind: "build_not_accepted" }],
    ["refused", { kind: "refused", code: "bad" }],
    ["missing_scopes", { kind: "missing_scopes", missing: ["repo"] }],
    [
      "different_login",
      { kind: "different_login", expected: "ada", actual: "ben" },
    ],
    ["already_connected", { kind: "already_connected", login: "ada", label: "Work" }],
    ["not_found", { kind: "not_found" }],
    ["keychain_unavailable", { kind: "keychain_unavailable", hint: "Unlock it." }],
    ["keychain_denied", { kind: "keychain_denied" }],
    ["internal", { kind: "internal" }],
  ] as const)("shows the %s outcome", async (kind, error) => {
    backendMock.signIn.mockRejectedValueOnce(error);
    const { wrapper } = await mountFlow();
    await wrapper.get(".welcome__act button").trigger("click");
    await flushPromises();
    const alert = wrapper.get('[role="alert"]');
    expect(alert.text()).toBe(accountErrorInfo(error)?.message);
    const retry = wrapper.findAll(".welcome__act button").some(
      (button) => button.text() === "Try again",
    );
    expect(retry).toBe(kind !== "build_not_accepted" && kind !== "not_found");
  });

  it("keeps the focus on the next step, so Enter goes on", async () => {
    const pending = deferred<Account>();
    let prompt: (value: SignInPrompt) => void = () => undefined;
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      prompt = onPrompt;
      return pending.promise;
    });
    const { wrapper } = await mountFlow();
    await wrapper.get(".welcome__act button").trigger("click");
    await nextTick();
    prompt(PROMPT);
    await nextTick();
    expect(focusedText()).toBe("Copy the code and open GitHub");

    pending.reject({ kind: "code_expired" } satisfies AccountError);
    await flushPromises();
    expect(focusedText()).toBe("Try again");
  });

  it("starts immediately in the settings dialog and keeps the code there", async () => {
    const pending = deferred<Account>();
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      onPrompt(PROMPT);
      return pending.promise;
    });
    const { wrapper } = await mountFlow({ autoStart: true, layout: "dialog" });
    await flushPromises();
    expect(wrapper.text()).toContain("Copy the code and open GitHub");
    expect(wrapper.find(".welcome__title").exists()).toBe(false);
    expect(wrapper.findAll("button").some((button) => button.text() === "Cancel")).toBe(
      false,
    );
    expect(
      wrapper.findAll("button").some((button) => button.text() === "Try again"),
    ).toBe(false);
  });

  it("leaves the retry button to the dialog footer, but exposes whether it can try again", async () => {
    const pending = deferred<Account>();
    backendMock.signIn.mockImplementation((_target, onPrompt) => {
      onPrompt(PROMPT);
      return pending.promise;
    });
    const { wrapper } = await mountFlow({ autoStart: true, layout: "dialog" });
    await flushPromises();
    expect(wrapper.vm.canRetry).toBe(false);
    pending.reject({ kind: "network" } satisfies AccountError);
    await flushPromises();
    expect(wrapper.vm.canRetry).toBe(true);
    expect(wrapper.findAll("button").some((button) => button.text() === "Try again")).toBe(
      false,
    );
    await wrapper.vm.start();
    expect(backendMock.signIn).toHaveBeenCalledTimes(2);
  });
});
