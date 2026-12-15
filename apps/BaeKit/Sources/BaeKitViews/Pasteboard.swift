import BaeKit

#if canImport(AppKit)
    import AppKit
#else
    import UIKit
#endif

/// The general pasteboard, for the copy buttons of the shared views and of
/// each app.
public enum Pasteboard {
    /// Put `value` on the general pasteboard as plain text.
    public static func copy(_ value: String) {
        #if canImport(AppKit)
            NSPasteboard.general.clearContents()
            NSPasteboard.general.setString(value, forType: .string)
        #else
            UIPasteboard.general.string = value
        #endif
    }
}
