#if canImport(AppKit)
    import AppKit
    import SwiftUI

    extension View {
        /// Calls `ended` once the window that the sheet around this view hangs
        /// from ends the sheet, whatever closed it. The view is then still up,
        /// with its state, and `onDisappear` runs only once AppKit lets go of
        /// the sheet's window.
        public func onSheetEnd(
            perform ended: @escaping @MainActor () -> Void
        ) -> some View {
            background(SheetEndWatch(ended: ended))
        }
    }

    /// An empty view that watches for the end of the sheet it is in.
    private struct SheetEndWatch: NSViewRepresentable {
        let ended: @MainActor () -> Void

        func makeNSView(context: Context) -> WatchView { WatchView() }

        func updateNSView(_ view: WatchView, context: Context) {
            view.ended = ended
        }

        final class WatchView: NSView {
            var ended: @MainActor () -> Void = {}
            private var watch: SheetEnd?

            override func viewDidMoveToWindow() {
                super.viewDidMoveToWindow()
                watch = window.map { window in
                    SheetEnd(of: window) { [weak self] in self?.ended() }
                }
            }
        }
    }
#endif
