import BaeKit
import BaeKitStore
import MacServices
import OSLog
import SwiftUI
import UniformTypeIdentifiers

private let logger = Logger.bae("DropInfo")

extension DropInfo {
    /// `loadPlainText` of the plain-text items the drop carries.
    public func loadPlainText(
        counting unanswered: UnansweredCount?,
        bugReporter: BugReports,
        failed: @escaping @MainActor (DisplayError) -> Void,
        then receive: @escaping @MainActor ([String]) -> Void
    ) {
        itemProviders(for: [UTType.plainText])
            .loadPlainText(
                counting: unanswered,
                bugReporter: bugReporter,
                failed: failed,
                then: receive
            )
    }
}

extension [NSItemProvider] {
    /// Read each provider's plain-text string, and hand them to `receive`, in
    /// the providers' order, on the main actor once every item has loaded.
    /// The drop counts in `unanswered` until then, as `loadDropped` counts
    /// it. bae's own drags carry only text, so an item that fails to load, or
    /// loads as something else, is a bug: the drop reports it to
    /// `bugReporter`, logs it, hands `failed` the line that says something
    /// went wrong, and writes none of what it carried.
    public func loadPlainText(
        counting unanswered: UnansweredCount?,
        bugReporter: BugReports,
        failed: @escaping @MainActor (DisplayError) -> Void,
        then receive: @escaping @MainActor ([String]) -> Void
    ) {
        loadDropped(
            .plainText,
            counting: unanswered,
            read: { item in
                if let data = item as? Data {
                    String(data: data, encoding: .utf8)
                }
                else {
                    item as? String
                }
            },
            then: { loaded in
                var strings: [String] = []
                var failures: [String] = []
                for item in loaded {
                    switch item {
                    case .success(let string): strings.append(string)
                    case .failure(let unread): failures.append(unread.reason)
                    }
                }
                guard failures.isEmpty else {
                    logger.reportBug(
                        operation: "load a drop's text",
                        detail: AppBug(
                            "a dropped item did not load as text",
                            localDetail: failures.joined(separator: "; ")
                        ),
                        to: bugReporter
                    )
                    failed(
                        DisplayError(
                            line: localizedCoreString(
                                "core.error.category.internal"
                            )
                        )
                    )
                    return
                }
                receive(strings)
            }
        )
    }
}
