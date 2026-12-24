import { backend } from "@/api";

/** Opens a GitHub page in the browser, ignoring a closed window with no browser. */
export function openExternal(url: string | null | undefined): void {
  if (url === null || url === undefined || url === "") return;
  void backend.openUrl(url).catch(() => undefined);
}
