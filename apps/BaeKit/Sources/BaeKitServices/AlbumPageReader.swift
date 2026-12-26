import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("AlbumPageReader")

/// The album page's four live reads, which the page shows as one value: the
/// album's head, the choices among its releases, the shown release and the
/// shown release's tracks. Each read answers on its own: a rating reruns only
/// the head, another release only the choices, the release and the tracks.
/// The page's state is worked out from the four answers each time one
/// arrives, and holds a page only while all four answer what the page shows
/// now. While a delete that the page asked for is unanswered, the state stays
/// as it was. It also stays when the answers say that the shown album is gone
/// and the reader has an `onMissing` to close the page.
@MainActor
@Observable
public final class AlbumPageReader {
    private enum PageRead: Hashable {
        case page
    }
    /// The four reads, in the order their failures show.
    private enum Read: CaseIterable {
        case head
        case choices
        case release
        case trackList
    }

    /// What the page shows, once all four reads answered it; `nil` before.
    /// While the album is missing it is `nil`, except that a reader with
    /// `onMissing` keeps the page it showed. Another release of the album
    /// keeps the last page until the new one is read.
    public private(set) var state = LibraryProjectionState<AlbumPageValue>()

    /// Whether the shown album is gone: a delete that the page asked for took
    /// it, or the reads' answers say so, which a reader with `onMissing` does
    /// not show in `state`.
    public var isMissing: Bool {
        if deleteTookAlbum {
            true
        }
        else if case .some(.none) = answeredPage() {
            true
        }
        else {
            false
        }
    }

    /// Whether the detail has a page or an error to draw.
    public var hasContent: Bool { state.value != nil || state.error != nil }

    @ObservationIgnored
    private let library: Library
    @ObservationIgnored
    private var request: BridgeAlbumDetailRequest?
    @ObservationIgnored
    private var onFirstAnswer:
        ((BridgeAlbumDetailRequest, AlbumPageReader?) -> Void)?
    @ObservationIgnored
    private let onMissing: ((String) -> Void)?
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
    private let failures = ReadFailures<Read>(logger: logger)
    /// The deletes that the page asked for. The page's state is one value
    /// worked out from all four answers, so the reader shows it as one read.
    @ObservationIgnored
    private let deletes = PageDeletes<PageRead>()
    /// Whether a delete that the page asked for took the shown album from the
    /// library, from that delete until the reader shows an album again.
    @ObservationIgnored
    private var deleteTookAlbum = false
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

    /// `onFirstAnswer` runs on the first page, error, or missing page.
    /// `onMissing` runs with the album's id when the answers say that the
    /// album of a shown page is gone, so that its caller closes the page.
    public init(
        library: Library,
        onFirstAnswer: ((BridgeAlbumDetailRequest, AlbumPageReader?) -> Void)? =
            nil,
        onMissing: ((String) -> Void)? = nil
    ) {
        self.library = library
        self.onFirstAnswer = onFirstAnswer
        self.onMissing = onMissing
    }

    /// Show the album and release `request` names, opening the reads on first
    /// use. Another album or release moves each read in place.
    public func show(_ request: BridgeAlbumDetailRequest) {
        guard self.request != request || headReader?.id == nil else { return }
        deleteTookAlbum = false
        // An assignment tells the page's view to draw again, so an empty
        // state, such as the one before the first show, stays.
        if self.request?.albumId != request.albumId,
            state.value != nil || state.delivered || state.error != nil
        {
            state = LibraryProjectionState()
        }
        // The head read moves only to another album, so another release of
        // this one keeps the head's failure.
        if headReader?.id != request.albumId { failures.answered(.head) }
        failures.answered(.choices)
        failures.answered(.release)
        failures.answered(.trackList)
        self.request = request
        headReader =
            headReader
            ?? reader(of: .head, open: library.albumPageReads.albumHead) {
                $0.head = $1
            }
        choicesReader =
            choicesReader
            ?? reader(
                of: .choices,
                open: library.albumPageReads.albumReleaseChoices
            ) {
                $0.choices = $1
            }
        releaseReader =
            releaseReader
            ?? reader(of: .release, open: library.albumPageReads.albumRelease) {
                $0.release = $1
            }
        trackListReader =
            trackListReader
            ?? reader(
                of: .trackList,
                open: library.albumPageReads.albumTrackList
            ) {
                $0.trackList = $1
            }
        headReader?.show(request.albumId)
        choicesReader?.show(request)
        releaseReader?.show(request)
        trackListReader?.show(request)
        refresh()
    }

    /// Read the page again on fresh reads, after one failed.
    public func retry() {
        Read.allCases.forEach(failures.answered)
        headReader?.retry()
        choicesReader?.retry()
        releaseReader?.retry()
        trackListReader?.retry()
        refresh()
    }

    /// Runs `write`, which deletes the album or the release that the page
    /// shows, and answers whether the album went with it. A delete that
    /// succeeds ends the reads and calls `closePage`, which closes the page if
    /// it is still open. One that fails throws, and the page shows what the
    /// reads answered once no delete is unanswered.
    public func delete(
        _ write: @Sendable () async throws -> Bool,
        closingPage closePage: () -> Void
    ) async throws {
        try await deletes.delete(write) { tookAlbum in
            deleteTookAlbum = tookAlbum
            close()
            closePage()
        }
    }

    /// Ends the live reads. The last answer can still draw a closing detail.
    public func close() {
        onFirstAnswer = nil
        suspend()
        request = nil
    }

    /// Stops the subscriptions while the detail is out of view. The reader
    /// still shows its last answer until the new subscriptions answer.
    public func suspend() {
        headReader?.close()
        choicesReader?.close()
        releaseReader?.close()
        trackListReader?.close()
        head = nil
        choices = nil
        release = nil
        trackList = nil
    }

    /// The reader of the page's read `read`, which `open` opens. `keep`
    /// stores each value that the read answers.
    private func reader<Value: Sendable, Id: Hashable & Sendable>(
        of read: Read,
        open: @escaping () -> KeyedDetailQuery<Value, Id>,
        keep:
            @escaping @MainActor (
                AlbumPageReader, KeyedDetailDelivery<Value, Id>
            ) -> Void
    ) -> KeyedDetailReader<Value, Id> {
        KeyedDetailReader(
            open: open,
            onValue: { [weak self] id, value in
                guard let self else { return }
                keep(self, KeyedDetailDelivery(id: id, value: value))
                failures.answered(read)
                refresh()
            },
            onError: { [weak self] _, error in self?.fail(error, in: read) }
        )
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

    /// Show what the four answers and the failures say, which waits while a
    /// delete is unanswered.
    private func refresh() {
        deletes.show(.page) { [weak self] in self?.settle() }
    }

    /// Work out the state from the four answers and the failures. A state
    /// equal to the one the page shows, as reads opened again answer after a
    /// cover closes, leaves the page as it is.
    private func settle() {
        let answered = answeredPage()
        if let onMissing, let request, state.value != nil,
            case .some(.none) = answered
        {
            onMissing(request.albumId)
        }
        else if let next = LibraryProjectionState.settled(
            failure: failures.first,
            answered: answered
        ) {
            if next != state { state = next }
            if let onFirstAnswer, let request {
                self.onFirstAnswer = nil
                onFirstAnswer(request, hasContent ? self : nil)
            }
        }
    }

    private func fail(_ error: any Error, in read: Read) {
        failures.fail(error, in: read)
        refresh()
    }
}
