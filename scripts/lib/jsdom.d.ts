// jsdom has no type declarations of its own, and only a small part is used here.
declare module "jsdom" {
  export class JSDOM {
    constructor(html?: string, options?: { readonly url?: string });
    readonly window: { readonly document: Document };
  }
}
