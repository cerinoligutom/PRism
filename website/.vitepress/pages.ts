// Every page of the docs, in the order of the sidebar. The sidebar, "Before" and
// "Next", and the group above a title all come from here.

export interface DocsPage {
  readonly path: string;
  readonly title: string;
}

export interface DocsGroup {
  readonly title: string;
  readonly pages: readonly DocsPage[];
}

export const DOCS: readonly DocsGroup[] = [
  {
    title: "Start",
    pages: [
      { path: "/docs/install", title: "Install" },
      { path: "/docs/sign-in", title: "Sign in" },
    ],
  },
  {
    title: "Every day",
    pages: [
      { path: "/docs/read-a-row", title: "Read a row" },
      { path: "/docs/inbox", title: "The inbox" },
      { path: "/docs/opened", title: "An opened pull request" },
      { path: "/docs/notifications", title: "Notifications and the menu" },
      { path: "/docs/search", title: "Search and your own views" },
      { path: "/docs/keyboard", title: "Keyboard" },
    ],
  },
  {
    title: "Look back",
    pages: [
      { path: "/docs/activity", title: "What you missed" },
      { path: "/docs/stats", title: "Stats about your work" },
    ],
  },
  {
    title: "Make it yours",
    pages: [
      { path: "/docs/settings", title: "Settings" },
      { path: "/docs/accounts", title: "Accounts and repositories" },
    ],
  },
  {
    title: "Help",
    pages: [
      { path: "/docs/questions", title: "Questions" },
      { path: "/docs/rules", title: "How PRism decides" },
      { path: "/docs/missing-pull-requests", title: "Missing pull requests" },
      { path: "/docs/your-data", title: "Your data" },
      { path: "/docs/problems", title: "When something's wrong" },
    ],
  },
];

const REPOSITORY = "https://github.com/cerinoligutom/PRism";

export const LINKS = {
  repository: REPOSITORY,
  releases: `${REPOSITORY}/releases`,
  report: `${REPOSITORY}/issues/new/choose`,
  licence: `${REPOSITORY}/blob/main/LICENSE`,
} as const;
