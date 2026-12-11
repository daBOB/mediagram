---
name: timed-choice-freeze-hazard
description: Review check for mediagram-game: a timed PhoneScreen::Choice plus a host that silently ignores a tap freezes the phone until closes_at
metadata:
  type: project
---

When a host game builds a `PhoneScreen::Choice` with `closes_at: Some(..)`, the phone locks itself after one tap.
It unlocks only when a new screen arrives with a different `opens_at` (the component key), or when the host sends `picked`.
`ActionError::Ignored` sends no reply to the phone, and the phone silently drops sends while its socket is down.

**Why:** in the Kopfnuss review (2026-11-08), the climb used a timed Choice with a 90 s `closes_at`. It had no early-tap tolerance, so one tap the host dropped froze a phone for the rest of the finale. Quiz avoids this with `early_tolerance_ms` and short windows.

**How to apply:** for any new game screen, check these three things together:
- Is the Choice timed?
- Can the host return Ignored for a tap the phone thought was valid (clock skew, a lock, the wrong step)?
- How long is the window until `closes_at`?

Also check whether the next screen's `opens_at` equals the tap time. If it does, a double tap lands on the next screen.
