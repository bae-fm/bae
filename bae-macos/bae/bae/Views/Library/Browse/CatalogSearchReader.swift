import BaeKit
import SwiftUI

/// The live read of a catalog's artists listed under a name, open while the
/// Link sheet shows: it delivers where the search stands, from searching to
/// the artists, the missing key or a catalog out of reach.
@MainActor
@Observable
final class CatalogSearchReader {
    /// Where the search stands; `nil` until the read delivers its first
    /// value.
    private(set) var state: BridgeCatalogSearchState?

    @ObservationIgnored
    private var stop: (() -> Void)?
    @ObservationIgnored
    private var opening: Task<Void, Never>?

    /// Search `catalog` for `name`, ending the search before.
    func open(
        catalog: BridgeLookupCatalog,
        name: String,
        sources: PersonSources,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        close()
        opening = Task { [weak self] in
            do {
                let values = try await sources.searchCatalog(catalog, name)
                let subscription = ScreenSubscription(
                    values,
                    onValue: { self?.state = $0 },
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

    /// End the search and forget its answer.
    func close() {
        opening?.cancel()
        opening = nil
        stop?()
        stop = nil
        state = nil
    }
}
