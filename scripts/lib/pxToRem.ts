import { sep } from "node:path";

import type { Declaration, Plugin, Rule } from "postcss";

/**
 * Styles are written in px of the default text size. The build turns every
 * length into rem, so that the font size of the root, which the text size
 * setting changes, scales everything together.
 */

const LENGTH = /(?<![\w.-])(-?(?:\d*\.)?\d+)px\b/g;
const SIZE_AT_RULE = /\b(?:width|height)\b/;
const ROOT_SELECTOR = /^(?:html|:root)/;

/** A line of 1px stays one. A little thicker, it would look uneven, because screens only draw whole pixels. */
function inRem(text: string): string {
  return text.replace(LENGTH, (whole, pixels: string) => {
    const amount = Number(pixels);
    return Math.abs(amount) <= 1 ? whole : `${amount / 16}rem`;
  });
}

/** A stroke counts in the units of its drawing, which grows with the icon. Tailwind writes `2` as `2px` there. */
function isStroke(prop: string): boolean {
  return prop === "stroke" || prop.startsWith("stroke-");
}

/** What 1rem is can't be written in rem. */
function isRootFontSize({ prop, parent }: Declaration): boolean {
  return (
    prop === "font-size" &&
    parent?.type === "rule" &&
    ROOT_SELECTOR.test((parent as Rule).selector)
  );
}

interface Options {
  /** Only the styles of files in this folder are turned into rem. */
  readonly within?: string;
}

export function pxToRem({ within }: Options = {}): Plugin {
  return {
    postcssPlugin: "prism-px-to-rem",
    Once(root) {
      if (within !== undefined && !root.source?.input.file?.startsWith(within + sep)) return;
      root.walkAtRules("media", (rule) => {
        if (SIZE_AT_RULE.test(rule.params)) {
          throw rule.error(
            "A media query with width or height doesn't follow the text size. Use a container query, or useWidth for the layout of a whole page.",
          );
        }
      });
      root.walkDecls((decl) => {
        if (isStroke(decl.prop) || isRootFontSize(decl)) return;
        decl.value = inRem(decl.value);
      });
      root.walkAtRules("container", (rule) => {
        rule.params = inRem(rule.params);
      });
    },
  };
}
