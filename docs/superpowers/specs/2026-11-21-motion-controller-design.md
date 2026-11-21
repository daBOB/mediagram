# Motion controller for Spielwiese — design

Date: 2026-11-21. Branch `feat/controller`, worktree `../mediagram-controller`, cut from `main` at
`b0822bc9` (Spieltisch line 0.195.3).

## Intent

Until now the phone at game night is a desk of buttons: buzz, pick an answer, bid, play a card.
The user wants it to be a real game controller as well — *"like Wii U controller or Switch
controller or as a light gun to the TV. we need movements like hold sticks, aiming, throwing, and
more"* — and later *"we will use the phone as steering wheel"*.

The reason is **Spielwiese**, the party board with minigames already on the shelf as "Coming soon"
(`crates/mediagram-game/client/src/ui/shelf-games.ts:52`, origin described in
`plans/261106-1830-board-games/plan.md:124`): roll across the meadow, land on a field, play a
30–60 s minigame, most points after a lap wins. Its minigames need the phone to move, not only be
tapped.

This project builds the controller and proves it with four short minigames. The board, its fields
and coins are a later design of their own.

## Decided by the user

- **Native apps only.** *"we will have native apps no browser apps."* Spielwiese assumes the
  Spieltisch app (Android or iPhone) on every phone, which reads the motion sensors itself. No
  touch stand-ins for browsers, no HTTPS for the box.
- **The inputs**, confirmed as a complete list: stick + buttons, aim, throw, wheel, rumble.
- **Aim really points at the TV screen.** *"we need actually to aim with the phone to the TV
  screen."* Where the phone points is where the shot lands.
- **Aim by gyroscope**, the Switch way, over the camera (Wii way). Chosen from the two in
  *Approaches*. With it came per-player corner calibration instead of a calibration scene in the
  TV settings (see *Aim*), which the user had asked about and which was dropped in the option they
  picked.
- **The wheel uses the gyroscope to tilt.** *"but use the gyroscope to tilt."*
- **The players are their own 3D avatars** in every minigame, as in Kopfnuss and Zündstoff, not
  coloured figures. The user also wrote *"nano banano 2 + board as template"* for the look: look
  images made with Nano Banana 2, with a board as the template. Which board is the template is to
  be confirmed with the user at the look step (see *Build order*).

## Goals

1. Five inputs a Spielwiese minigame can ask the phone for: **stick, aim, throw, wheel, rumble**.
2. Aim lands where the phone points, from wherever the player sits, for the length of a minigame.
3. Inputs reach the TV fast enough that steering and aiming feel direct (target in *Build order*).
4. Spielwiese playable from the shelf as four minigames in a row with points and a winner:
   **Wiesenlauf** (stick), **Krähenschreck** (aim), **Hufeisen** (throw), **Seifenkiste** (wheel).
5. Android and iPhone apps both get every input (surface parity).

## Non-goals

- The Spielwiese board: dice, fields, coins, the lap. Its own design, after this one.
- Camera aiming. The upgrade if Krähenschreck shows players away from the couch missing.
- Motion in a browser, or touch stand-ins for it.
- The Skyworth TV box. 3D there is deprecated (user, 2026-11-15); Spielwiese is played on the
  funstation.
- More than the four minigames.
- Bluetooth gamepads paired to the funstation. They could later feed the same pad frames; not now.

## Anti-goals (a failure even if it works)

- **A phone that leaves the hand.** Throwing never needs letting go of the phone.
- **The screen rotating mid-game** because a player tilted the wheel or swung a throw.
- **A cursor that doesn't land where the phone points** after calibration.
- **Delay a player can feel** on the wheel or the cursor.
- **Other games change.** Their phone screens and the browser path for guests stay exactly as they
  are (the 2026-11-07 controller-apps anti-goal still holds for them). Spielwiese is the written
  exception: it needs the app.

## How things work today (facts the design rests on)

- **The phone page is the controller UI in both apps.** The apps are thin shells around the box's
  phone page (`android/controller/src/main/kotlin/GameWebView.kt`,
  `ios/controller/Sources/Spieltisch/GameWebView.swift`) and add `window.mediagramApp`
  (`android/controller/src/main/kotlin/AppBridge.kt`; page side
  `crates/mediagram-game/client/src/phone/app-bridge.ts`): `vibrate`, `getMemory`/`setMemory`, and
  on the iPad `showBoard`/`hideBoard`. The app calls back into the page through
  `globalThis.mediagramBoard.receive(json)`. Swift and Kotlin do no networking.
- **One WebSocket per page** (`crates/mediagram-game/client/src/net.ts`), JSON messages,
  `ClientMsg` / `ServerMsg` generated from Rust by ts-rs. Each page keeps the host's clock
  (`Connection.serverNow()`).
