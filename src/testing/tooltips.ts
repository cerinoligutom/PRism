import type { BaseWrapper } from "@vue/test-utils";

import PRismTooltip from "@/components/ui/PRismTooltip.vue";

type Searchable = Pick<BaseWrapper<Node>, "find" | "findAll" | "findAllComponents">;

/** What the tooltip right around the first match has been given. */
export function tooltipOf(wrapper: Searchable, selector: string) {
  const target = wrapper.find(selector).element;
  const around = wrapper
    .findAllComponents(PRismTooltip)
    .filter((tooltip) => tooltip.findAll(selector).some((match) => match.element === target));
  const closest = around[around.length - 1];
  if (closest === undefined) throw new Error(`No tooltip around ${selector}`);
  return closest.props();
}
