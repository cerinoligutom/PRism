import { DOCS, type DocsPage } from "../../pages";

export interface DocEntry extends DocsPage {
  readonly group: string;
}

export const ALL_DOCS: readonly DocEntry[] = DOCS.flatMap((group) =>
  group.pages.map((page) => ({ ...page, group: group.title })),
);

function docPath(relativePath: string): string {
  return `/${relativePath.replace(/\.md$/, "")}`;
}

export function activeDoc(relativePath: string): DocEntry | undefined {
  const path = docPath(relativePath);
  return ALL_DOCS.find((doc) => doc.path === path);
}

export function neighbours(relativePath: string): {
  readonly before?: DocEntry;
  readonly next?: DocEntry;
} {
  const index = ALL_DOCS.findIndex((doc) => doc.path === docPath(relativePath));
  if (index < 0) return {};
  const before = ALL_DOCS[index - 1];
  const next = ALL_DOCS[index + 1];
  return {
    ...(before === undefined ? {} : { before }),
    ...(next === undefined ? {} : { next }),
  };
}
