import type { Theme } from "vitepress";

import "@fontsource-variable/mona-sans/wght.css";
import "@/assets/styles/tokens.css";
import "@/assets/styles/primitives.css";
import "./styles/base.css";

import SiteLayout from "./SiteLayout.vue";
import SitePicture from "./ui/SitePicture.vue";
import WhatsNew from "./shell/WhatsNew.vue";

export default {
  Layout: SiteLayout,
  enhanceApp({ app }) {
    app.component("SitePicture", SitePicture);
    app.component("WhatsNew", WhatsNew);
  },
} satisfies Theme;
