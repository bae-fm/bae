import BaeKit
import BaeKitStore
import Foundation
import Observation

/// The album page's four live reads, which the page shows as one value: the
/// album's head, the choices among its releases, the shown release and the
/// shown release's tracks. Each read answers on its own: a rating reruns only
/// the head, another release only the choices, the release and the tracks.
/// The page's state is worked out from the four answers each time one
/// arrives, and holds a page only while all four answer what the page shows
/// now.
@MainActor
@Observable
public final class AlbumPageReader {
    /// What the page shows, once all four reads answered it; `nil` before, and
    /// while the album is missing. Another release of the album keeps the last
    /// page until the new one is read.
    public private(set) var state = LibraryProjectionState<AlbumPageValue>()

    @ObservationIgnored
    private let library: Library
    @ObservationIgnored
    private var request: BridgeAlbumDetailRequest?
    /// Each read's last answer, with the item it answered.
    @ObservationIgnored
    private var head: DetailDelivery<BridgeAlbumHead>?
    @ObservationIgnored
    private var choices:
        KeyedDetailDelivery<
            BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest
        >?
    @ObservationIgnored
    private var release:
        KeyedDetailDelivery<BridgeRelease, BridgeAlbumDetailRequest>?
    @ObservationIgnored
    private var trackList:
        KeyedDetailDelivery<BridgeAlbumTrackList, BridgeAlbumDetailRequest>?
    /// Why a read failed, until the next `show` or `retry`.
    @ObservationIgnored
    private var failure: DisplayError?
    @ObservationIgnored
    private var headReader: DetailReader<BridgeAlbumHead>?
    @ObservationIgnored
    private var choicesReader:
        KeyedDetailReader<BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest>?
    @ObservationIgnored
    private var releaseReader:
        KeyedDetailReader<BridgeRelease, BridgeAlbumDetailRequest>?
    @ObservationIgnored
    private var trackListReader:
        KeyedDetailReader<BridgeAlbumTrackList, BridgeAlbumDetailRequest>?

    public init(library: Library) {
        self.library = library
    }

    /// Show the album and release `request` names, opening the reads on first
    /// use. Another album or release moves each read in place.
    public func show(_ request: BridgeAlbumDetailRequest) {
        if self.request?.albumId != request.albumId {
            state = LibraryProjectionState()
        }
        if self.request != request {
            failure = nil
        }
        self.request = request
        headReader =
            headReader
            ?? DetailReader(
                open: library.albumPageReads.albumHead,
                onValue: { [weak self] id, value in
                    self?.head = DetailDelivery(id: id, value: value)
                    self?.refresh()
                },
                onError: { [weak self] _, error in self?.fail(error) }
            )
        choicesReader =
            choicesReader
            ?? KeyedDetailReader(
                open: library.albumPageReads.albumReleaseChoices,
                onValue: { [weak self] id, value in
                    self?.choices = KeyedDetailDelivery(id: id, value: value)
                    self?.refresh()
                },
                onError: { [weak self] _, error in self?.fail(error) }
            )
        releaseReader =
            releaseReader
            ?? KeyedDetailReader(
                open: library.albumPageReads.albumRelease,
                onValue: { [weak self] id, value in
                    self?.release = KeyedDetailDelivery(id: id, value: value)
                    self?.refresh()
                },
                onError: { [weak self] _, error in self?.fail(error) }
            )
        trackListReader =
            trackListReader
            ?? KeyedDetailReader(
                open: library.albumPageReads.albumTrackList,
                onValue: { [weak self] id, value in
                    self?.trackList = KeyedDetailDelivery(id: id, value: value)
                    self?.refresh()
                },
                onError: { [weak self] _, error in self?.fail(error) }
            )
        headReader?.show(request.albumId)
        choicesReader?.show(request)
        releaseReader?.show(request)
        trackListReader?.show(request)
        refresh()
    }

    /// Read the page again on fresh reads, after one failed.
    public func retry() {
        failure = nil
        headReader?.retry()
        choicesReader?.retry()
        releaseReader?.retry()
        trackListReader?.retry()
        refresh()
    }

    /// Stop showing anything and end the reads.
    public func close() {
        headReader?.close()
        choicesReader?.close()
        releaseReader?.close()
        trackListReader?.close()
        request = nil
    }

    /// What the four answers say about the page shown now: `nil` while a read
    /// has not answered it, a missing page when the answers say the album is
    /// gone, else the page.
    private func answeredPage() -> AlbumPageValue?? {
        guard let request,
            let head, head.id == request.albumId,
            let choices, choices.id == request,
            let release, release.id == request,
            let trackList, trackList.id == request
        else { return nil }
        guard let headValue = head.value,
            let choicesValue = choices.value,
            let releaseValue = release.value,
            let trackListValue = trackList.value
        else { return .some(nil) }
        return .some(
            AlbumPageValue(
                head: headValue,
                choices: choicesValue,
                release: releaseValue,
                trackList: trackListValue
            )
        )
    }

    /// Work out the state from the four answers and the failure.
    private func refresh() {
        let shown = state.value
        if let failure {
            state = LibraryProjectionState(
                value: shown,
                delivered: shown != nil,
                error: failure
            )
        }
        else if let answered = answeredPage() {
            state = LibraryProjectionState(value: answered, delivered: true)
        }
    }

    private func fail(_ error: any Error) {
        failure = DisplayError(error)
        refresh()
    }
}
