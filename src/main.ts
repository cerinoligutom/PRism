import { createApp } from "vue";
import { createPinia } from "pinia";

import "@fontsource/mona-sans/latin-300.css";
import "@fontsource/mona-sans/latin-400.css";
import "@fontsource/mona-sans/latin-500.css";
import "@fontsource/mona-sans/latin-600.css";
import "@fontsource/mona-sans/latin-700.css";

import App from "./App.vue";
import { router } from "./router";
import { useAppearanceStore } from "./stores/appearance";

import "./assets/styles/main.css";
import "./assets/styles/markdown.css";

async function boot(): Promise<void> {
  const app = createApp(App);
  const pinia = createPinia();
  app.use(pinia);
  app.use(router);
  useAppearanceStore().hydrate();
  await router.isReady();
  app.mount("#app");
}

void boot();
