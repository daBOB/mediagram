# Phase 02 — Android sensor bridge and rumble

**Priority:** after 01. **Status:** todo. Runs alongside 03, 04, 06.

Spec: § The sensor bridge, § Rumble. Today: `AppBridge.kt:13-41` (`vibrate`, `getMemory`, `setMemory`), created at `ControllerActivity.kt:55`; WebView in `GameWebView.kt` (`addJavascriptInterface` at `:40`); `Buzzer.kt:21`. Tests: JUnit4 + Robolectric, `cd android && ./gradlew :controller:testDebugUnitTest`.

## The bridge contract (same on iOS, phase 03)

Android's JS interface exposes methods only, so capability is a method on both platforms:

- `motionSupport(): string` → `"ok"` when `TYPE_GAME_ROTATION_VECTOR` and `TYPE_GYROSCOPE` both exist, else `"no_gyro"`.
- `startMotion(json)` with `{ "orientation": "landscape" | "portrait", "rate": 0 | 60 | 100 }` — locks the screen to that orientation (freeze the way the player holds it: request the sensor variant, then lock the current rotation); `rate` 0 locks only, without samples.
- `stopMotion()` — stops samples and unlocks. Also done by the app on `onPause` and on page load.
- Samples go to the page as `globalThis.mediagramMotion && globalThis.mediagramMotion.receive('<json>')`, batched every ~16 ms: `{ "s": [ { "t", "rot", "q": [x,y,z,w], "g": [x,y,z], "a": [x,y,z], "r": [x,y,z] } ] }`.
- **One frame for both platforms** (device axes: x right, y out of the top edge, z out of the screen):
  - `t` ms (`SystemClock.elapsedRealtimeNanos` based); `rot` = locked screen rotation: 0 portrait, 90 = top edge to the left, 270 = top edge to the right.
  - `q` device→world, world z up (game rotation vector as delivered).
  - `g` where gravity points, m/s²: lying face up → `[0, 0, -9.81]` (Android's `TYPE_GRAVITY` reports the opposite sign: negate).
  - `a` the device's own acceleration, m/s², gravity removed: pushed toward its top edge → `a[1] > 0`.
  - `r` rotation rate, rad/s, right-handed about the device axes.

---

### Task 1: Motion samples as JSON

**Files:** Create `android/controller/src/main/kotlin/MotionSample.kt`; Test `android/controller/src/test/kotlin/MotionSampleTest.kt`

**Interfaces:** Produces `data class MotionSample(val t: Double, val rot: Int, val q: FloatArray, val g: FloatArray, val a: FloatArray, val r: FloatArray)` and `fun batchJson(samples: List<MotionSample>): String`, and `fun gravityFromSensor(v: FloatArray): FloatArray` (negates).

- [ ] **Step 1: Failing tests:** `batch_json_has_the_agreed_shape` (one sample → exactly `{"s":[{"t":…,"rot":90,"q":[…],"g":[…],"a":[…],"r":[…]}]}`, parsed with `org.json`), `gravity_points_down_when_face_up` (`gravityFromSensor([0,0,9.81])` → `[0,0,-9.81]`), `batch_json_escapes_nothing_a_single_quote_could_break` (output contains no `'`).
- [ ] **Step 2:** `./gradlew :controller:testDebugUnitTest --tests '*MotionSampleTest*'` → FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Same command → PASS.
- [ ] **Step 5:** Commit `feat(controller): motion samples in the page's shape`.

### Task 2: Sensors, orientation lock and the bridge methods

**Files:** Create `android/controller/src/main/kotlin/MotionSource.kt`; Modify `AppBridge.kt`, `ControllerActivity.kt:55-80`, `GameWebView.kt` (hand the created `WebView` to a sink that runs `evaluateJavascript` on the main thread); Test `android/controller/src/test/kotlin/AppBridgeTest.kt`

**Interfaces:**
- Produces `interface MotionControl { fun support(): String; fun start(orientation: String, rate: Int); fun stop() }`; `AppBridge(prefs, buzz, motion: MotionControl)` with `@JavascriptInterface fun motionSupport()`, `startMotion(json: String)`, `stopMotion()` (JS-thread calls post to the main thread inside `MotionSource`).
- `MotionSource(activity, sink: (String) -> Unit) : MotionControl, SensorEventListener` — registers game rotation vector, gravity, linear acceleration and gyroscope at `1_000_000 / rate` µs, keeps the latest of each, emits one sample per rotation-vector event, flushes a batch every 16 ms.

- [ ] **Step 1: Failing tests** (fake `MotionControl`): `start_motion_reads_orientation_and_rate` (`{"orientation":"landscape","rate":60}` → `start("landscape", 60)`), `bad_json_starts_nothing`, `motion_support_is_passed_through`.
- [ ] **Step 2:** `./gradlew :controller:testDebugUnitTest --tests '*AppBridgeTest*'` → FAIL.
- [ ] **Step 3:** Implement; `ControllerActivity` stops motion in `onPause`, `GameWebView` stops it on each main-frame page load.
- [ ] **Step 4:** Same command → PASS; `./gradlew :controller:lint` clean.
- [ ] **Step 5:** Commit `feat(controller): the page can ask for motion and a fixed screen`.

### Task 3: Rumble kinds

**Files:** Modify `android/controller/src/main/kotlin/Buzzer.kt:21-36`.

- [ ] **Step 1:** Add kinds `hit` [0,25], `bump` [0,40], `crash` [0,120,60,120], `throw` [0,35], `miss` [0,15,40,15] (starting values; tuned on the walk).
- [ ] **Step 2:** `./gradlew :controller:testDebugUnitTest` → PASS.
- [ ] **Step 3:** Commit `feat(controller): rumble for the minigames`.

### Task 4: Hardware check

- [ ] **Step 1:** Install the debug build on an Android phone (`ANDROID_SERIAL` pinned). In the page's devtools console (`chrome://inspect`), call `mediagramApp.startMotion('{"orientation":"landscape","rate":60}')` with a temporary `globalThis.mediagramMotion = { receive: j => console.log(j) }`.
- [ ] **Step 2:** Check: face up on a table → `g ≈ [0,0,-9.8]`; held landscape top edge left → `rot 90`; a push toward the top edge → `a[1] > 0`; the screen does not rotate when tilted 60°. Fix signs until all hold; record the results in `reports/phase-02-android-check.md`.
- [ ] **Step 3:** Commit any fixes and the report.

## Success criteria
Unit tests and lint pass; the hardware check holds on a real phone.

## Risks
- Phones without `TYPE_GAME_ROTATION_VECTOR` report `"no_gyro"` and are blocked by the lobby (phase 06), by design.
