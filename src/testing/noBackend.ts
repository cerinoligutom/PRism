import { vi } from "vitest";

import type { Backend } from "@/api/backend";

// The real one starts loading the demo as soon as something imports it, and a
// short test ends before that's done. This one never answers. A test that needs
// answers mocks "@/api" itself, and that counts instead.
vi.mock("@/api", () => {
  const backend = new Proxy({} as Backend, {
    get: (_, name) =>
      name === "on" ? () => () => undefined : () => new Promise(() => undefined),
  });
  return { backend };
});
