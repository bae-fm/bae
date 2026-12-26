import AppKit
import BaeKit
import BaeKitViews
import OSLog

private let logger = Logger.bae("SheetRootWatch")

/// Follows a window that AppKit shows as a sheet: once it shows the window,
/// which it does after it has attached the sheet, reports the window at the
/// bottom of the sheets it hangs from, and again each time that window
/// resizes. SwiftUI puts a sheet's views in its window before AppKit attaches
/// it, so the window a view moves to may hang from no window yet. The watch
/// ends when it is freed.
@MainActor
final class SheetRootWatch {
    private let changed: @MainActor (NSWindow) -> Void
    private var shown: NSKeyValueObservation?
    private var resizes: WindowNoticeWatch?

    init(
        of sheet: NSWindow,
        changed: @escaping @MainActor (NSWindow) -> Void
    ) {
        self.changed = changed
        shown = sheet.observe(\.isVisible, options: [.initial, .new]) {
            [weak self] sheet, change in
            guard change.newValue == true else { return }
            MainActor.assumeIsolated { self?.follow(sheet) }
        }
    }

    private func follow(_ sheet: NSWindow) {
        guard sheet.sheetParent != nil else {
            logger.warning(
                "Window \(sheet.windowNumber) shows and hangs from no window, so nothing is sized from one"
            )
            return
        }
        let root = sheet.sheetRoot
        resizes = WindowNoticeWatch(of: root, changed: changed)
        changed(root)
    }
}
