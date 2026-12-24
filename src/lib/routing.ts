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
