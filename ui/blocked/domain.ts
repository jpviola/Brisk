/** The blocked domain from the page's query string (`?domain=...`), cut to 253 characters. */
export function blockedDomain(search: string): string {
  const d = new URLSearchParams(search).get("domain") ?? "";
  return Array.from(d.trim()).slice(0, 253).join("");
}
