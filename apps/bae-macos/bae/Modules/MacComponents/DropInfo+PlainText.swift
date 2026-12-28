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
        failed: @escaping @MainActor (DisplayError) -> Void,
        then receive: @escaping @MainActor ([String]) -> Void
    ) {
        itemProviders(for: [UTType.plainText])
            .loadPlainText(
                counting: unanswered,
                failed: failed,
                then: receive
            )
    }
}

extension [NSItemProvider] {
    /// Read each provider's plain-text string, and hand them to `receive`, in
    /// the providers' order, on the main actor once every item has loaded.
    /// The drop counts in `unanswered` until then, as `loadDropped` counts
    /// it. A drag can come from any app, so an item that fails to load, or
    /// loads as something else, is an expected failure: the drop logs it,
    /// hands `failed` the line that says it could not be read, with why, and
    /// writes none of what it carried.
    public func loadPlainText(
        counting unanswered: UnansweredCount?,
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
                var failures: [UnreadDroppedItem] = []
                for item in loaded {
                    switch item {
                    case .success(let string): strings.append(string)
                    case .failure(let unread): failures.append(unread)
                    }
                }
                guard failures.isEmpty else {
                    let reasons = failures.map(\.reason).joined(separator: "; ")
                    logger.error("could not read a drop's text: \(reasons)")
                    failed(DisplayError(unread: failures))
                    return
                }
                receive(strings)
            }
        )
    }
}
