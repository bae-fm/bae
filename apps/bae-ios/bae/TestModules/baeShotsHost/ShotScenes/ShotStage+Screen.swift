import SwiftUI
import UIKit

@testable import ShotsHarness

extension ShotStage {
    /// `screen` drawn as a whole iPhone screen draws it: below the status
    /// bar and above the home indicator, the window's safe areas that a
    /// component scene, drawn in the middle of the screen, does not get from
    /// the window as the app's screens do; ready once `isReady` holds and the
    /// scene's window has given those insets, and drawn once `isDrawn` holds.
    init(
        asScreen screen: some View,
        isReady: @escaping @MainActor () -> Bool = { true },
        isDrawn: @escaping @MainActor (UIView) -> Bool = { _ in true }
    ) {
        let insets = WindowInsets()
        self.init(
            WithinWindowInsets(insets: insets, content: screen),
            isReady: { insets.safeArea != nil && isReady() },
            isDrawn: isDrawn
        )
    }
}

/// `content` within its window's status bar and home indicator insets, once
/// the window has given them.
private struct WithinWindowInsets<Content: View>: View {
    let insets: WindowInsets
    let content: Content

    var body: some View {
        content
            .safeAreaPadding(.top, insets.safeArea?.top ?? 0)
            .safeAreaPadding(.bottom, insets.safeArea?.bottom ?? 0)
            .background { WindowInsetsReader(insets: insets) }
    }
}

/// The safe area insets of the window a scene shows in, once the scene is in
/// it: the host builds a scene's stage before its window.
@MainActor
@Observable
private final class WindowInsets {
    var safeArea: UIEdgeInsets?
}

/// Reads its window's safe area into `insets` once it is in a window.
private struct WindowInsetsReader: UIViewRepresentable {
    let insets: WindowInsets

    func makeUIView(context _: Context) -> ReaderView {
        ReaderView(insets: insets)
    }

    func updateUIView(_: ReaderView, context _: Context) {}

    final class ReaderView: UIView {
        private let insets: WindowInsets

        init(insets: WindowInsets) {
            self.insets = insets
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
            let safeArea = window.safeAreaInsets
            if insets.safeArea != safeArea {
                insets.safeArea = safeArea
            }
        }
    }
}
