# Phase 03 — iOS sensor bridge and rumble

**Priority:** after 01. **Status:** todo. Runs alongside 02, 04, 06.

Spec: § The sensor bridge, § Rumble. The contract (methods, JSON shape, axes and signs) is the one written in `phase-02-android-sensor-bridge-and-rumble.md` § The bridge contract; iOS must produce identical samples. Today: `ios/controller/Sources/Spieltisch/GameWebView.swift` — message switch `:75-84`, JS shim `bridgeScript` `:144-161` injected at document start (`:71`), page called back via `evaluateJavaScript` (`:38`); `Buzzer.swift:7-21`; `Info.plist:26-36` (iPhone portrait + both landscapes). `ControllerCore` is Foundation-only and tested on Linux: `cd ios/controller/ControllerCore && swift test`. Build and install with xtool as `docs/superpowers/specs/2026-11-07-controller-apps-design.md` describes.

---

### Task 1: Motion samples in ControllerCore

**Files:** Create `ios/controller/ControllerCore/Sources/ControllerCore/MotionSample.swift`; Test `ios/controller/ControllerCore/Tests/ControllerCoreTests/MotionSampleTests.swift`

**Interfaces:** Produces `public struct MotionSample: Encodable { t: Double; rot: Int; q: [Double]; g: [Double]; a: [Double]; r: [Double] }`, `public func motionBatchJSON(_ s: [MotionSample]) -> String`, and `public func fromCoreMotion(gravityG: [Double], userAccelerationG: [Double]) -> (g: [Double], a: [Double])` (multiply by 9.81; apply whatever sign makes the phase-02 convention hold — face up `g[2] < 0`, push toward the top edge `a[1] > 0`; pin it in the test and confirm in Task 4).

- [ ] **Step 1: Failing tests:** `batch_has_the_agreed_shape` (same JSON as Android's test), `gravity_face_up_points_down` (`fromCoreMotion(gravityG: [0,0,-1], …).g == [0,0,-9.81]`), `json_has_no_single_quote`.
- [ ] **Step 2:** `swift test --filter MotionSampleTests` → FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** `swift test` → PASS.
- [ ] **Step 5:** Commit `feat(ios): motion samples in the page's shape`.

### Task 2: CoreMotion, orientation lock and the bridge

**Files:** Create `ios/controller/Sources/Spieltisch/MotionSource.swift`; Modify `GameWebView.swift` (switch cases `startMotion`, `stopMotion`; shim adds `motionSupport() { return "<ok|no_gyro>" }` with the value baked in at injection, `startMotion(j)`, `stopMotion()`), `SpieltischApp.swift` (an orientation lock the scene reads: `supportedInterfaceOrientations` from a shared lock, applied with `UIWindowScene.requestGeometryUpdate`).

**Interfaces:** `final class MotionSource { init(send: @escaping (String) -> Void); var support: String; func start(orientation: String, rate: Int); func stop() }` — `CMMotionManager.startDeviceMotionUpdates(using: .xArbitraryZVertical, to: .main)` at `1/rate`, batches every 16 ms; `support` is `"ok"` when `isDeviceMotionAvailable && isGyroAvailable`. Stops on scene background and on page navigation.

- [ ] **Step 1:** Implement (UIKit side has no Linux tests; the pure parts are in Task 1).
- [ ] **Step 2:** Build with xtool; `swift test` in ControllerCore still PASS.
- [ ] **Step 3:** Commit `feat(ios): the page can ask for motion and a fixed screen`.

### Task 3: Rumble kinds

**Files:** Modify `ios/controller/Sources/Spieltisch/Buzzer.swift`.

- [ ] **Step 1:** Add `hit` (rigid impact, light), `bump` (medium impact), `crash` (heavy impact twice, 80 ms apart), `throw` (soft impact), `miss` (two light impacts) — starting feels, tuned on the walk. The iPad has no motor; that stays silent.
- [ ] **Step 2:** Build; commit `feat(ios): rumble for the minigames`.

### Task 4: Hardware check

- [ ] **Step 1:** Install on the iPhone. With Safari Web Inspector (or a temporary `console.log` relayed through the page), start motion as in phase 02 Task 4.
- [ ] **Step 2:** The same four checks as Android, and the **same numbers** for the same pose on both phones side by side. Fix until they agree; record in `reports/phase-03-ios-check.md`.
- [ ] **Step 3:** Commit fixes and the report.

## Success criteria
`swift test` passes on Linux; the app builds with xtool; the iPhone's samples match the Android phone's for the same poses.

## Risks
- Orientation lock on iOS 16+ needs `requestGeometryUpdate`; if a pad shows rotated, check that the lock is read by `supportedInterfaceOrientations` before the update request.
- The weekly free-Apple-ID re-sign: refresh before the walk.
