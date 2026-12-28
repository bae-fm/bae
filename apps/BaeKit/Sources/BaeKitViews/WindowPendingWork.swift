#if DEBUG
    import Foundation
    import SwiftUI

    /// Work the window requested that SwiftUI has yet to start or complete.
    public final class WindowPendingWork: @unchecked Sendable {
        public enum Kind: Hashable, Sendable {
            case scheduledRead
            case sheetDismissal
            case unfinishedAction

            fileprivate var waiting: String {
                switch self {
                case .scheduledRead: "scheduled reads wait to start"
                case .sheetDismissal: "sheet dismissal completions wait to run"
                case .unfinishedAction: "actions wait to finish"
                }
            }
        }

        private let lock = NSLock()
        private var counts: [Kind: Int] = [:]

        @MainActor
        public private(set) var acceptsReads = true

        public init() {}

        /// Ends the lifetime of reads scheduled by the window's views.
        @MainActor
        public func close() {
            acceptsReads = false
        }

        public var waiting: String? {
            lock.withLock {
                description(of: .scheduledRead)
                    ?? description(of: .sheetDismissal)
            }
        }

        /// Whether no read waits to start, no sheet's dismissal waits and no
        /// counted action runs.
        public var isIdle: Bool { waiting == nil && unfinishedActions == nil }

        /// An action can keep the window unsettled while waiting for the
        /// fake to hand on an answer.
        public var unfinishedActions: String? {
            lock.withLock { description(of: .unfinishedAction) }
        }

        private func description(of kind: Kind) -> String? {
            guard let count = counts[kind], count > 0 else { return nil }
            return "\(count) \(kind.waiting)"
        }

        public func begin(_ kind: Kind) -> Token {
            lock.withLock { counts[kind, default: 0] += 1 }
            return Token(owner: self, kind: kind)
        }

        /// The pending work counts for the lifetime of this token.
        public final class Token: Sendable {
            private let owner: WindowPendingWork
            private let kind: Kind

            fileprivate init(owner: WindowPendingWork, kind: Kind) {
                self.owner = owner
                self.kind = kind
            }

            deinit {
                owner.lock.withLock { owner.counts[kind, default: 0] -= 1 }
            }
        }
    }

    extension EnvironmentValues {
        @Entry
        public var windowPendingWork: WindowPendingWork?
    }

    #if os(macOS)
        import AppKit
        import ObjectiveC

        extension NSWindow {
            @MainActor
            private static var pendingViewWorkKey: UInt8 = 0

            /// The same work that the window's host installs over its views.
            @MainActor
            public var pendingViewWork: WindowPendingWork? {
                get {
                    objc_getAssociatedObject(self, &NSWindow.pendingViewWorkKey)
                        as? WindowPendingWork
                }
                set {
                    objc_setAssociatedObject(
                        self,
                        &NSWindow.pendingViewWorkKey,
                        newValue,
                        .OBJC_ASSOCIATION_RETAIN_NONATOMIC
                    )
                }
            }
        }
    #endif
#endif
