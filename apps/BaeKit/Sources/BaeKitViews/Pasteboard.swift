import BaeKit
import OSLog

#if canImport(AppKit)
    import AppKit
#else
    import UIKit
#endif

private let logger = Logger.bae("Pasteboard")

/// Plain text on a pasteboard, the general one unless given another, for the copy buttons of the shared views and of
/// each app.
public enum Pasteboard {
    #if canImport(AppKit)
        /// Put `value` on `pasteboard` as plain text.
        public static func copy(
            _ value: String,
            to pasteboard: NSPasteboard = .general
        ) {
            pasteboard.clearContents()
            if !pasteboard.setString(value, forType: .string) {
                logger.error(
                    "\(pasteboard.name.rawValue) refused a copied text"
                )
            }
        }
    #else
        /// Put `value` on `pasteboard` as plain text.
        public static func copy(
            _ value: String,
            to pasteboard: UIPasteboard = .general
        ) {
            pasteboard.string = value
        }
    #endif
}
