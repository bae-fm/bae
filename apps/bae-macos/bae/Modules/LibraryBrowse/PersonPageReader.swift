import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

/// The live reads one person's page draws, open for one artist: its head,
/// the sections it has with the rows each shows and whether the catalogs'
/// lists are saved whole, and the bio and links it
/// shows for the device's language. Each value shows as its query delivers
/// it. While they are open, core hears that the artist's page is.
@MainActor
@Observable
final class PersonPageReader {
    private(set) var headReader = PersonHeadReader()
    var head: BridgePersonHead? { headReader.value }
    private(set) var listing: BridgePersonListing?
    var sections: [BridgeListedSection]? { listing?.sections }
    private(set) var shownText: BridgePersonShownText?

    // periphery:ignore - kept for its lifetime, never read.
    /// Says to core that the page is open, while kept.
    @ObservationIgnored
    private var openPage: (any Sendable)?
    @ObservationIgnored
    private var stopShownText: (() -> Void)?
    @ObservationIgnored
    private var stopSections: (() -> Void)?
    /// The preview's live list during the move to See all.
    @ObservationIgnored
    private(set) var expandedList: PersonSectionList?
    /// The width of See all in tiles, measured while the preview shows.
    @ObservationIgnored
    private(set) var fullWidthColumns: Int?

    func expand(_ list: PersonSectionList?) {
        expandedList = list
    }

    func measureFullWidth(columns: Int?) {
        fullWidthColumns = columns
    }

    /// Read the page of `personId` for a device set to `deviceLanguage`,
    /// ending the reads of the page before.
    func open(
        personId: String,
        deviceLanguage: String,
        reads: PersonReads,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        if headReader.isOpen { close() }
        openPage = reads.openPage(personId)
        headReader.open(personId: personId, reads: reads, onError: onError)
        do {
            let shown = ScreenSubscription(
                try reads.shownText(personId, deviceLanguage),
                onValue: { [weak self] in self?.shownText = $0 },
                onError: onError
            )
            stopShownText = { shown.stop() }
        }
        catch {
            onError(error)
        }
    }

    /// Read the sections the page of `personId` has, for a page that lays
    /// its albums out as `albumLayout`, ending the sections read before.
    func openSections(
        personId: String,
        albumLayout: BridgeAlbumLayout,
        reads: PersonReads,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        stopSections?()
        let listing = ScreenSubscription(
            reads.listing(personId, albumLayout),
            onValue: { [weak self] in self?.listing = $0 },
            onError: onError
        )
        stopSections = { listing.stop() }
    }

    /// Release the page's reads. An open editor can keep its person's
    /// head read after the page goes.
    func close() {
        openPage = nil
        headReader = PersonHeadReader()
        stopShownText?()
        stopShownText = nil
        stopSections?()
        stopSections = nil
        expandedList = nil
        fullWidthColumns = nil
        listing = nil
        shownText = nil
    }
}

/// A live read of one person's head, shared by the page and the editor
/// it opens. The read stops when both release it.
@MainActor
@Observable
final class PersonHeadReader {
    /// The head the last answer gave: `nil` before the first answer, and
    /// once the library has no such person.
    private(set) var value: BridgePersonHead?

    @ObservationIgnored
    private var read: DetailReader<BridgePersonHead>?

    var isOpen: Bool { read != nil }

    func open(
        personId: String,
        reads: PersonReads,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        let read = DetailReader<BridgePersonHead>(
            open: reads.head,
            onValue: { [weak self] _, value in self?.value = value },
            onError: { _, error in onError(error) }
        )
        self.read = read
        read.show(personId)
    }
}
