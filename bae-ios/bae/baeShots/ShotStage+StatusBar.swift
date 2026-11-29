import SwiftUI
import UIKit

extension ShotStage {
    /// `screen` drawn below the status bar's height, which a component
    /// scene, drawn in the middle of the screen, does not get from the
    /// window as the app's screens do; ready once `isReady` holds.
    init(
        underStatusBar screen: some View,
        isReady: @escaping @MainActor () -> Bool = { true }
    ) throws {
        let height = UIApplication.shared.connectedScenes
            .compactMap { ($0 as? UIWindowScene)?.statusBarManager }
            .map(\.statusBarFrame.height)
            .max()
        guard let height, height > 0 else { throw NoStatusBar() }
        self.init(screen.safeAreaPadding(.top, height), isReady: isReady)
    }
}

/// The app's window scene reports no status bar to draw a screen under.
private struct NoStatusBar: Error, CustomStringConvertible {
    var description: String {
        "the window scene reports no status bar height"
    }
}
