import { flushPromises, mount } from "@vue/test-utils";
import { beforeEach, describe, expect, it, vi } from "vitest";

const highlighterMock = vi.hoisted(() => ({
  loadLineHighlighter: vi.fn<
    (lang: string) => Promise<(lines: readonly string[]) => readonly (readonly {
      text: string;
      light: string | null;
      dark: string | null;
      italic: boolean;
      bold: boolean;
      underline: boolean;
    }[])[]>
  >(),
}));

vi.mock("@/lib/highlighter", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/lib/highlighter")>();
  return {
    ...actual,
    loadLineHighlighter: highlighterMock.loadLineHighlighter,
  };
});

import HunkView from "./HunkView.vue";

function tokensFor(lines: readonly string[]) {
  return lines.map((line) => [
    {
      text: line,
      light: "#111111",
      dark: "#eeeeee",
      italic: false,
      bold: false,
      underline: false,
    },
  ]);
}

describe("HunkView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    highlighterMock.loadLineHighlighter.mockResolvedValue(tokensFor);
  });

  it("puts the marker in its own element and highlights only the code after it", async () => {
    const wrapper = mount(HunkView, {
      props: {
        hunk:
          "  const a = 1;\n-const b = 2;\n+const b = 3;\n\\ No newline at end of file",
        path: "src/a.rs",
      },
    });
    await flushPromises();
    await wrapper.vm.$nextTick();
    expect(highlighterMock.loadLineHighlighter).toHaveBeenCalledWith("rust");
    expect(highlighterMock.loadLineHighlighter).toHaveBeenCalledTimes(1);
    const inputs = highlighterMock.loadLineHighlighter.mock.calls[0]?.[0];
    expect(typeof inputs).toBe("string");
    const lines = wrapper.findAll(".hunk__line");
    expect(lines).toHaveLength(4);
    expect(lines[0]?.classes()).not.toContain("a");
    expect(lines[0]?.classes()).not.toContain("d");
    expect(lines[1]?.classes()).toContain("d");
    expect(lines[2]?.classes()).toContain("a");
    const markers = wrapper.findAll(".hunk__marker");
    expect(markers.map((marker) => marker.element.textContent)).toEqual([" ", "-", "+"]);
    expect(wrapper.get(".hunk__marker--add").text()).toBe("+");
    expect(wrapper.get(".hunk__marker--del").text()).toBe("-");
    expect(wrapper.get(".hunk__marker--add").classes()).toContain("hunk__marker--add");
    expect(wrapper.get(".hunk__note").text()).toBe("\\ No newline at end of file");
    expect(lines[3]?.find(".hunk__token").exists()).toBe(false);
    expect(wrapper.findAll(".hunk__token").length).toBeGreaterThan(0);
  });

  it("passes only text after the marker to Shiki and leaves note lines out", async () => {
    const mock = vi.fn((lines: readonly string[]) => tokensFor(lines));
    highlighterMock.loadLineHighlighter.mockResolvedValueOnce(mock);
    const wrapper = mount(HunkView, {
      props: {
        hunk: "  let a = 1;\n-let b = 2;\n+let b = 3;\n\\ note",
        path: "src/a.rs",
      },
    });
    await flushPromises();
    await wrapper.vm.$nextTick();
    expect(mock).toHaveBeenCalledWith([" let a = 1;", "let b = 2;", "let b = 3;", ""]);
  });

  it("shows a hunk header as muted text without highlighting it", async () => {
    const loader = vi.fn((lines: readonly string[]) => tokensFor(lines));
    highlighterMock.loadLineHighlighter.mockResolvedValueOnce(loader);
    const wrapper = mount(HunkView, {
      props: {
        hunk: "@@ -1,8 +1,9 @@ fn name()\n context\n-old\n+new",
        path: "src/a.rs",
      },
    });
    await flushPromises();
    await wrapper.vm.$nextTick();
    const meta = wrapper.get(".hunk__meta");
    expect(meta.text()).toBe("@@ -1,8 +1,9 @@ fn name()");
    expect(meta.find(".hunk__token").exists()).toBe(false);
    expect(wrapper.findAll(".hunk__marker").map((marker) => marker.element.textContent)).toEqual([
      " ",
      "-",
      "+",
    ]);
    expect(loader).toHaveBeenCalledWith(["", "context", "old", "new"]);
  });

  it("stays plain for an unknown language", async () => {
    const wrapper = mount(HunkView, {
      props: { hunk: "+plain text", path: "README" },
    });
    await flushPromises();
    await wrapper.vm.$nextTick();
    expect(highlighterMock.loadLineHighlighter).not.toHaveBeenCalled();
    expect(wrapper.findAll(".hunk__token")).toHaveLength(0);
    expect(wrapper.get(".hunk__line").text()).toBe("+plain text");
  });
});
