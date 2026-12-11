import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The primary window's sizes while a library is open; it contracts to
/// `WelcomeWindow.size` when the library closes.
enum MainWindow {
    static let minSize = CGSize(width: 900, height: 600)
    /// The size a library opens at on a display with room for it.
    static let defaultSize = CGSize(width: 1350, height: 850)
    /// What the window takes from its content: the size limits, never the
    /// content's ideal size, which would size the content once more at each
    /// change.
    static let sizing: NSHostingSizingOptions = [.minSize, .maxSize]

    /// The size a library opens at on a display whose area beside the menu
    /// bar and Dock is `visibleArea`: `defaultSize`, cut down so the window
    /// and its title bar fit in that area, and never under `minSize`.
    @MainActor
    static func size(fitting visibleArea: CGSize) -> CGSize {
        let titleBarHeight =
            NSWindow.frameRect(forContentRect: .zero, styleMask: .titled)
            .height
        return CGSize(
            width: max(
                minSize.width,
                min(defaultSize.width, visibleArea.width)
            ),
            height: max(
                minSize.height,
                min(defaultSize.height, visibleArea.height - titleBarHeight)
            )
        )
    }

    /// The size a library opens at on the screen of the window with the
    /// keyboard focus, which is where the primary window opens a library.
    @MainActor
    static var sizeOnMainScreen: CGSize {
        guard let screen = NSScreen.main else {
            preconditionFailure("the primary window opens with no screen")
        }
        return size(fitting: screen.visibleFrame.size)
    }
}

/// Bootstrap is a fixed-size setup view inside the primary window.
enum WelcomeWindow {
    static let size = CGSize(width: 690, height: 600)
}

/// The main window's chrome around the shell: its size limits and the
/// themed background.
struct MainWindowChrome<Content: View>: View {
    @CountsBody(MainWindowChrome.self)
    private var countsBody

    @ViewBuilder
    let content: Content

    var body: some View {
        MainWindowFrame {
            content
        }
        .windowBackground()
        .countsLayout(countsBody)
    }
}

/// The library window's size limits: never under `MainWindow.minSize`, and
/// as large as the person makes it. The limits never depend on the content,
/// so the window hosting the shell, which measures its content's minimum and
/// maximum sizes whenever the content changes, measures only this layout and
/// never the shell, whatever in the shell changed: during playback, the
/// position it shows changes several times a second.
///
/// SwiftUI places the layout at the answer to the window's minimum-size
/// measurement too. That placement gives the shell the size it was last
/// placed at, so the shell, which nothing shows at the minimum, is sized once
/// per change and not a second time at the minimum.
private struct MainWindowFrame: Layout {
    /// The size the shell was last placed at on screen.
    final class Shown {
        var size: CGSize?
    }

    func makeCache(subviews _: Subviews) -> Shown {
        Shown()
    }

    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews _: Subviews,
        cache _: inout Shown
    ) -> CGSize {
        CGSize(
            width: max(
                proposal.width ?? MainWindow.minSize.width,
                MainWindow.minSize.width
            ),
            height: max(
                proposal.height ?? MainWindow.minSize.height,
                MainWindow.minSize.height
            )
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache shown: inout Shown
    ) {
        // The window measures its minimum size by proposing zero.
        let size =
            proposal == .zero ? shown.size ?? bounds.size : bounds.size
        if proposal != .zero {
            shown.size = size
        }
        for subview in subviews {
            subview.place(
                at: CGPoint(x: bounds.midX, y: bounds.midY),
                anchor: .center,
                proposal: ProposedViewSize(size)
            )
        }
    }
}

/// Fixes the primary window to the setup size while bootstrap shows.
struct MacWelcomeWindow<Content: View>: View {
    @CountsBody(MacWelcomeWindow.self)
    private var countsBody

    var size = WelcomeWindow.size
    @ViewBuilder
    let content: Content

    var body: some View {
        content
            .frame(
                width: size.width,
                height: size.height
            )
            .windowBackground()
            // The boards draw the lights 5 pt right and 5 pt down from
            // AppKit's place.
            .modifier(TrafficLightOffset(xOffset: 5, yOffset: 5))
            .countsLayout(countsBody)
    }
}
