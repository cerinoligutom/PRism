import type { Plugin } from "postcss";

const LIGHT = ':root[data-theme="light"]';

/**
 * The app puts its theme on <html> with a script. The website follows the system
 * alone, so what tokens.css says about the light theme goes into a media query,
 * which needs no script and never shows the other theme first.
 */
export function systemTheme(): Plugin {
  return {
    postcssPlugin: "prism-system-theme",
    Rule(rule, { AtRule }) {
      if (!rule.selectors.includes(LIGHT)) return;
      const others = rule.selectors.filter((selector) => selector !== LIGHT);
      if (others.length > 0) {
        rule.selectors = others;
        return;
      }
      const light = new AtRule({ name: "media", params: "(prefers-color-scheme: light)" });
      rule.replaceWith(light);
      rule.selector = ":root";
      light.append(rule);
    },
  };
}
