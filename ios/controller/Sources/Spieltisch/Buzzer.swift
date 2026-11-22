import AudioToolbox
import UIKit

/// One feel per game-night moment. "Your turn" uses the full vibration, which is felt through a
/// table; the others are haptic taps. iPads have no motor: every call simply does nothing there.
final class Buzzer {
    func buzz(_ kind: String) {
        switch kind {
        case "accepted":
            UIImpactFeedbackGenerator(style: .light).impactOccurred()
        case "turn":
            AudioServicesPlaySystemSound(kSystemSoundID_Vibrate)
        case "wrong":
            UINotificationFeedbackGenerator().notificationOccurred(.error)
        case "won":
            UINotificationFeedbackGenerator().notificationOccurred(.success)
            AudioServicesPlaySystemSound(kSystemSoundID_Vibrate)
        case "hit":
            impact(.rigid)
        case "bump":
            impact(.medium)
        case "crash":
            impact(.heavy)
            impact(.heavy, after: 0.08)
        case "throw":
            impact(.soft)
        case "miss":
            impact(.light)
            impact(.light, after: 0.08)
        default:
            break
        }
    }

    /// The second tap of a pair is delayed so the Taptic Engine does not fuse the two into one.
    private func impact(_ style: UIImpactFeedbackGenerator.FeedbackStyle, after delay: TimeInterval = 0) {
        let fire = { UIImpactFeedbackGenerator(style: style).impactOccurred() }
        if delay == 0 {
            fire()
        } else {
            DispatchQueue.main.asyncAfter(deadline: .now() + delay, execute: fire)
        }
    }
}
