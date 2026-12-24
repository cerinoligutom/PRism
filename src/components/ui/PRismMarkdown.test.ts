// DOMPurify needs a complete DOM; in happy-dom it lets everything through.
// @vitest-environment jsdom
import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("vue-router", () => ({
  useRoute: () => ({ query: {}, path: "/", hash: "" }),
  useRouter: () => ({ push: vi.fn(), replace: vi.fn() }),
}));

import PRismMarkdown from "./PRismMarkdown.vue";

function b64url(value: string): string {
  return btoa(value).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

const EXPIRED = `h.${b64url(JSON.stringify({ exp: 1_700_000_000 }))}.s`;
const VALID = `h.${b64url(JSON.stringify({ exp: 4_102_444_800 }))}.s`;

function videoHtml(token: string): string {
  return `<video controls src="https://private-user-images.githubusercontent.com/1/2.mp4?jwt=${token}"></video>`;
}

function imageHtml(token: string): string {
  return `<p><img width="420" height="160" alt="A screenshot" src="https://private-user-images.githubusercontent.com/1/2.png?jwt=${token}"></p>`;
}

describe("PRismMarkdown", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
  });

  it("keeps callouts, icons, task lists, badges and details markup", async () => {
    const html =
      '<div class="markdown-alert markdown-alert-note"><p class="markdown-alert-title"><svg class="octicon octicon-info" viewBox="0 0 16 16"><path d="M0 0"></path></svg>Note</p><p>Body</p></div>' +
      '<ul class="contains-task-list"><li class="task-list-item"><input type="checkbox" disabled> First line<br>Second line</li></ul>' +
      '<p><img alt="build" src="data:image/svg+xml,%3Csvg%3E%3C/svg%3E"><img alt="tests" src="data:image/svg+xml,%3Csvg%3E%3C/svg%3E"></p>' +
      '<details open><summary><svg class="octicon" viewBox="0 0 16 16"><path d="M0 0"></path></svg> More</summary><p>Inside</p></details>';
    const wrapper = mount(PRismMarkdown, { props: { html } });
    await flushPromises();
    expect(wrapper.find(".markdown-alert-note .markdown-alert-title svg.octicon").exists()).toBe(true);
    expect(wrapper.find(".markdown-alert-title").text()).toBe("Note");
    expect(wrapper.findAll("ul.contains-task-list > li.task-list-item")).toHaveLength(1);
    expect(wrapper.findAll("details summary svg.octicon")).toHaveLength(1);
    expect(wrapper.findAll("p img")).toHaveLength(2);
  });

  it("turns the email hidden toggle and reply into quoted email details", async () => {
    const html =
      '<div class="email-fragment">Hello there</div>' +
      '<div class="email-quoted-reply">Old message <a href="/acme/web/pull/1">link</a></div>' +
      '<span class="email-hidden-toggle"><a href="#">...</a></span>' +
      '<div class="email-hidden-reply"><div class="email-signature-reply">Signature line</div></div>';
    const wrapper = mount(PRismMarkdown, {
      props: { html, url: "https://github.com/acme/web/pull/1" },
    });
    await flushPromises();
    expect(wrapper.find(".email-fragment").exists()).toBe(true);
    expect(wrapper.find(".email-quoted-reply").exists()).toBe(true);
    expect(wrapper.find(".email-hidden-toggle").exists()).toBe(false);
    const details = wrapper.get("details.email-hidden");
    expect(details.get("summary").text()).toBe("Quoted email");
    expect(details.get(".email-hidden-reply .email-signature-reply").text()).toBe("Signature line");
    expect(wrapper.get(".email-quoted-reply a").attributes("href")).toBe(
      "https://github.com/acme/web/pull/1",
    );
  });

  it("removes the mermaid loader but keeps its source", async () => {
    const html =
      '<section class="js-render-needs-enrichment"><div class="js-render-enrichment-target"><div class="render-plaintext-hidden"><pre lang="unknown">graph LR\nA --&gt; B</pre></div></div><span class="js-render-enrichment-loader"><svg class="octospinner"></svg></span></section>';
    const wrapper = mount(PRismMarkdown, { props: { html } });
    await flushPromises();
    expect(wrapper.find(".js-render-enrichment-loader").exists()).toBe(false);
    expect(wrapper.get("pre").text()).toContain("graph LR");
  });

  it("replaces an expired image with a quiet box with its dimensions and alt", async () => {
    const wrapper = mount(PRismMarkdown, { props: { html: imageHtml(EXPIRED) } });
    await flushPromises();
    expect(wrapper.find("img").exists()).toBe(false);
    const box = wrapper.get(".prism-markdown__expired");
    expect(box.text()).toBe("A screenshot");
    expect(box.attributes("role")).toBe("img");
    expect(box.attributes("style")).toContain("width: 420px");
    expect(box.attributes("style")).toContain("height: 160px");
  });

  it("keeps a valid token image", async () => {
    const wrapper = mount(PRismMarkdown, { props: { html: imageHtml(VALID) } });
    await flushPromises();
    expect(wrapper.find("img").exists()).toBe(true);
    expect(wrapper.find(".prism-markdown__expired").exists()).toBe(false);
  });

  it("keeps the shown html when only valid tokens changed", async () => {
    const wrapper = mount(PRismMarkdown, { props: { html: imageHtml(VALID) } });
    await flushPromises();
    const img = wrapper.get("img").element;
    await wrapper.setProps({ html: imageHtml(`h.${b64url(JSON.stringify({ exp: 4_200_000_000 }))}.s`) });
    await flushPromises();
    expect(wrapper.get("img").element).toBe(img);
    await wrapper.setProps({ html: `<p>New words</p>${imageHtml(VALID)}` });
    await flushPromises();
    expect(wrapper.text()).toContain("New words");
  });

  it("replaces an expired shown image when fresh tokens arrive", async () => {
    const wrapper = mount(PRismMarkdown, { props: { html: imageHtml(EXPIRED) } });
    await flushPromises();
    expect(wrapper.find(".prism-markdown__expired").exists()).toBe(true);
    await wrapper.setProps({ html: imageHtml(VALID) });
    await flushPromises();
    expect(wrapper.find("img").exists()).toBe(true);
    expect(wrapper.find(".prism-markdown__expired").exists()).toBe(false);
  });

  it("leaves a loaded image alone when its token expires later", async () => {
    const start = Math.floor(Date.now() / 1000);
    const token = (exp: number): string => `h.${b64url(JSON.stringify({ exp }))}.s`;
    const wrapper = mount(PRismMarkdown, { props: { html: imageHtml(token(start + 300)) } });
    await flushPromises();
    const img = wrapper.get("img").element;
    vi.setSystemTime((start + 600) * 1000);
    await wrapper.setProps({ html: imageHtml(token(start + 900)) });
    await flushPromises();
    expect(wrapper.get("img").element).toBe(img);
  });

  it("shows a quiet box for an expired video until its address is fresh", async () => {
    const wrapper = mount(PRismMarkdown, { props: { html: videoHtml(EXPIRED) } });
    await flushPromises();
    expect(wrapper.find("video").exists()).toBe(false);
    expect(wrapper.get(".prism-markdown__expired").attributes("aria-label")).toBe(
      "Video unavailable",
    );
    await wrapper.setProps({ html: videoHtml(VALID) });
    await flushPromises();
    expect(wrapper.find("video[controls]").exists()).toBe(true);
    expect(wrapper.find(".prism-markdown__expired").exists()).toBe(false);
  });

  it("drops scripts, styles, frames and event handlers", async () => {
    const html =
      '<style>p { color: red }</style><script>window.hacked = true</scr' +
      'ipt><iframe src="https://example.com"></iframe>' +
      '<p onclick="window.hacked = true">Text <a href="javascript:alert(1)">link</a></p>';
    const wrapper = mount(PRismMarkdown, { props: { html } });
    await flushPromises();
    expect(wrapper.find("style, script, iframe").exists()).toBe(false);
    expect(wrapper.get("p").attributes("onclick")).toBeUndefined();
    expect(wrapper.get("p").text()).toBe("Text link");
    expect(wrapper.html()).not.toContain("javascript:");
  });
});