- **The host re-renders every screen after every message.** `room_loop`
  (`crates/mediagram-game/src/room_loop.rs`) calls `Room::flush` after every incoming frame and
  every 50 ms tick; `flush` (`room_views.rs:11`) builds and encodes every connection's whole view
  and sends the ones that changed. Fine for taps; far too much work for 60 input frames a second
  from 8 phones.
- **Drawing strokes already have their own message.** `ServerMsg::Draw` goes only to TV and board
  connections (`room_board.rs:82`), but rides on `flush`.
- **Games are Rust `Game`s** (`crates/mediagram-game/src/game.rs:53`): `on_action`, `on_tick`,
  `phone_screen`, `tv_scene`, `ranking`. The TV page picks a component per scene kind
  (`client/src/tv/TvApp.tsx:61`). The TV connection may send some actions (`room.rs:128`).
- **The TV runs on the funstation**: Spieltisch in WayDroid on a Ryzen mini PC, three.js in its
  WebView. User rule for 3D: quality first, never below 30 fps.
- **Rumble exists as four named feels** (`android/controller/src/main/kotlin/Buzzer.kt`, iOS
  equivalent): accepted, turn, wrong, won. The iPad 5 has no vibration motor.

## Approaches

### Aim — chosen: gyroscope

1. **Gyroscope, the Switch way (chosen).** The phone's own fused orientation gives where it
   points; corners and a centre press map that onto the screen. Hold it like a remote, low delay,
   no new permissions. Drift is cleared at the start of every aim minigame and is too small to
   notice within 30–60 s.
2. **Camera, the Wii way.** The TV draws a bright frame, the back camera finds it, the gyroscope
   smooths between frames. Right from every seat with no calibration, but the phone is held like
   filming the TV, needs camera permission, screen-finding code on both platforms (Android has no
   built-in rectangle finder), more battery, and fails on glare. Kept as the upgrade.

### Where the sensors are read — my call: in the apps, controls drawn by the page

1. **Apps read sensors, page draws the controls and sends (chosen).** The apps read the phone's
   fused sensors and pass samples into the page through the bridge; the page draws stick, wheel
   buttons and throw pad once for both platforms and sends on its one connection. Same shape as the
   drawing board (page in charge, no networking in Swift/Kotlin).
2. *Apps send inputs on a connection of their own.* Saves one hop but repeats seats, tokens and
   reconnects natively; ruled out for the drawing board for the same reason.
3. *Page reads the sensors itself.* WebView sensor events over plain http are not dependable, and
   the platforms' fused readings are better than what a page gets.

### Who runs the minigame — my call: the TV

1. **The TV page runs it (chosen).** Pad frames are relayed to the TV, which moves and draws
   everything at its own frame rate and reports the result. The host keeps rounds, points and the
   ranking. Lowest delay; the physics sits next to the 3D scene.
2. *The host runs it in Rust.* Every steer would wait for a host tick and a state stream back,
   adding delay exactly where it hurts. Rules would stay in Rust and cargo tests, which is the only
   gain.

Consequence of 1: minigame rules live in TypeScript (tested with `bun test`); the host trusts the
TV's result. At home nobody cheats against their own TV.

## Design

### The pads (what the phone shows and how it is held)

The host's `phone_screen` for Spielwiese says which pad to show. Each pad fixes the screen
orientation while it is shown (anti-goal: no rotation mid-game) and asks the app for the sensors
it needs.

| Pad | Held | On screen | Sensors |
|---|---|---|---|
| **Stick** | sideways, two thumbs | stick under the left thumb (free placement: where the thumb lands is the centre), A and B under the right | none |
| **Aim** | upright like a remote, top edge pointing at the TV | the whole screen is the trigger; holding a finger down 1 s re-centres | orientation |
| **Throw** | upright in one hand | a pad under the thumb: press, swing, lift to let go | orientation + motion |
| **Wheel** | sideways, both hands, screen facing the player | brake left, gas right, one extra button | orientation |

Rumble goes with all of them.

### The sensor bridge (apps)

New on `window.mediagramApp` (both apps, same names):

- `motion: true` — the app can do this. The page uses it to tell the host (see *Who may play*).
- `startMotion(json)` — `{ orientation: "landscape" | "portrait", rate: 60 | 100 }`. Locks the
  screen to that orientation and starts samples.
- `stopMotion()` — stops samples, unlocks orientation. Also stopped by the app when the page
  reloads or the app goes to the background.

