import Foundation
import XCTest
@testable import ControllerCore

final class MotionSampleTests: XCTestCase {
    private let sample = MotionSample(
        t: 1234.5, rot: 90,
        q: [0, 0, 0, 1], g: [0, 0, -9.5], a: [0, 1.5, 0], r: [0.25, 0, -0.5])

    func testBatchHasTheAgreedShape() throws {
        let json = motionBatchJSON([sample])
        XCTAssertEqual(
            json,
            #"{"s":[{"t":1234.5,"rot":90,"q":[0.0,0.0,0.0,1.0],"g":[0.0,0.0,-9.5],"a":[0.0,1.5,0.0],"r":[0.25,0.0,-0.5]}]}"#)
        let root = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(json.utf8)) as? [String: Any])
        XCTAssertEqual(Set(root.keys), ["s"])
        XCTAssertEqual((root["s"] as? [Any])?.count, 1)
    }

    func testGravityFaceUpPointsDown() {
        let m = fromCoreMotion(gravityG: [0, 0, -1], userAccelerationG: [0, 0, 0])
        XCTAssertEqual(m.g, [0, 0, -9.81])
    }

    // CoreMotion reports userAcceleration along the device's own motion, so a push toward the
    // top edge is already positive on y; the hardware check confirms it.
    func testPushTowardTheTopEdgeIsPositiveY() {
        let m = fromCoreMotion(gravityG: [0, 0, -1], userAccelerationG: [0, 0.5, 0])
        XCTAssertEqual(m.a[1], 4.905, accuracy: 1e-9)
    }

    func testJSONHasNoSingleQuote() {
        XCTAssertFalse(motionBatchJSON([sample, sample]).contains("'"))
    }

    func testANonFiniteSampleIsDropped() {
        var bad = sample
        bad.q = [.nan, 0, 0, 1]
        var badTime = sample
        badTime.t = .infinity
        let kept = try? JSONSerialization.jsonObject(
            with: Data(motionBatchJSON([sample, bad, badTime]).utf8)) as? [String: [Any]]
        XCTAssertEqual(kept?["s"]?.count, 1)
        XCTAssertEqual(motionBatchJSON([bad]), #"{"s":[]}"#)
    }
}
