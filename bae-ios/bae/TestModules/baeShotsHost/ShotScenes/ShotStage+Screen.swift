import SwiftUI
import UIKit

@testable import ShotsHarness

extension ShotStage {
    /// `screen` drawn as a whole iPhone screen draws it: below the status
    /// bar and above the home indicator, the window's safe areas that a
    /// component scene, drawn in the middle of the screen, does not get from
    /// the window as the app's screens do; ready once `isReady` holds and the
    /// scene's window has given its home indicator's inset.
    init(
        asScreen screen: some View,
        isReady: @escaping @MainActor () -> Bool = { true }
    ) throws {
        let height = UIApplication.shared.connectedScenes
            .compactMap { ($0 as? UIWindowScene)?.statusBarManager }
            .map(\.statusBarFrame.height)
            .max()
        guard let height, height > 0 else { throw NoStatusBar() }
        let homeIndicator = HomeIndicatorInset()
        self.init(
            AboveHomeIndicator(
                inset: homeIndicator,
                content: screen.safeAreaPadding(.top, height)
            ),
            isReady: { homeIndicator.height != nil && isReady() }
        )
    }
}

/// `content` above its window's home indicator, once the window has given
/// the indicator's inset.
private struct AboveHomeIndicator<Content: View>: View {
    let inset: HomeIndicatorInset
    let content: Content

    var body: some View {
        content
            .safeAreaPadding(.bottom, inset.height ?? 0)
            .background { HomeIndicatorReader(inset: inset) }
    }
}

/// The home indicator's inset of the window a scene shows in, once the scene
/// is in it: the host builds a scene's stage before its window.
@MainActor
@Observable
private final class HomeIndicatorInset {
    var height: CGFloat?
}

/// Reads its window's bottom safe area into `inset` once it is in a window.
private struct HomeIndicatorReader: UIViewRepresentable {
    let inset: HomeIndicatorInset

    func makeUIView(context _: Context) -> ReaderView {
        ReaderView(inset: inset)
    }

    func updateUIView(_: ReaderView, context _: Context) {}

    final class ReaderView: UIView {
        private let inset: HomeIndicatorInset

        init(inset: HomeIndicatorInset) {
            self.inset = inset
            super.init(frame: .zero)
            isUserInteractionEnabled = false
            isAccessibilityElement = false
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) {
            fatalError()
        }

        override func didMoveToWindow() {
            super.didMoveToWindow()
            setNeedsLayout()
        }

        override func layoutSubviews() {
            super.layoutSubviews()
            guard let window else { return }
            let bottom = window.safeAreaInsets.bottom
            if inset.height != bottom {
                inset.height = bottom
            }
        }
    }
}

/// The app's window scene reports no status bar to draw a screen under.
private struct NoStatusBar: Error, CustomStringConvertible {
    var description: String {
        "the window scene reports no status bar height"
    }
}
