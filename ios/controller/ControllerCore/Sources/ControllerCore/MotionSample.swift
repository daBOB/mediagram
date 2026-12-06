import Foundation

/// One reading in the frame the apps and the page share (device axes: x right, y out of the top
/// edge, z out of the screen). `t` is milliseconds, `rot` the locked screen rotation in degrees,
/// `q` device to world with world z up, `g` where gravity points (m/s²), `a` the device's own
/// acceleration with gravity removed (m/s²), `r` rotation rate in rad/s.
public struct MotionSample: Encodable, Equatable {
    public var t: Double
    public var rot: Int
    public var q: [Double]
    public var g: [Double]
    public var a: [Double]
    public var r: [Double]

    public init(t: Double, rot: Int, q: [Double], g: [Double], a: [Double], r: [Double]) {
        self.t = t; self.rot = rot; self.q = q; self.g = g; self.a = a; self.r = r
    }

    fileprivate var isFinite: Bool { t.isFinite && [q, g, a, r].allSatisfy { $0.allSatisfy(\.isFinite) } }
}

private let standardGravity = 9.81

/// CoreMotion's gravity (in g) already points down (face up is z = -1), and its user
/// acceleration already follows the device's motion, so only the unit changes.
public func fromCoreMotion(gravityG: [Double], userAccelerationG: [Double]) -> (g: [Double], a: [Double]) {
    (gravityG.map { $0 * standardGravity }, userAccelerationG.map { $0 * standardGravity })
}

/// Pure numbers only, so the result sits inside a single-quoted JS string without escaping. Keys
/// are written by hand in a fixed order to match the Android app byte for byte in shape. A sample
/// with a NaN or infinite component is dropped, so a glitch costs one sample, not the batch; a
/// batch with nothing left is `{"s":[]}`.
public func motionBatchJSON(_ samples: [MotionSample]) -> String {
    func list(_ v: [Double]) -> String { "[" + v.map { "\($0)" }.joined(separator: ",") + "]" }
    let items = samples.filter(\.isFinite).map {
        "{\"t\":\($0.t),\"rot\":\($0.rot),\"q\":\(list($0.q)),\"g\":\(list($0.g)),\"a\":\(list($0.a)),\"r\":\(list($0.r))}"
    }
    return "{\"s\":[" + items.joined(separator: ",") + "]}"
}
