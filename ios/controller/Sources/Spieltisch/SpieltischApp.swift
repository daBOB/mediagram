import SwiftUI

@main
struct SpieltischApp: App {
    @UIApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    init() { BoardFonts.register() }

    var body: some Scene {
        WindowGroup {
            ContentView()
        }
    }
}
