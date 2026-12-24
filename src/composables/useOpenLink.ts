import { backend } from "@/api";
import { useToastStore } from "@/stores/toast";

export function useOpenLink() {
  const toast = useToastStore();

  async function openLink(url: string): Promise<boolean> {
    try {
      await backend.openUrl(url);
      return true;
    } catch {
      toast.show("Couldn't open the link.", { variant: "danger" });
      return false;
    }
  }

  async function openGitHubAccess(): Promise<boolean> {
    try {
      const url = await backend.githubAccessUrl();
      return await openLink(url);
    } catch {
      toast.show("Couldn't open the link.", { variant: "danger" });
      return false;
    }
  }

  return { openLink, openGitHubAccess };
}
