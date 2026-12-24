import { describe, expect, it } from "vitest";

import type { Repository } from "@/api/types";
import {
  emptyRepositoriesText,
  MAX_OTHER_REPOSITORIES,
  parseRepoSlug,
  repositoryView,
  searchRepositories,
} from "./repositories";

function repo(
  owner: string,
  name: string,
  tracked = false,
  isPrivate = false,
): Repository {
  return { owner, name, is_private: isPrivate, is_tracked: tracked };
}

describe("repositories view", () => {
  it("sorts tracked first and then each group by name without case", () => {
    const list = [
      repo("vuejs", "Core"),
      repo("acme", "web", true),
      repo("acme", "API", true),
      repo("beta", "alpha"),
      repo("Alpha", "zeta"),
    ];
    const view = repositoryView(list, "");
    expect(view.tracked.map((item) => `${item.owner}/${item.name}`)).toEqual([
      "acme/API",
      "acme/web",
    ]);
    expect(view.others.map((item) => `${item.owner}/${item.name}`)).toEqual([
      "Alpha/zeta",
      "beta/alpha",
      "vuejs/Core",
    ]);
  });

  it("matches parts of owner/name without case", () => {
    const list = [
      repo("acme", "web"),
      repo("acme", "api"),
      repo("ada", "dotfiles"),
    ];
    expect(searchRepositories(list, "ac").map((item) => item.name)).toEqual([
      "web",
      "api",
    ]);
    expect(searchRepositories(list, "ACME/W").map((item) => item.name)).toEqual([
      "web",
    ]);
    expect(searchRepositories(list, "files").map((item) => item.name)).toEqual([
      "dotfiles",
    ]);
    expect(searchRepositories(list, "  ")).toHaveLength(3);
  });

  it("shows at most 100 others and says how many are left", () => {
    const list = Array.from({ length: 224 }, (_, index) =>
      repo("acme", `repo-${String(index).padStart(3, "0")}`),
    );
    const view = repositoryView(list, "");
    expect(view.others).toHaveLength(MAX_OTHER_REPOSITORIES);
    expect(view.othersTotal).toBe(224);
    expect(view.hiddenOthers).toBe(124);
  });

  it("says no repositories yet only with an empty search, and nothing matches after a search", () => {
    expect(emptyRepositoriesText("")).toBe(
      "No repositories yet. Type owner/name to track one.",
    );
    expect(emptyRepositoriesText("   ")).toBe(
      "No repositories yet. Type owner/name to track one.",
    );
    expect(emptyRepositoriesText("zzz")).toBe(
      "Nothing matches. Type owner/name to track a repository that isn't in the list.",
    );
  });

  it("parses owner/name and offers to track one that is missing", () => {
    expect(parseRepoSlug(" vuejs/core ")).toEqual({
      owner: "vuejs",
      name: "core",
      slug: "vuejs/core",
    });
    expect(parseRepoSlug("vuejs")).toBeNull();
    expect(parseRepoSlug("vuejs/core/extra")).toBeNull();
    expect(parseRepoSlug("vuejs/core extra")).toBeNull();

    const list = [repo("acme", "web", true)];
    expect(repositoryView(list, "vuejs/core").candidate?.slug).toBe("vuejs/core");
    expect(repositoryView(list, "acme/web").candidate).toBeNull();
  });
});
