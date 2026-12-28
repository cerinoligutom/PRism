import type { Theme } from "vitepress";

import "@fontsource-variable/mona-sans/wght.css";
import "@/assets/styles/tokens.css";
import "@/assets/styles/primitives.css";
import "./styles/base.css";
import "./styles/doc.css";

import * as docsComponents from "./docs";
import SiteLayout from "./SiteLayout.vue";
import SitePicture from "./ui/SitePicture.vue";

export default {
  Layout: SiteLayout,
  enhanceApp({ app }) {
    app.component("SitePicture", SitePicture);
    for (const [name, component] of Object.entries(docsComponents)) {
      app.component(name, component);
    }
  },
} satisfies Theme;
