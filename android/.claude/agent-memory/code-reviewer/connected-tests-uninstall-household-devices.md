---
name: connected-tests-uninstall-household-devices
description: AGP connected tests (incl. baselineprofile useConnectedDevices) uninstall the target app afterwards, wiping a real device's sign-in and settings
metadata:
  type: project
---

AGP uninstalls both the test APK and the tested app after any connected
instrumentation run unless `android.injected.androidTest.leaveApksInstalledAfterRun=true`
is set. The `:baselineprofile` module (added 2026-10-05) generates through
exactly that path (`useConnectedDevices = true`).

**Why:** the devices attached to this project are the household's real ones
(TV box 192.168.0.35:5555, tablet caad49da) holding a Telegram session,
profiles, cache-server address and cache budget; an uninstall loses all of it.
Several devices are usually connected at once, so an unpinned run hits all.

**How to apply:** when reviewing anything that runs connected tests or
profile generation, check for the leave-installed property, an
`ANDROID_SERIAL` pin, and a TV/leanback guard in the journey. Related:
[[device-test-walks-must-not-change-settings]], [[pin-android-installs-to-a-serial]].
