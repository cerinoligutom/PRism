import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import SectionIcon from "@/components/ui/SectionIcon.vue";
import { tooltipOf } from "@/testing/tooltips";
import GroupHead from "./GroupHead.vue";

describe("GroupHead", () => {
  it("shows only a fixed heading for a day", () => {
    const wrapper = mount(GroupHead, { props: { title: "Today" } });
    expect(wrapper.get("header").classes()).toContain("group-head--fixed");
    expect(wrapper.get("h2").text()).toBe("Today");
    expect(wrapper.find(".group-head__toggle").exists()).toBe(false);
    expect(wrapper.find(".group-head__info").exists()).toBe(false);
    expect(wrapper.find(".group-head__count").exists()).toBe(false);
    expect(wrapper.find(".group-head__sum").exists()).toBe(false);
    expect(wrapper.find(".group-head__end").exists()).toBe(false);
  });

  it("folds from its title", async () => {
    const wrapper = mount(GroupHead, { props: { title: "acme/web", folded: false } });
    expect(wrapper.get(".group-head__toggle").attributes("aria-expanded")).toBe("true");
    expect(wrapper.get(".group-head__toggle").find("svg").exists()).toBe(true);
    await wrapper.get(".group-head__toggle").trigger("click");
    expect(wrapper.emitted("toggle")).toEqual([[]]);
    await wrapper.setProps({ folded: true });
    expect(wrapper.get(".group-head__toggle").attributes("aria-expanded")).toBe("false");
  });

  it("puts the section icon between the chevron and the name when given a section", () => {
    const wrapper = mount(GroupHead, {
      props: { title: "Needs your review", folded: false, section: "needs_review" },
    });
    const toggle = wrapper.get(".group-head__toggle");
    const children = Array.from(toggle.element.children);
    expect(children[0]?.tagName.toLowerCase()).toBe("svg");
    expect(children[1]?.classList.contains("section-icon")).toBe(true);
    expect(children[1]?.classList.contains("tone--review")).toBe(true);
    expect(children[2]?.classList.contains("group-head__name")).toBe(true);
    expect(wrapper.findComponent(SectionIcon).props("section")).toBe("needs_review");

    const bare = mount(GroupHead, { props: { title: "acme/web", folded: false } });
    expect(bare.findComponent(SectionIcon).exists()).toBe(false);
    expect(bare.get(".group-head__toggle").element.children).toHaveLength(2);
  });

  it("renders the explanation, count, sums and right slot", async () => {
    const wrapper = mount(GroupHead, {
      props: {
        title: "acme/web",
        folded: false,
        explanation: "Why this group.",
        count: 7,
        fresh: 2,
        needYou: 1,
        failing: 3,
      },
      slots: { default: '<button class="slot-button">Open all</button>' },
    });
    expect(wrapper.get(".group-head__count").text()).toBe("7");
    expect(wrapper.get(".group-head__new").text()).toBe("2 new");
    expect(wrapper.get(".group-head__you").text()).toBe("1 needs you");
    expect(wrapper.get(".group-head__failing").text()).toBe("3 failing");
    const sign = wrapper.get(".group-head__failing").findComponent(PRismCheckSign);
    expect(sign.props("state")).toBe("failed");
    expect(sign.props("size")).toBe(12);
    expect(wrapper.find('button[aria-label="About acme/web"]').exists()).toBe(true);
    expect(wrapper.get(".group-head__end .slot-button").text()).toBe("Open all");
    await wrapper.get('button[aria-label="About acme/web"]').trigger("click");
    await wrapper.get(".slot-button").trigger("click");
    expect(wrapper.emitted("toggle")).toBeUndefined();
  });

  it("explains the section icon, which still folds", async () => {
    const wrapper = mount(GroupHead, {
      props: {
        title: "Needs your review",
        section: "needs_review",
        folded: false,
        explanation: "You were asked to review.",
      },
    });
    expect(tooltipOf(wrapper, ".section-icon")).toMatchObject({
      text: "You were asked to review.",
      side: "left",
    });
    await wrapper.get(".section-icon").trigger("click");
    expect(wrapper.emitted("toggle")).toEqual([[]]);
  });

  it("leaves out zero sums", () => {
    const wrapper = mount(GroupHead, {
      props: { title: "acme/web", count: 0, fresh: 0, needYou: 0, failing: 0 },
    });
    expect(wrapper.get(".group-head__count").text()).toBe("0");
    expect(wrapper.find(".group-head__new").exists()).toBe(false);
    expect(wrapper.find(".group-head__you").exists()).toBe(false);
    expect(wrapper.find(".group-head__failing").exists()).toBe(false);
  });
});
