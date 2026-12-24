/// <reference types="vite/client" />
// Vite's `?raw` imports: the file's text as a string.
declare module "*.ftl?raw" {
  const text: string;
  export default text;
}
declare module "*.txt?raw" {
  const text: string;
  export default text;
}

// Vite's build-time variables that Brisk reads.
interface ImportMetaEnv {
  readonly VITE_BRISK_RELEASE?: string;
}
