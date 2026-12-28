import { describe, expect, it } from "vitest";

import { withComponentTexts } from "./searchText";
import * as docsComponents from "./theme/docs/index";

describe("withComponentTexts", () => {
  it.each(Object.keys(docsComponents))("gives %s a text for the search index", (name) => {
    const source = `<${name} />`;
    const rendered = withComponentTexts(source);
    expect(rendered).not.toContain(`<${name}`);
    expect(rendered.replace(/\s+/g, " ").trim().length).toBeGreaterThan(0);
  });

  it("adds the labels and sentences of the standing list", () => {
    const text = withComponentTexts("<StandingSigns />");
    expect(text).toContain("Conflicts");
    expect(text).toContain("Ready for review");
    expect(text).toContain("It can't be merged until its conflicts are resolved.");
  });

  it("adds every work stat label, including Approved first try", () => {
    const text = withComponentTexts("<WorkStats />");
    expect(text).toContain("Approved first try");
    expect(text).toContain("You review after");
    expect(text).toContain("From being asked by name until you review.");
  });

  it("adds every key, label and the names for each system", () => {
    const text = withComponentTexts("<KeyList />");
    expect(text).toContain("Archive or take out of the archive");
    expect(text).toContain("Cmd+K");
    expect(text).toContain("Ctrl+K");
    expect(text).toContain("Show this dialog");
  });

  it("reads the box of AskSigns from its group", () => {
    const reply = withComponentTexts('<AskSigns group="reply" />');
    expect(reply).toContain("Mentioned you");
    expect(reply).toContain("It leaves the list when you reply");
    const good = withComponentTexts("<AskSigns group='good' />");
    expect(good).toContain("Ready to merge");
    expect(good).not.toContain("Mentioned you");
  });

  it("reads the group of SectionSigns", () => {
    const you = withComponentTexts('<SectionSigns group="you" />');
    expect(you).toContain("Needs your reply");
    expect(you).not.toContain("Your drafts");
    const others = withComponentTexts('<SectionSigns group="others" />');
    expect(others).toContain("Your drafts");
    expect(others).not.toContain("Needs your reply");
  });

  it("drops the bold markers and keeps other Markdown untouched", () => {
    const text = withComponentTexts("Before\n\n<AskSigns group=\"way\" />\n\nAfter");
    expect(text).not.toContain("**");
    expect(text).toContain("Changes requested");
    expect(text.startsWith("Before\n\n")).toBe(true);
    expect(text.endsWith("\n\nAfter")).toBe(true);
  });

  it("leaves other tags alone and removes a component's closing tag", () => {
    const source = '<div><StateSigns></StateSigns><SitePicture name="x" alt="y" /></div>';
    const text = withComponentTexts(source);
    expect(text).toContain("<div>");
    expect(text).toContain('<SitePicture name="x" alt="y" />');
    expect(text).not.toContain("</StateSigns>");
    expect(text).toContain("In the merge queue");
  });
});
