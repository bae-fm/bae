import BaeKit
import OSLog

#if canImport(AppKit)
    import AppKit
    import SwiftUI
#else
    import UIKit
#endif

private let logger = Logger.bae("Pasteboard")

/// Plain text on a pasteboard, the general one unless given another, for the copy buttons of the shared views and of
/// each app.
public enum Pasteboard {
    #if canImport(AppKit)
        /// Put `value` on `pasteboard` as plain text, and answer whether the
        /// pasteboard took it. macOS can refuse the text after it has already
        /// cleared what was there.
        public static func copy(
            _ value: String,
            to pasteboard: NSPasteboard = .general
        ) -> Bool {
            pasteboard.clearContents()
            let copied = pasteboard.setString(value, forType: .string)
            if !copied {
                logger.error(
                    "\(pasteboard.name.rawValue) refused a copied text"
                )
            }
            return copied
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

#if canImport(AppKit)
    /// What a copy button calls: it copies a text to the general pasteboard
    /// and answers whether the text was copied. A window that hosts the app's
    /// alerts sets one that also says when the text was refused.
    public struct CopyTextAction: Sendable {
        private let copy: @MainActor (String) -> Bool

        public init(_ copy: @escaping @MainActor (String) -> Bool) {
            self.copy = copy
        }

        /// Copy `value`. A button that confirms nothing has no use for the
        /// answer.
        @MainActor
        @discardableResult
        public func callAsFunction(_ value: String) -> Bool {
            copy(value)
        }

        /// This action, which also calls `refused` when the text was not
        /// copied.
        public func reportingRefusal(
            _ refused: @escaping @MainActor () -> Void
        ) -> CopyTextAction {
            CopyTextAction { value in
                let copied = self(value)
                if !copied { refused() }
                return copied
            }
        }
    }

    extension EnvironmentValues {
        @Entry
        public var copyText = CopyTextAction { Pasteboard.copy($0) }
    }
#endif