Samples come back through `globalThis.mediagramMotion.receive(json)`, the pattern
`mediagramBoard` already uses, batched once per display frame:
`{ t, q: [x, y, z, w], g: [x, y, z], a: [x, y, z], r: [x, y, z] }` — time in ms on the app's clock,
orientation quaternion, gravity, user acceleration (gravity removed, m/s²), rotation rate (rad/s),
all in one fixed device frame for both platforms.

- **Android:** `TYPE_GAME_ROTATION_VECTOR` (gyro + accelerometer, no compass — the magnet in a TV
  and speakers would make a compass-based reading jump), `TYPE_GRAVITY`,
  `TYPE_LINEAR_ACCELERATION`, `TYPE_GYROSCOPE`. Screen locked through the activity's requested
  orientation.
- **iOS:** `CMMotionManager.deviceMotion` with reference frame `.xArbitraryZVertical` (also no
  compass): `attitude.quaternion`, `gravity`, `userAcceleration` (×9.81), `rotationRate`. Screen
  locked through the supported orientations.

All interpretation of samples (aim mapping, wheel angle, throw) happens in the page, in
TypeScript, once for both platforms.

### Aim

- **Pointing direction:** the phone's long axis out of its top edge. Yaw and pitch of that axis
  come from the quaternion; roll is ignored.
- **Corners, once per player per seat:** the first time a player aims in an app session, the TV
  shows markers in two opposite corners, and the phone says "Zeig auf die Ecke oben links und tippe",
  then "unten rechts". The two yaw/pitch pairs give a linear map from angles to screen position
  (0..1, 0..1). Kept in the app's memory until the app closes; the calibration screen has
  "Ecken neu" for a player who changed seats.
- **Centre, every aim minigame:** each aim minigame opens with "Zeig auf die Mitte und tippe",
  which shifts the map so the press lands in the middle. Clears drift and any change of grip.
  During play, holding a finger down 1 s re-centres the same way.
- The **phone** computes the screen point and sends it (see *Pad frames*); the TV just draws the
  cursor in the player's avatar colour.

### Wheel

Steering angle = the phone's tilt around the axis pointing out of its screen, from the fused
gravity (gyroscope for quick, smooth response; gravity keeps level meaning straight, so no drift and
no calibration). Level = straight; about 45° either way = full lock; a small dead zone around level.
Sent as −1..1.

### Throw

