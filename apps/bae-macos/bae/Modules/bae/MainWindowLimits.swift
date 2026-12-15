import AppKit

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
