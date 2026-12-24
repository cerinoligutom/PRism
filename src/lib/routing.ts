export interface AccountLoadState {
  readonly loaded: boolean;
  readonly accountCount: number;
}

/**
 * Where a route should go once accounts have loaded. `null` means stay where
 * it is; when accounts haven't loaded nothing moves.
 */
export function welcomeRedirect(
  path: string,
  state: AccountLoadState,
): string | null {
  if (!state.loaded) return null;
  if (state.accountCount === 0) return path === "/welcome" ? null : "/welcome";
  return path === "/welcome" ? "/" : null;
}

/** Whether a page can show a pull request next to its content. */
export function hasPane(path: string): boolean {
  return (
    path !== "/welcome" &&
    !path.startsWith("/settings") &&
    !path.startsWith("/guide")
  );
}

/**
 * WebKit refuses more than 100 changes of the address in ten seconds, or in
 * thirty on older systems. The router answers that by loading the page again,
 * which loses your place in the list. Nobody sees PRism's address, so it may
 * lag behind instead.
 */
export function ignoreAddressLimit(history: History): void {
  for (const name of ["pushState", "replaceState"] as const) {
    const change = history[name].bind(history);
    history[name] = (...args: Parameters<History["pushState"]>) => {
      try {
        change(...args);
      } catch (error) {
        if (!(error instanceof DOMException && error.name === "SecurityError")) throw error;
      }
    };
  }
}

/** A single query value, or the first one when it repeats. */
export function queryText(value: unknown): string | null {
  if (typeof value === "string") return value;
  if (Array.isArray(value) && typeof value[0] === "string") return value[0];
  return null;
}

/** Copy a route query, leaving out the named parameters. */
export function copyQueryExcept(
  query: Readonly<Record<string, unknown>>,
  names: readonly string[],
): Record<string, string | string[]> {
  const omit = new Set(names);
  const result: Record<string, string | string[]> = {};
  for (const [name, value] of Object.entries(query)) {
    if (omit.has(name)) continue;
    if (typeof value === "string") {
      result[name] = value;
    } else if (Array.isArray(value)) {
      result[name] = value.filter((item): item is string => typeof item === "string");
    }
  }
  return result;
}
