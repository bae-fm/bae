import AppKit
import BaeKit
import BaeKitViews
import MacServices
import OSLog
import SwiftUI

private let logger = Logger.bae("SheetStack")

extension View {
    /// Presents `UiStore`'s open sheets as system sheets: the first on this
    /// view's window, and each other hung from the sheet before it.
    public func sheetStack() -> some View {
        modifier(SheetStack(level: 0))
    }
}

/// Presents the store's sheet at `level` on the window of the view it
/// modifies, and the sheets above it from inside that sheet.
private struct SheetStack: ViewModifier {
    let level: Int
    @Environment(UiStore.self)
    private var uiStore
    func body(content: Content) -> some View {
        content
            .sheet(
                item: Binding(
                    get: {
                        uiStore.sheets.indices.contains(level)
                            ? uiStore.sheets[level] : nil
                    },
                    set: { if $0 == nil { uiStore.dismissSheets(from: level) } }
                )
            ) { sheet in
                SizedSheet(sheet: sheet)
                    .modifier(SheetStack(level: level + 1))
            }
    }
}

/// A sheet's content, at the size it takes on the window the sheets hang
/// from when it sizes itself, or at its own size.
private struct SizedSheet: View {
    @CountsBody(SizedSheet.self)
    private var countsBody

    let sheet: PresentedSheet

    var body: some View {
        sizing.countsLayout(countsBody)
    }

    @ViewBuilder
    private var sizing: some View {
        if let size = sheet.size {
            // The sheet's window takes its size from the window the sheets
            // hang from, in AppKit, so a resize of that window runs no view
            // code.
            sheet.content
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(WindowSizedSheet(size: size))
        }
        else {
            sheet.content
        }
    }
}

/// Sizes the sheet window it is in to `size` of the size of the window at
/// the bottom of the sheets it hangs from, and again each time that window
/// resizes: a sheet hung from another sheet takes the size it would take on
/// the window, as the boards draw it.
private struct WindowSizedSheet: NSViewRepresentable {
    let size: @Sendable (CGSize) -> CGSize

    func makeNSView(context: Context) -> NSView {
        let view = SizingView(size: size)
        view.isHidden = true
        return view
    }

    func updateNSView(_ view: NSView, context: Context) {}

    private final class SizingView: NSView {
        private let size: @Sendable (CGSize) -> CGSize
        private var observers: [NSObjectProtocol] = []
        private var shown: NSKeyValueObservation?
        private weak var watchedWindow: NSWindow?

        init(size: @escaping @Sendable (CGSize) -> CGSize) {
            self.size = size
            super.init(frame: .zero)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) {
            fatalError("SizingView is made in code only")
        }

        override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            MainActor.assumeIsolated { follow() }
        }

        /// Sizes the sheet when AppKit shows it, which it does once it has
        /// attached the sheet to the window it hangs from, and again whenever
        /// something resizes it, such as SwiftUI, which sizes the window from
        /// its content, and whenever the window the sheets hang from
        /// resizes.
        private func follow() {
            observers.forEach(NotificationCenter.default.removeObserver)
            observers = []
            shown = nil
            watchedWindow = nil
            guard let sheet = window else { return }
            refitOnResize(of: sheet)
            shown = sheet.observe(\.isVisible, options: [.initial, .new]) {
                [weak self] _, change in
                guard change.newValue == true else { return }
                MainActor.assumeIsolated { self?.fit() }
            }
        }

        /// Fits the sheet again each time `window` resizes.
        private func refitOnResize(of window: NSWindow) {
            observers.append(
                NotificationCenter.default.addObserver(
                    forName: NSWindow.didResizeNotification,
                    object: window,
                    queue: .main
                ) { [weak self] _ in
                    MainActor.assumeIsolated { self?.fit() }
                }
            )
        }

        private func fit() {
            guard let sheet = window else { return }
            guard sheet.sheetParent != nil else {
                // SwiftUI sizes the sheet's window before AppKit attaches it.
                logger.debug(
                    "Sheet window \(sheet.windowNumber) hangs from no window yet; not sized"
                )
                return
            }
            let host = sheet.sheetRoot
            if watchedWindow !== host {
                watchedWindow = host
                refitOnResize(of: host)
            }
            let fitted = size(host.frame.size)
            guard sheet.contentLayoutRect.size != fitted else { return }
            sheet.contentMinSize = fitted
            sheet.contentMaxSize = fitted
            sheet.setContentSize(fitted)
        }
    }
}
