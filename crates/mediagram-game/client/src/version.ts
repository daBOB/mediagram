// Which Spieltisch this page belongs to. The packer writes the number in (vite.config.ts); a page
// run without it, as in the tests, has none.

declare const __SPIELTISCH_VERSION__: string | undefined;

export const VERSION: string = typeof __SPIELTISCH_VERSION__ === "string" ? __SPIELTISCH_VERSION__ : "";

/** What the TV's home screen prints in its corner; nothing without a number. */
export const versionLabel = (version = VERSION): string => (version ? `Spieltisch ${version}` : "");
