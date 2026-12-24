import { createRouter, createWebHistory, type RouteRecordRaw } from "vue-router";

import InboxView from "@/views/InboxView.vue";
import ListView from "@/views/ListView.vue";

const routes: RouteRecordRaw[] = [
  {
    path: "/",
    name: "inbox",
    component: InboxView,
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
    path: "/:pathMatch(.*)*",
    redirect: "/",
  },
];

export const router = createRouter({
  history: createWebHistory(),
  routes,
});
