import { createRouter, createWebHistory, type RouteRecordRaw } from "vue-router";

import InboxView from "@/views/InboxView.vue";

const routes: RouteRecordRaw[] = [
  {
    path: "/",
    name: "inbox",
    component: InboxView,
  },
  {
    path: "/:pathMatch(.*)*",
    redirect: "/",
  },
];

export const router = createRouter({
  history: createWebHistory(),
  routes,
});
