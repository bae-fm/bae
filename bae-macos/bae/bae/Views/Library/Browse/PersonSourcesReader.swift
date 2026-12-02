import BaeKit
import SwiftUI

/// The live read of what the sources of a person's linked records say, open
/// while a field's source menu shows: opening the menu asks every source, and
/// each shows as it answers.
@MainActor
@Observable
final class PersonSourcesReader {
    /// Each source asked and where its answer stands; `nil` until the read
    /// delivers its first value.
    private(set) var entries: [BridgeSourceEntry]?

    @ObservationIgnored
    private var stop: (() -> Void)?
    @ObservationIgnored
    private var opening: Task<Void, Never>?

    /// Ask the sources about `artistId`, ending the ask before.
    func open(
        artistId: String,
        sources: PersonSources,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        close()
        opening = Task { [weak self] in
            do {
                let values = try await sources.sources(artistId)
                let subscription = ScreenSubscription(
                    values,
                    onValue: { self?.entries = $0.sources },
                    onError: onError
                )
                self?.stop = { subscription.stop() }
                if Task.isCancelled { self?.close() }
            }
            catch {
                if !Task.isCancelled { onError(error) }
            }
        }
    }

    /// End the ask and forget the answers.
    func close() {
        opening?.cancel()
        opening = nil
        stop?()
        stop = nil
        entries = nil
    }
}
