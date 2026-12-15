import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

/// The live reads one person's page draws, open for one artist: its head,
/// the sections it has with the rows each shows, and the bio and links it
/// shows for the device's language. Each value shows as its query delivers
/// it.
@MainActor
@Observable
final class PersonPageReader {
    private(set) var head: BridgePersonHead?
    private(set) var sections: [BridgePersonSection]?
    private(set) var shownText: BridgePersonShownText?

    @ObservationIgnored
    private var stops: [() -> Void] = []
    @ObservationIgnored
    private var stopSections: (() -> Void)?

    /// Read the page of `personId` for a device set to `deviceLanguage`,
    /// ending the reads of the page before.
    func open(
        personId: String,
        deviceLanguage: String,
        reads: PersonReads,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        close()
        let headReader = DetailReader<BridgePersonHead>(
            open: reads.head,
            onValue: { [weak self] _, head in self?.head = head },
            onError: { _, error in onError(error) }
        )
        headReader.show(personId)
        stops = [{ headReader.close() }]
        do {
            let shown = ScreenSubscription(
                try reads.shownText(personId, deviceLanguage),
                onValue: { [weak self] in self?.shownText = $0 },
                onError: onError
            )
            stops.append { shown.stop() }
        }
        catch {
            onError(error)
        }
    }

    /// Read the sections the page of `personId` has, for a page that fits
    /// `tilesPerRow` tiles in a row, ending the sections read before.
    func openSections(
        personId: String,
        tilesPerRow: UInt64,
        reads: PersonReads,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        stopSections?()
        let sections = ScreenSubscription(
            reads.sections(personId, tilesPerRow),
            onValue: { [weak self] in self?.sections = $0.sections },
            onError: onError
        )
        stopSections = { sections.stop() }
    }

    /// End every read and forget what they delivered.
    func close() {
        for stop in stops { stop() }
        stops = []
        stopSections?()
        stopSections = nil
        head = nil
        sections = nil
        shownText = nil
    }
}
