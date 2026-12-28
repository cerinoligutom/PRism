import type { Theme } from "vitepress";

import "@fontsource-variable/mona-sans/wght.css";
import "@/assets/styles/tokens.css";
import "@/assets/styles/primitives.css";
import "./styles/motion.css";
import "./styles/base.css";
import "./styles/doc.css";
import "./styles/home.css";

import * as docsComponents from "./docs";
import WhatsNew from "./shell/WhatsNew.vue";
import SiteLayout from "./SiteLayout.vue";
import DownloadFiles from "./ui/DownloadFiles.vue";
import SitePicture from "./ui/SitePicture.vue";

/** What the Markdown of the docs uses by name. */
const COMPONENTS = { ...docsComponents, Downloads: DownloadFiles, SitePicture, WhatsNew };

export default {
  Layout: SiteLayout,
  enhanceApp({ app }) {
    for (const [name, component] of Object.entries(COMPONENTS)) app.component(name, component);
  },
} satisfies Theme;
