import {
  createMemoryHistory,
  createRouter,
  createWebHistory,
  type RouteRecordRaw,
  type RouterHistory,
} from "vue-router";

import { ignoreAddressLimit, welcomeRedirect } from "@/lib/routing";
import { useAccountsStore } from "@/stores/accounts";
import ActivityView from "@/views/ActivityView.vue";
import ArchiveView from "@/views/ArchiveView.vue";
import GuideView from "@/views/GuideView.vue";
import InboxView from "@/views/InboxView.vue";
import ListView from "@/views/ListView.vue";
import SettingsView from "@/views/SettingsView.vue";
import StatsView from "@/views/StatsView.vue";
import WelcomeView from "@/views/WelcomeView.vue";

const SETTINGS_PANELS = [
  "inbox",
  "accounts",
  "repositories",
  "sync",
  "appearance",
  "about",
] as const;

function isSettingsPanel(value: unknown): boolean {
  return (
    typeof value === "string" &&
    SETTINGS_PANELS.some((panel) => panel === value)
  );
}

const routes: RouteRecordRaw[] = [
  {
    path: "/",
    name: "inbox",
    component: InboxView,
  },
  {
    path: "/welcome",
    name: "welcome",
    component: WelcomeView,
  },
  {
    path: "/activity",
    name: "activity",
    component: ActivityView,
  },
  {
    path: "/stats",
    name: "stats",
    component: StatsView,
  },
  {
    path: "/list/:name",
    name: "list",
    component: ListView,
  },
  {
    path: "/view/:id",
    name: "view",
    component: ListView,
  },
  {
    path: "/archive",
    name: "archive",
    component: ArchiveView,
  },
  {
    path: "/guide",
    name: "guide",
    component: GuideView,
  },
  {
    path: "/settings",
    redirect: "/settings/inbox",
  },
  {
    path: "/settings/:panel",
    name: "settings",
    component: SettingsView,
    beforeEnter: (to) => {
      return isSettingsPanel(to.params.panel) ? true : "/settings/inbox";
    },
  },
  {
    path: "/:pathMatch(.*)*",
    redirect: "/",
  },
];

ignoreAddressLimit(window.history);

/**
 * The website shows the demo in a frame. A history of its own leaves the Back
 * button to the website, and `?at=` says where the frame starts.
 */
function demoHistory(): RouterHistory {
  const history = createMemoryHistory();
  history.replace(new URLSearchParams(window.location.search).get("at") ?? "/");
  return history;
}

export const router = createRouter({
  history: import.meta.env.MODE === "demo" ? demoHistory() : createWebHistory(),
  routes,
});

router.beforeEach(async (to) => {
  const accounts = useAccountsStore();
  await accounts.ensureLoaded();
  const redirect = welcomeRedirect(to.path, {
    loaded: accounts.loaded,
    accountCount: accounts.accounts.length,
  });
  return redirect ?? true;
});
