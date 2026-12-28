import { mount } from "@vue/test-utils";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ref } from "vue";
import OnThisPage from "./OnThisPage.vue";

vi.mock("vitepress", () => {
  const header = (title: string) => {
    const slug = title.toLowerCase();
    return { level: 2, title, slug, link: `#${slug}`, children: [] };
  };
  return {
    useData: () => ({ page: ref({ headers: ["Words", "Filters", "Views"].map(header) }) }),
  };
});

// The line beside the marked entry needs a layout, and doesn't decide which entry it is.
vi.mock("./useMarker", () => ({ useMarker: () => ref(false) }));

let list: ReturnType<typeof mount> | undefined;

/** The page has this text size, and "Filters" is this far below the top of the window. */
function mountAt(textSize: number, top: number): ReturnType<typeof mount> {
  document.documentElement.style.fontSize = `${textSize}px`;
  for (const [id, position] of [["words", -400], ["filters", top], ["views", 2000]] as const) {
    const heading = document.createElement("h2");
    heading.id = id;
    heading.getBoundingClientRect = () => new DOMRect(0, position, 600, 40);
    document.body.append(heading);
  }
  list = mount(OnThisPage, { attachTo: document.body });
  return list;
}

describe("OnThisPage", () => {
  afterEach(() => {
    list?.unmount();
    list = undefined;
    document.body.innerHTML = "";
    document.documentElement.style.fontSize = "";
  });

  // A heading somebody clicked stops 6rem below the top, as doc.css says.
  it.each([
    ["marks a heading that stopped below the header", 16, 96, "Filters"],
    ["marks it with larger text too, which leaves more space", 24, 144, "Filters"],
    ["doesn't mark a heading further down", 16, 200, "Words"],
    ["doesn't mark a heading further down with larger text", 24, 300, "Words"],
  ])("%s", async (_name, textSize, top, marked) => {
    const view = mountAt(textSize, top);
    await view.vm.$nextTick();

    expect(view.find("[aria-current]").text()).toBe(marked);
  });
});
