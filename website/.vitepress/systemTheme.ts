import type { Plugin, Rule } from "postcss";

const LIGHT = ':root[data-theme="light"]';
const SYSTEM_LIGHT = ":root:not([data-theme])";
const PRINT = ':root:not([data-theme="light"])';

/**
 * Dark is the base of every style, and the light theme stands under
 * `:root[data-theme="light"]`, as in tokens.css. Each light rule gets two copies:
 * one for a light system and one for print. A media query needs no script and never
 * shows the other theme first.
 */
export function systemTheme(): Plugin {
  return {
    postcssPlugin: "prism-system-theme",
    Once(root, { AtRule }) {
      const rules: Rule[] = [];
      root.walkRules((rule) => {
        if (rule.selectors.some((selector) => selector.startsWith(LIGHT))) rules.push(rule);
      });
      for (const rule of rules) {
        const copy = (params: string, prefix: string) => {
          const selectors = rule.selectors
            .filter((selector) => selector.startsWith(LIGHT))
            .map((selector) => prefix + selector.slice(LIGHT.length))
            .join(", ");
          const atRule = new AtRule({ name: "media", params });
          atRule.append(rule.clone({ selector: selectors }));
          return atRule;
        };
        const light = copy("(prefers-color-scheme: light)", SYSTEM_LIGHT);
        rule.after(light);
        light.after(copy("print", PRINT));
      }
    },
  };
}
