import ControllerCore
import CoreMotion
import UIKit

/// Reads the device's motion for the page's aim maths and hands it on as JSON batches via `send`.
/// Everything runs on the main thread: CoreMotion is asked to deliver there, and the batch timer
/// and the scene's orientation live there too. Samples gather for `batchSeconds` so the page is
/// not woken per reading; a batch with nothing in it is not sent.
final class MotionSource {
    private let manager = CMMotionManager()
    private let send: (String) -> Void
    private var pending: [MotionSample] = []
    private var timer: Timer?
    private var lockWhenLandscape = false
    private let batchSeconds = 0.016

    init(send: @escaping (String) -> Void) {
        self.send = send
        // a phone put away must neither keep sampling nor stay frozen in a screen orientation
        NotificationCenter.default.addObserver(forName: UIApplication.didEnterBackgroundNotification, object: nil, queue: .main) { [weak self] _ in
            self?.stop()
        }
    }

    /// `"ok"` when the device has a gyroscope and fused motion, else `"no_gyro"`.
    var support: String { manager.isDeviceMotionAvailable && manager.isGyroAvailable ? "ok" : "no_gyro" }

    /// `rate` 0 only locks the screen; 60 or 100 also starts samples.
    func start(orientation: String, rate: Int) {
        halt()
        if orientation == "landscape" {
            // let the player pick which landscape, then keep it
            OrientationLock.apply(.landscape)
            lockWhenLandscape = true
        } else {
            OrientationLock.apply(.portrait)
        }
        if rate > 0, manager.isDeviceMotionAvailable {
            manager.deviceMotionUpdateInterval = 1.0 / Double(rate)
            manager.startDeviceMotionUpdates(using: .xArbitraryZVertical, to: .main) { [weak self] motion, _ in
                if let motion { self?.take(motion) }
            }
        }
        timer = Timer.scheduledTimer(withTimeInterval: batchSeconds, repeats: true) { [weak self] _ in self?.tick() }
    }

    func stop() {
        halt()
        OrientationLock.apply(OrientationLock.idle)
    }

    private func halt() {
        manager.stopDeviceMotionUpdates()
        timer?.invalidate()
        timer = nil
        lockWhenLandscape = false
        pending.removeAll()
    }

    private func rotation() -> Int {
        OrientationLock.scene.map { OrientationLock.rotation(of: $0.interfaceOrientation) } ?? 0
    }

    private func take(_ m: CMDeviceMotion) {
        let q = m.attitude.quaternion
        let (g, a) = fromCoreMotion(
            gravityG: [m.gravity.x, m.gravity.y, m.gravity.z],
            userAccelerationG: [m.userAcceleration.x, m.userAcceleration.y, m.userAcceleration.z])
        pending.append(MotionSample(
            t: m.timestamp * 1000, rot: rotation(), q: [q.x, q.y, q.z, q.w], g: g, a: a,
            r: [m.rotationRate.x, m.rotationRate.y, m.rotationRate.z]))
    }

    private func tick() {
        // locking only once landscape keeps a phone held upright from freezing in portrait
        if lockWhenLandscape, let scene = OrientationLock.scene, scene.interfaceOrientation.isLandscape {
            OrientationLock.apply(scene.interfaceOrientation == .landscapeRight ? .landscapeRight : .landscapeLeft)
            lockWhenLandscape = false
        }
        guard !pending.isEmpty else { return }
        let json = motionBatchJSON(pending)
        pending.removeAll()
        send(json)
    }
}
