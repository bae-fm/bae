import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

/// A window showing one SwiftUI view. Closing it tells its owner, which lets
/// it go, so the view and everything it started end with the window and
/// opening it again builds them anew.
@MainActor
class HostingWindowController: NSWindowController, NSWindowDelegate {
    private let frameAutosave: WindowFrameAutosave?
    private let onClose: () -> Void

    /// `content` in a titled window of `contentSize`, or of the content's own
    /// size where that is nil, sized within the limits `sizing` names, with
    /// the window parts `bridging` names managed by the view. The content
    /// carries the stack its alerts and layers sit on, and reads the direction
    /// of the window's title bar (`TitleBarDirection`). `makeWindow` makes the
    /// window around the content's controller: a test passes a window of its
    /// own.
    init<Content: View>(
        content: ModalHosted<Content>,
        contentSize: CGSize?,
        sizing: NSHostingSizingOptions,
        bridging: NSHostingSceneBridgingOptions,
        framePlacement: WindowFrameAutosave.Opening? = nil,
        window makeWindow: (NSViewController) -> NSWindow = {
            NSWindow(contentViewController: $0)
        },
        configureWindow: @MainActor (NSWindow) -> Void = { _ in },
        onClose: @escaping () -> Void
    ) {
        frameAutosave = framePlacement?.autosave
        self.onClose = onClose
        let titleBarDirection = TitleBarDirection()
        let directed = content.layerEnvironment {
            $0.environment(titleBarDirection)
        }
        #if DEBUG
            let pendingWork = WindowPendingWork()
            let root = directed.layerEnvironment {
                $0.environment(\.windowPendingWork, pendingWork)
            }
        #else
            let root = directed
        #endif
        // The sheet modifier presents nothing. Without a sheet modifier on
        // the window's root view, SwiftUI closes the sheet of a view that
        // leaves inside the window's layout pass, where AppKit can crash as
        // it ends a sheet. With one, the sheet closes after the pass.
        let hosting = NSHostingController(
            rootView: root.sheet(isPresented: .constant(false)) { EmptyView() }
        )
        hosting.sizingOptions = sizing
        hosting.sceneBridgingOptions = bridging
        let window = makeWindow(hosting)
        // Set before the window takes its size, so its first layout has it.
        titleBarDirection.layoutDirection =
            window.windowTitlebarLayoutDirection == .rightToLeft
            ? .rightToLeft : .leftToRight
        #if DEBUG
            window.pendingViewWork = pendingWork
        #endif
        configureWindow(window)
        if window.styleMask.contains(.fullSizeContentView) {
            // The view draws under the buttons and needs no title bar inset.
            hosting.safeAreaRegions.remove(.container)
        }
        window.setContentSize(
            contentSize
                ?? hosting.sizeThatFits(
                    in: CGSize(
                        width: CGFloat.infinity,
                        height: CGFloat.infinity
                    )
                )
        )
        // A window restored at launch would open without the primary one.
        window.isRestorable = false
        window.tabbingMode = .disallowed
        // Its owner lets it go once it closes.
        window.isReleasedWhenClosed = false
        super.init(window: window)
        if let framePlacement {
            shouldCascadeWindows = false
            framePlacement.place(window, contentSized: contentSize == nil)
        }
        else {
            Self.center(window)
        }
        window.delegate = self
    }

    /// Centres a window that keeps no place of its own.
    private static func center(_ window: NSWindow) {
        #if DEBUG
            // A UI test's windows open on the display builds leased to it.
            if let screen = AppRuntime.screenForUITesting(
                environment: ProcessInfo.processInfo.environment,
                screens: NSScreen.screens
            ) {
                WindowFrameAutosave.Opening.center(
                    window,
                    size: window.frame.size,
                    on: screen
                )
            }
            else {
                window.center()
            }
        #else
            window.center()
        #endif
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not supported")
    }

    override func showWindow(_ sender: Any?) {
        let wasVisible = window?.isVisible == true
        super.showWindow(sender)
        if !wasVisible, let window {
            frameAutosave?.save(window)
        }
    }

    func windowWillClose(_: Notification) {
        onClose()
    }

    func windowDidMove(_ notice: Notification) {
        saveFrame(from: notice)
    }

    func windowDidEndLiveResize(_ notice: Notification) {
        saveFrame(from: notice)
    }

    func windowDidResize(_ notice: Notification) {
        saveFrame(from: notice, skipLiveResize: true)
    }

    private func saveFrame(
        from notice: Notification,
        skipLiveResize: Bool = false
    ) {
        if let frameAutosave, let window = notice.object as? NSWindow,
            !skipLiveResize || !window.inLiveResize
        {
            frameAutosave.save(window)
        }
    }
}

extension NSWindow {
    /// Lets the content reach the top of the window, under its buttons.
    func showOnlyWindowButtons() {
        styleMask.insert(.fullSizeContentView)
        titlebarAppearsTransparent = true
        titleVisibility = .hidden
    }
}
