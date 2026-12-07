# iPhone controller install on funstation

## Why

The household's iPhones and iPads get the Spieltisch controller app by sideloading it with a free Apple ID.
Free signing lasts 7 days, and iOS 16+ only opens such apps with Developer Mode on. Today that means
the dev box, a terminal and `scripts/refresh-ios-controllers.sh` every week. The user wants it done at
funstation instead: open Spieltisch's settings on the TV, follow a simple guide, plug the iPhone into the
USB cable that lives at funstation. Nobody should have to remember the weekly refresh.

## Goals

- A row **iPhone-Controller** in Spieltisch's TV settings panel opens a guide page, worked with the remote.
- First install of a device: the guide's steps tick off as funstation sees each one happen.
- Funstation re-signs every device it has installed on before its 7 days run out, by itself, and never
  in the middle of a game night.
- A problem that would let the devices lapse shows in the TV lobby, where someone sees it in time.
- The guide page lists the known devices with the days left, and says which one to plug in when one is
  running short.
- The funstation distribution (`scripts/setup-funstation.sh`) sets all of it up on a fresh machine.
- A Spieltisch release brings a new controller version to funstation; the next refresh puts it on every device.

## Non-goals

- Guests: they keep the browser controller page, unchanged. Developer Mode makes the app impractical for them.
- Android phones: they keep their own controller install. They are not on this page.
- A paid Apple account, TestFlight, SideStore, LocalDevVPN, AltStore.
- Building the .ipa on funstation (needs Swift and Apple's SDK).
- The TV box: it has no USB service, so the row does not appear there.

## Anti-goals

- A phone plugged in only to charge gets the app installed without anyone asking.
- The settings panel breaks or stalls when the funstation service is down.
- The Apple ID password in the repo, in logs, or reachable from the LAN.

## Approaches (who does the weekly refresh)

- **A. Funstation re-signs the controller** — chosen by the user. One app on the phone, no weekly steps
  for anyone; the controller only matters at funstation anyway.
- B. Funstation also installs SideStore and LocalDevVPN; each phone refreshes itself with a tap. Rejected:
  more steps on the phone, two of the three free app slots used, more to fail.
- C. Paid Apple Developer account with TestFlight. Rejected: the user chose a free Apple ID.

## Decided by the user

- Approach A.
- The guide lives in Spieltisch's settings on the TV; the iPhone is plugged into a USB cable at funstation.
- The funstation distribution is updated to carry it.
- Free Apple ID (2026-11-07); guests stay on the browser path (2026-11-07).
- **The TV asks by itself** (2026-12-06, "the setup must simple and automated as possible"; chosen over
  "fully automatic on plug-in" and "keep the settings page only"): a phone funstation has never installed
  on, plugged into its cable, makes the TV lobby show „Neues iPhone erkannt – Spieltisch installieren?"
  with OK, Zurück = nein. OK opens the guide, which runs as before; the OK is the consent. A phone that
  is only charging is left alone when nobody presses OK. Zurück (or closing the guide) keeps it quiet
  until the phone is unplugged. Lobby only, never over a running game. The settings row stays as a
  second way in.

## Proposed in the conversation, accepted by the user ("looks good")

- ~~**First install only while the guide page is open.**~~ Replaced 2026-12-06 by "the TV asks by
  itself" above: the guide still has to be open for a first install, but the lobby's OK opens it, so the
  OK is the consent. Re-signing devices funstation already installed on happens without the guide.
- **When to re-sign** (user, 2026-11-20, replacing the earlier "fewer than 3 days left" rule after the
  builder check): **on every cable plug-in**, so a device that only ever comes by cable cannot lapse between
  plug-ins; **over Wi-Fi when fewer than 3 days are left**. **Never while a game night is running**: iOS
  closes an app while it is reinstalled, which would drop a player mid-game. A re-sign due during a night
  waits until the night ends. Spieltisch says "night running" through the same file as "guide open".
- **Problems show in the TV lobby** (user, 2026-11-20), as a short line, besides the guide page: a device
  with a day or less left ("Annas iPhone läuft morgen ab – einstecken"), a signed-out Apple ID
  ("Apple-ID abgemeldet"), or refreshes that keep failing. Nobody opens the guide once set up; the lobby is
  where game night starts.
- **The same free Apple ID as today**, signed in once on funstation over ssh (2FA code typed there).
- **The .ipa is built on the dev box** (`xtool dev build --ipa`, unsigned) and copied to funstation by the
  Spieltisch release. Every refresh re-signs that same file; a rebuild is only needed when the controller
  code changes.
- **Wi-Fi refresh only if a test proves it.** CachyOS's usbmuxd 1.1.1 does not see devices over Wi-Fi; netmuxd
  or a newer usbmuxd might, and `xtool install` has a `--network` flag. If it fails, the device list and
  the lobby line say "einstecken" for a device running short, and that is the whole fallback.
- The drawing iPad goes through the same guide as a phone.

## The guide page

```
┌─ iPhone-Controller ─────────────────────────┐
│ ✓ 1  iPhone ans Kabel stecken, entsperren,  │
│      „Vertrauen“ tippen                     │
│ ⟳ 2  Spieltisch wird installiert …          │
│   3  Entwicklermodus einschalten            │
│      (Einstellungen → Datenschutz &         │
│       Sicherheit → Entwicklermodus;         │
│       das iPhone startet neu, dann          │
│       „Einschalten“ tippen)                 │
│   4  Entwickler vertrauen (Einstellungen →  │
│      Allgemein → VPN & Geräteverwaltung)    │
│ ─────────────────────────────────────────── │
│  Annas iPhone      noch 5 Tage              │
│  iPad (Malen)      noch 1 Tag · einstecken  │
└─────────────────────────────────────────────┘
```

German, like the rest of the TV client. Opened from the existing settings panel
(`crates/mediagram-game/client/src/tv/settings/TvSettingsPanel.tsx`, used from the lobby, the table shell and
Flüchtig); Back returns to the panel. An install error is shown in plain words on the page (for example
"Kein iPhone gefunden", "Apple-ID abgemeldet — am Rechner neu anmelden").

## Constraints

- Android in WayDroid cannot see a USB device. Everything that talks to the phone runs on the funstation host;
  the TV page only shows state and says when the guide is open. (The remote's battery is bridged the same way.)
- Developer Mode cannot be switched on from outside. Its switch appears in Settings only after a
  development-signed app is installed (`idevicedevmodectl reveal` from libimobiledevice may show it earlier).
  The guide can only tell the person what to tap.
- Free Apple ID limits: 3 sideloaded apps per device, 10 new App IDs per 7 days. Bundle id
  `com.mediagram.controller` (`ios/controller/xtool.yml`) never changes.
- The host service must not be reachable from the LAN: it can install software on any phone plugged in.
  With the wired port up, Android sits on `br0` with its own address from the router, not behind
  `waydroid0` (`scripts/funstation/funstation-android-net`), so a port Android can reach is a port the LAN
  can reach. **No port opens** (builder check): host → Spieltisch by a broadcast only root may send, as the
  remote's battery does; Spieltisch → host by a file in Spieltisch's data folder, which the host reads
  directly. The Spieltisch app relays between that and the TV page.
- The TV box runs the same TV client. The row shows only when funstation's service answers, quickly; no
  answer means no row and no delay.
- Versioning: a Spieltisch-line minor bump in every Spieltisch manifest (see CLAUDE.md § Versioning).

## Left to the builder

- Language and shape of the host service (no new dependencies beyond distro packages and xtool), the state
  file (per device: UDID, name, last signed, controller version), and the broadcast and file formats.
- How each step is detected: pairing (`idevicepair validate`), install result, Developer Mode
  (`idevicedevmodectl list`, if it works on these iOS versions). Step 4 may stay instruction-only.
- Polling or events for device arrival (usbmuxd).
- How the release copies the .ipa to funstation (ssh to the host is already enabled).

## Test before building (the first phase)

On funstation, with one household iPhone:

1. `xtool` installs on CachyOS without Apple's SDK, and `xtool install` of the unsigned .ipa from the dev box
   signs it so the app opens and its profile runs 7 days from now. Then re-sign the same device while it
   still has days left: its expiry must move to 7 days from the re-sign (if xtool reuses the old profile,
   refreshing does nothing).
2. Signing from funstation does not break apps already signed from the dev box with the same Apple ID
   (xtool may make a new development certificate, and revoking the old one would stop every app it signed).
3. Wi-Fi: with netmuxd or a newer usbmuxd, `xtool install --network` reaches a device paired by cable earlier.
4. `idevicedevmodectl` reveals and reads Developer Mode on the iPhone and on the iOS 16 iPad.

Results decide the Wi-Fi refresh and step detection. If 1 or 2 fails, stop and bring it back to the user.

## Found with the first real iPhones (2026-12-07)

Two household iPhones (iOS 27.2 and an older model) installed from funstation 1 through the guide.

- **USB-C on the funstation gives power, no data.** The M5 mini PC's USB-C port only charged; a USB-A port
  works. Step 1 names the USB-A port.
- **A new phone's first install gets Apple 409 "no current devices"**: that try registers the phone on the
  free team. The service tries once more 10 s later in the same pass.
- **xtool needs `zip`** to pack the signed app; setup installs it.
- **Step 4 is detected** (user, 2026-12-07: "yes build it"): iOS starts Spieltisch only once its developer
  is trusted, and `idevicesyslog pidlist` lists the phone's running processes, so step 4 ticks when
  `Spieltisch` runs. Its text ends "dann Spieltisch auf dem iPhone öffnen".
- **The profile runs exactly 7 days** from the install (CreationDate → ExpirationDate, TimeToLive 7).
  `idevicedevmodectl list` prints `<udid>   enabled`. `ideviceprovision dump` crashes; the dates are
  readable from the profile file itself.
- **A re-sign restarts the 7 days**: it adds a new profile running 7 days from the re-sign (seen on the
  second iPhone: 2026-12-07T00:21:27Z → 2026-12-14T00:21:27Z); older profiles stay until they expire.
- **The controller app scrolls** now: page scrolling was off in the iOS app, so screens taller than the
  phone were cut off (user, 2026-12-07).
- Not tested: Wi-Fi refresh. The design stays cable only.
