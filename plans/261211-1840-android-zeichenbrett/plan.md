# Zeichenbrett on Android tablets

The user, 2026-12-11 at game night, after a second iPad would not install: "or port the drawing app to
android. we have another android tablet", then "the drawaing android tablet is plugged in. install the
drawing app on it".

## What it is

Kritzelei's drawing board on an Android tablet, behaving as the iPad's Zeichenbrett does
(`ios/controller`, the reference): handover, the paper with its tool row, who-got-it. The page already
drives a native board through `window.mediagramApp` (`client/src/phone/board-native.ts`,
`use-board-mode.ts`); the game protocol needed nothing new.

## Decisions

- The Android controller project draws the board natively in Kotlin, the same split as iOS: plain logic
  (wire format, ink, pen, clock) with the Swift tests carried over, views on top.
- Zeichenbrett is its own app, `com.mediagram.zeichenbrett`, as on the iPad: a second product flavour of
  `android/controller` with its own name, icon and the flag that makes it board only. First tried as a
  second home-screen entry of the Spieltisch app, shown on tablets only; Android reads that switch
  without the screen size, so it cannot work.
- On Android only Zeichenbrett is a board. The Spieltisch app stays a player on tablets too. (Mine; on
  the iPad the Spieltisch app could be either, which the user did not take for the drawing app.)
- The page reads `board` and `boardOnly` as values, which Android's Java bridge cannot offer. Zeichenbrett
  therefore puts a plain object in front of the bridge at the document's start (androidx.webkit), built
  like the iPad's. No page change: it works with a box that is older than the app.
  A system web view too old for that gets the bridge itself, with the two flags as methods, which the
  page of a box from 0.238.0 on reads too.
- The box hands Zeichenbrett out like the controller: the Spieltisch app carries `zeichenbrett.apk`,
  the game server serves `/zeichenbrett.apk`, and the join page offers it to an Android tablet.
- The game's texts say "Tablet" or "Zeichenbrett" where they said "iPad". (Wording mine.)
- Spieltisch 0.238.0.

## Steps

- [x] Logic and tests: `BoardWire`, `BoardInk`, `BoardPen`, `BoardRules`
- [x] `BoardModel`, `BoardBridge`, the bridge's `showBoard` / `hideBoard`, acts back to the page
- [x] Views: paper, drawing screen, tool row, picking, handover, fonts; drawn into pictures by `BoardLookTest`
- [x] The Zeichenbrett flavour: name, icon, landscape
- [x] Box: `/zeichenbrett.apk`, the join page's link for tablets, `stage-controller-apk.sh`
- [x] On the user's tablet (Xiaomi Pad 7 Pro, Android 16) over funstation's cable: installed, found the
      TV, the box took it as the board (seen: the board's waiting page)
- [ ] The drawing screen seen on the tablet during a round
- [x] Review: the ported rules matched the iPad's; found in the Android glue and fixed: the landscape
      lock was undone at the first page load (the motion source reset the orientation), a finger resting
      beside the paper kept the paper from seeing the drawing finger (touches now come from the paper's
      Compose node), `scripts/check.sh` no longer ran the controller's tests (the flavours renamed the
      task), a tablet browser asking for the desktop site was offered no app, the fallback for old web
      views, an emoji initial.

## Not done here

- Predicted touch points (iOS draws them ahead of the finger).
- A cable install from the TV, as for the iPad: funstation got `adb` by hand for this one install;
  the supported way on Android is the join page's download.
