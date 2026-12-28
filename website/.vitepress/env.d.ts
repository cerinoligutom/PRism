/// <reference types="vitepress/client" />

declare module "@localSearchIndex" {
  const index: Record<string, () => Promise<{ default: string }>>;
  export default index;
}
