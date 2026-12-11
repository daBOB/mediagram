// A box that comes back after an update serves a page naming other script files. A phone that kept its page
// open only reconnects its socket, so it would play on with the old controller until someone reloads it.

/** The module script this page runs, as the box named it when the page loaded. */
function ownScript(): string | null {
  return document.querySelector<HTMLScriptElement>("script[type=module][src]")?.getAttribute("src") ?? null;
}

/** True when the box's page no longer names the script this page runs. */
export function servesNewerPage(html: string, mine: string | null): boolean {
  return mine !== null && !html.includes(`src="${mine}"`);
}

/** Reloads once the box serves a newer page; asked after the socket came back. */
export async function reloadIfStale(): Promise<void> {
  try {
    const html = await (await fetch("/", { cache: "no-store" })).text();
    if (servesNewerPage(html, ownScript())) location.reload();
  } catch {
    // the box is not answering yet: the next reconnect asks again
  }
}
