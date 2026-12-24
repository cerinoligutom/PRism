import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismMark from "@/components/ui/PRismMark.vue";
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
    expect(wrapper.get(".group-head__failing").findComponent(PRismMark).props("size")).toBe(12);
    expect(wrapper.find('button[aria-label="About acme/web"]').exists()).toBe(true);
    expect(wrapper.get(".group-head__end .slot-button").text()).toBe("Open all");
    await wrapper.get('button[aria-label="About acme/web"]').trigger("click");
    await wrapper.get(".slot-button").trigger("click");
    expect(wrapper.emitted("toggle")).toBeUndefined();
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
