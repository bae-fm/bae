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

/// The primary window's size limits for what it shows. The window takes
/// them from what it shows, never from its content's measured sizes: a
/// window that measured its content would lay the content out again after
/// each change, in the change's frame or a later one.
enum MainWindowLimits: Equatable {
    /// The library: never under `MainWindow.minSize`, and as large as the
    /// person makes it.
    case library
    /// A setup screen, fixed at its size.
    case fixed(CGSize)

    /// The content size a window opens at with these limits: the library's
    /// fitted to the screen, or the setup screen's.
    @MainActor
    var openingSize: CGSize {
        switch self {
        case .library: MainWindow.sizeOnMainScreen
        case .fixed(let size): size
        }
    }

    /// The smallest content size the window may take.
    var minSize: CGSize {
        switch self {
        case .library: MainWindow.minSize
        case .fixed(let size): size
        }
    }

    /// The largest content size the window may take.
    var maxSize: CGSize {
        switch self {
        case .library:
            CGSize(
                width: CGFloat.greatestFiniteMagnitude,
                height: CGFloat.greatestFiniteMagnitude
            )
        case .fixed(let size): size
        }
    }

    /// Gives `window` these limits, and sizes its content into them where
    /// its size falls outside them, keeping the window's top left corner.
    @MainActor
    func apply(to window: NSWindow) {
        window.contentMinSize = minSize
        window.contentMaxSize = maxSize
        let shown = window.contentRect(forFrameRect: window.frame).size
        let size = CGSize(
            width: min(max(shown.width, minSize.width), maxSize.width),
            height: min(max(shown.height, minSize.height), maxSize.height)
        )
        guard size != shown else { return }
        let frame = window.frameRect(
            forContentRect: CGRect(origin: .zero, size: size)
        )
        window.setFrame(
            CGRect(
                x: window.frame.minX,
                y: window.frame.maxY - frame.height,
                width: frame.width,
                height: frame.height
            ),
            display: true
        )
    }
}

/// The main window's chrome around the shell: the themed background.
struct MainWindowChrome<Content: View>: View {
    @CountsBody(MainWindowChrome.self)
    private var countsBody

    @ViewBuilder
    let content: Content

    var body: some View {
        content
            .windowBackground()
            .countsLayout(countsBody)
    }
}

/// A setup screen at its fixed size, which the primary window takes while
/// bootstrap shows (`MainWindowLimits.fixed`).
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
