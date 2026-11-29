import SwiftUI
import UIKit

extension ShotStage {
    /// `screen` drawn as a whole iPhone screen draws it: below the status
    /// bar and above the home indicator, the window's safe areas that a
    /// component scene, drawn in the middle of the screen, does not get from
    /// the window as the app's screens do; ready once `isReady` holds.
    init(
        asScreen screen: some View,
        isReady: @escaping @MainActor () -> Bool = { true }
    ) throws {
        let windowScene = UIApplication.shared.connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .first { $0.statusBarManager?.statusBarFrame.height ?? 0 > 0 }
        guard
            let windowScene,
            let statusBar = windowScene.statusBarManager?.statusBarFrame.height
        else { throw NoStatusBar() }
        guard let window = windowScene.windows.first else { throw NoWindow() }
        self.init(
            screen
                .safeAreaPadding(.top, statusBar)
                .safeAreaPadding(.bottom, window.safeAreaInsets.bottom),
            isReady: isReady
        )
    }
}

/// The app's window scene reports no status bar to draw a screen under.
private struct NoStatusBar: Error, CustomStringConvertible {
    var description: String {
        "the window scene reports no status bar height"
    }
}

/// The app's window scene has no window to read the home indicator's inset
/// from.
private struct NoWindow: Error, CustomStringConvertible {
    var description: String {
        "the window scene has no window"
    }
}
