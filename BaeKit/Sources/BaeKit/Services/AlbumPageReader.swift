import Foundation
import Observation

/// The album page's four live reads, which the page shows as one value: the
/// album's head, the choices among its releases, the shown release and the
/// shown release's tracks. Each read answers on its own: a rating reruns only
/// the head, another release only the choices, the release and the tracks.
/// The reader hands on a value only while all four answer what the page shows
/// now.
@MainActor
@Observable
public final class AlbumPageReader {
    /// What the page shows, once all four reads answered it; `nil` before, and
    /// while the album is missing.
    public private(set) var state = LibraryProjectionState<AlbumPageValue>()

    @ObservationIgnored
    private let library: Library
    @ObservationIgnored
    private var request: BridgeAlbumDetailRequest?
    @ObservationIgnored
    private var head: BridgeAlbumHead?
    @ObservationIgnored
    private var headId: String?
    @ObservationIgnored
    private var choices: BridgeAlbumReleaseChoices?
    @ObservationIgnored
    private var choicesRequest: BridgeAlbumDetailRequest?
    @ObservationIgnored
    private var release: BridgeRelease?
    @ObservationIgnored
    private var trackList: BridgeAlbumTrackList?
    @ObservationIgnored
    private var trackListRequest: BridgeAlbumDetailRequest?
    /// Whether each read answered the request shown now.
    @ObservationIgnored
    private var headDelivered = false
    @ObservationIgnored
    private var choicesDelivered = false
    @ObservationIgnored
    private var releaseDelivered = false
    @ObservationIgnored
    private var trackListDelivered = false
    @ObservationIgnored
    private var headReader: DetailReader<BridgeAlbumHead>?
    @ObservationIgnored
    private var choicesReader:
        KeyedDetailReader<BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest>?
    @ObservationIgnored
    private var releaseReader: DetailReader<BridgeRelease>?
    @ObservationIgnored
    private var trackListReader:
        KeyedDetailReader<BridgeAlbumTrackList, BridgeAlbumDetailRequest>?

    public init(library: Library) {
        self.library = library
    }

    /// Show the album and release `request` names, opening the reads on first
    /// use. Another album or release moves each read in place; the page keeps
    /// the last value until the new one answers.
    public func show(_ request: BridgeAlbumDetailRequest) {
        if self.request?.albumId != request.albumId {
            head = nil
            headDelivered = false
        }
        self.request = request
        headReader =
            headReader
            ?? DetailReader(
                open: library.albumHead,
                onValue: { [weak self] id, value in
                    guard let self else { return }
                    head = value
                    headId = id
                    headDelivered = true
                    publish()
                },
                onError: { [weak self] _, error in self?.fail(error) }
            )
        choicesReader =
            choicesReader
            ?? KeyedDetailReader(
                open: library.albumReleaseChoices,
                onValue: { [weak self] request, value in
                    guard let self else { return }
                    choices = value
                    choicesRequest = request
                    choicesDelivered = true
                    showShownRelease()
                    publish()
                },
                onError: { [weak self] _, error in self?.fail(error) }
            )
        releaseReader =
            releaseReader
            ?? DetailReader(
                open: library.releaseDetail,
                onValue: { [weak self] _, value in
                    guard let self else { return }
                    release = value
                    releaseDelivered = true
                    publish()
                },
                onError: { [weak self] _, error in self?.fail(error) }
            )
        trackListReader =
            trackListReader
            ?? KeyedDetailReader(
                open: library.albumTrackList,
                onValue: { [weak self] request, value in
                    guard let self else { return }
                    trackList = value
                    trackListRequest = request
                    trackListDelivered = true
                    publish()
                },
                onError: { [weak self] _, error in self?.fail(error) }
            )
        headReader?.show(request.albumId)
        choicesReader?.show(request)
        trackListReader?.show(request)
    }

    /// Read the page again on fresh reads, after one failed.
    public func retry() {
        headReader?.retry()
        choicesReader?.retry()
        releaseReader?.retry()
        trackListReader?.retry()
    }

    /// Stop showing anything and end the reads.
    public func close() {
        headReader?.close()
        choicesReader?.close()
        releaseReader?.close()
        trackListReader?.close()
        request = nil
    }

    /// Point the release read at the release the choices show.
    private func showShownRelease() {
        guard let choices,
            choices.releases.indices.contains(Int(choices.shownReleaseIndex))
        else { return }
        let id = choices.releases[Int(choices.shownReleaseIndex)].id
        if releaseReader?.id != id { releaseDelivered = false }
        releaseReader?.show(id)
    }

    /// Hand on the page once its four reads answer what it shows now.
    private func publish() {
        guard let request else { return }
        guard headDelivered, choicesDelivered, trackListDelivered else {
            return
        }
        // The album is missing, or has no release.
        guard let head, let choices, let trackList else {
            state = LibraryProjectionState(value: nil, delivered: true)
            return
        }
        guard headId == request.albumId, choicesRequest == request,
            trackListRequest == request,
            choices.releases.indices.contains(Int(choices.shownReleaseIndex)),
            let release,
            release.id == choices.releases[Int(choices.shownReleaseIndex)].id
        else { return }
        state = LibraryProjectionState(
            value: AlbumPageValue(
                head: head,
                choices: choices,
                release: release,
                trackList: trackList
            ),
            delivered: true
        )
    }

    /// Show why a read failed, over the last page while it is of the album
    /// shown now.
    private func fail(_ error: any Error) {
        let shown = state.value.flatMap {
            $0.head.album.id == request?.albumId ? $0 : nil
        }
        state = LibraryProjectionState(
            value: shown,
            delivered: shown != nil && state.delivered,
            error: DisplayError(error)
        )
    }
}
