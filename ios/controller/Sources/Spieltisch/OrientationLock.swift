import UIKit

/// The orientations the app currently allows, shared by the app delegate (which the system asks)
/// and the motion source (which changes the answer). Idle, it is what Info.plist declares.
enum OrientationLock {
    static var idle: UIInterfaceOrientationMask {
        UIDevice.current.userInterfaceIdiom == .pad ? .landscape : [.portrait, .landscape]
    }

    static var mask: UIInterfaceOrientationMask = idle

    /// Narrow (or widen) the allowed set and turn the screen to fit it now.
    static func apply(_ next: UIInterfaceOrientationMask) {
        // a mask outside Info.plist's set is refused by UIKit (iPad asked for portrait stays landscape)
        let allowed = next.intersection(idle)
        let next = allowed.isEmpty ? idle : allowed
        mask = next
        guard let scene = scene else { return }
        scene.windows.first?.rootViewController?.setNeedsUpdateOfSupportedInterfaceOrientations()
        scene.requestGeometryUpdate(.iOS(interfaceOrientations: next)) { error in
            NSLog("Spieltisch: orientation request refused: %@", "\(error)")
        }
    }

    static var scene: UIWindowScene? {
        UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }.first
    }

    /// Screen rotation in the shared frame: 0 portrait, 90 top edge to the left, 270 to the right.
    /// `.landscapeRight` has the home side on the right, so the top edge points left.
    /// (Upside-down portrait is not allowed by the app, so it reads as 0.)
    static func rotation(of orientation: UIInterfaceOrientation) -> Int {
        switch orientation {
        case .landscapeRight: return 90
        case .landscapeLeft: return 270
        default: return 0
        }
    }
}

final class AppDelegate: NSObject, UIApplicationDelegate {
    func application(_ application: UIApplication, supportedInterfaceOrientationsFor window: UIWindow?) -> UIInterfaceOrientationMask {
        OrientationLock.mask
    }
}