While the thumb is down, the page keeps the last ~500 ms of samples. On lift: strength from the
peak of the swing's acceleration in that window, direction from the phone's yaw at release relative
to the centre (aim's centre press or, if none, the yaw when the thumb went down). Sent once as an
event: `strength` 0..1 and `angle` −1..1. Lifting without a swing is a weak lob, not a throw lost.

### Pad frames (the fast lane)

- **Phone → host:** new `ClientMsg::Pad { seq, at, x, y, buttons, throw }` — `seq` counts up,
  `at` is `serverNow()` at the sample, `x`/`y` −1..1 for stick and wheel or 0..1 screen position
  for aim, `buttons` a small bit set, `throw` present only on the frame of a throw. Sent when
  something changed, at most 60 a second, plus one every 250 ms while held still.
- **Host:** `Room::handle` takes a `Pad` from a seated phone while the running game accepts pads,
  stamps the player id, and returns `ServerMsg::Pad { player, seq, at, x, y, buttons, throw }`
  addressed to every TV connection as direct replies. **A pad frame does not trigger `flush`**: the
  room loop skips the view flush for it. Anything else (no game, game not taking pads, not seated)
  is dropped silently.
- **TV:** keeps the latest frame per player; the minigame reads it every rendered frame. A frame
  with a lower `seq` than one already seen is ignored.

### Rumble

`vibrate(kind)` gains new kinds for the minigames: `hit`, `bump`, `crash`, `throw`, `miss`, with
patterns in `Buzzer.kt` and its iOS twin. A phone buzzes its own `throw` locally. Everything the
TV decides (a hit, a crash) goes TV → host as a new TV-only action `Rumble { player, kind }`,
relayed straight to that player's phone as `ServerMsg::Rumble { kind }` — same fast lane, no flush.

### Who may play

The page adds `pad` to its `hello`: `"ok"` when `mediagramApp.motion` is there and the phone has a
gyroscope, `"no_gyro"` when the app is there but the phone has none (`motion` is then `false` and
the bridge offers `hasGyro: false`), absent in a browser or an older client. With Spielwiese chosen,
the lobby blocks the start while any seated phone is not `"ok"`, naming the phone and the reason
through the lobby's existing `blocked` (my call; no fallback controls):

- no app: "Lena spielt im Browser – Spielwiese braucht die Spieltisch-App."
- no gyroscope: "Lenas Handy hat keinen Lagesensor – Spielwiese braucht ein Handy mit Gyroskop."

### The Spielwiese game (host, Rust)

`GameKind::Spielwiese`, playable on the shelf (no longer "soon"; blurb rewritten for the four
minigames until the board exists), 2–8 players.

Flow: **Intro** → for each of the four minigames: **Calibrate** (aim only: corners if needed,
then centre; everyone ready or 20 s) → **Play** (the minigame's fixed length; phones show their
pad; TV runs it) → **Result** (places from the TV) → … → **Final** ranking by points.

- The host tells the TV which minigame, a seed, and when play starts and ends (host clock).
- The TV sends `Action::MinigameResult { round, places }` at the end; only the TV may. If none
  arrives 5 s after the end (TV page crashed), the round scores nothing and the game goes on.
- Points per minigame: 1st 3, 2nd 2, 3rd 1 (my call). Ties share the place.
- A player whose phone drops mid-minigame just stands still on the TV; on reconnect their pad
  resumes.

### The four minigames (TV page, three.js, funstation)

All players at once, 30–60 s each, one meadow look. Each player is their own 3D avatar (the
funstation copies, as Kopfnuss and Zündstoff use them), with their player colour on the cursor, the
cart and the horseshoe.

**Avatar moves.** The 22 avatars already carry 37 clips. Used as they are: `Over_Shoulder_Throw`
(Hufeisen), `Male_Bend_Over_Pick_Up` (picking a flower), `Idle_15` (waiting — plain `Idle`
wanders), `Falling_Down` (a crash), the cheers and `victory` (results). Missing, made in Meshy for
all 22: **a run** (Wiesenlauf) and **sitting and steering** (Seifenkiste) — about 130 credits; show
the cost and get the user's yes before spending, as the Meshy rule says. Then the usual avatar
steps: fit to the skeleton the others use, add to master, game and TV copies. In Krähenschreck the
avatars stand at the field's edge and react; only the cursors move.

Frame rate: 8 animated avatars plus the scene must stay at 30 fps or more on the funstation
(quality first, never below 30). Measure with the shipped avatars, not lighter test models.

- **Wiesenlauf (stick):** run around a fenced meadow collecting flowers that pop up; A = a short
  dash. Most flowers wins.
- **Krähenschreck (aim):** crows rise from the field; point and fire to scare them off. Each player
  has their own coloured cursor; a crow counts for whoever hit it first. Most crows wins.
- **Hufeisen (throw):** everyone throws at once at a post, three throws each. Closest total wins;
  a ringer counts as zero distance.
- **Seifenkiste (wheel):** soapbox carts down a meadow hill, steering by tilt, brake only (the hill
  is the engine). First across the line wins; anyone still on the hill at the end is placed by how
  far they got.

Each minigame is a TS module behind one small interface (start with players and seed; take pad
frames; step at a fixed rate; draw; report places), so Spielwiese's board can later call the same
four and add more.

## Build order

1. **Delay spike first (gate).** Stick pad + pad frames + host relay + a TV overlay that shows each
   frame's one-way delay (`at` against the TV's `serverNow()`), on the funstation with an Android
   phone and an iPhone. Target: 95 % of frames under 50 ms phone-to-TV. 50–100 ms: go on and
   report. Over 100 ms: stop and bring the numbers to the user.
2. Sensor bridge on both apps; aim, wheel and throw maths in the page with tests.
3. **Look step:** look images of the four minigames with Nano Banana 2, with the board the user
   names as the template; the user picks before any scene is built. In parallel, the two new avatar
   clips (after the credit yes).
4. Spielwiese game in the host; the four minigames on the TV in the chosen look.
5. Device walk on the funstation with several phones; Spieltisch version bump (minor) across the
   whole line as CLAUDE.md § Versioning lists it; merge to `main`.

## Tests

- **Rust:** pad frames reach only TV connections, cause no flush, and are dropped without a game,
  without a seat or from a game that takes none; `MinigameResult` only from the TV; the Spielwiese
  flow, points and timeout; lobby blocked without `pad`.
- **TypeScript:** aim corner and centre maths, wheel angle and dead zone, throw strength from
  recorded swing traces, frame `seq` ordering, each minigame's placing from scripted pad frames.
- **Apps:** sample-to-JSON mapping where it is pure Kotlin/Swift.
- **Device:** each pad on a real Android phone and iPhone, orientation lock holds while tilting and
  swinging, aim lands where pointed from the couch and from a side seat.

## Left to the builder

Exact layouts and art of the pads and minigames, sounds, rumble patterns, the dead zone and full-lock
angle, throw strength scaling, minigame lengths within 30–60 s, flower/crow spawn rules, cart
physics. Tune them on the device walk.
