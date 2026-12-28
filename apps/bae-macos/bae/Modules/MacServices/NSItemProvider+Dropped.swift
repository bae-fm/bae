import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import UniformTypeIdentifiers

/// Why a dropped item did not load as what its reader takes.
public struct UnreadDroppedItem: Error, Sendable {
    /// The load's error, or the type the item loaded as.
    public let reason: String
}

extension [NSItemProvider] {
    /// Loads each provider's item of `contentType`, reads it with `read`, and
    /// hands `receive` what each gave, in the providers' order, on the main
    /// actor once all have loaded. The loads start in this call, which a drop
    /// makes before it returns.
    ///
    /// The drop counts in `unanswered` as a command from this call until
    /// `receive` returns, and a command that `receive` starts is part of it,
    /// so no settle finds the app idle between the drop and what it does.
    public func loadDropped<Value: Sendable>(
        _ contentType: UTType,
        counting unanswered: UnansweredCount?,
        read: @escaping @Sendable (any NSSecureCoding) -> Value?,
        then receive:
            @escaping @MainActor ([Result<Value, UnreadDroppedItem>]) -> Void
    ) {
        let loads = map { provider in
            let load = OneAnswer<Result<Value, UnreadDroppedItem>>()
            provider.loadItem(
                forTypeIdentifier: contentType.identifier,
                options: nil
            ) { item, error in
                if let value = item.flatMap(read) {
                    load.give(.success(value))
                }
                else {
                    let reason =
                        error.map { String(reflecting: $0) }
                        ?? "loaded as \(String(describing: item.map { type(of: $0) }))"
                    load.give(.failure(UnreadDroppedItem(reason: reason)))
                }
            }
            return load
        }
        UnansweredCommand.task(counting: unanswered) {
            var loaded: [Result<Value, UnreadDroppedItem>] = []
            for load in loads {
                loaded.append(await load.value)
            }
            receive(loaded)
        }
    }
}

extension DisplayError {
    /// Says that dropped items can't be read, with why as the details.
    public init(unread items: [UnreadDroppedItem]) {
        self.init(
            line: String(localized: "Could not read dropped item"),
            detail: items.map(\.reason).joined(separator: "; ")
        )
    }
}
