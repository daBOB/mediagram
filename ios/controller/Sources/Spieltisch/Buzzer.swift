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
            impact(.rigid, intensity: 0.5)
        case "bump":
            impact(.medium)
        case "crash":
            impact(.heavy, twice: true)
        case "throw":
            impact(.soft)
        case "miss":
            impact(.light, twice: true)
        default:
            break
        }
    }

    /// Gap between the two taps of a pair. Short enough to read as one event, long enough that the
    /// Taptic Engine does not fuse them into a single tap.
    private static let secondTapGap: TimeInterval = 0.08

    /// One generator per call: it is prepared before the first tap and captured for the second, so the
    /// delayed tap does not pay the cold-start latency that would push it past the gap.
    private func impact(
        _ style: UIImpactFeedbackGenerator.FeedbackStyle,
        intensity: CGFloat = 1,
        twice: Bool = false
    ) {
        let generator = UIImpactFeedbackGenerator(style: style)
        generator.prepare()
        generator.impactOccurred(intensity: intensity)
        if twice {
            DispatchQueue.main.asyncAfter(deadline: .now() + Buzzer.secondTapGap) {
                generator.impactOccurred(intensity: intensity)
            }
        }
    }
}
