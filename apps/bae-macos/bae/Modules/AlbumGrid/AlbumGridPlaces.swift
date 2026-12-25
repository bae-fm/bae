import BaeKit
import BaeKitServices
import BaeKitStore
import Observation
import SwiftUI

/// What the grid asks core to place: an album's card, in the group of the
/// artist `sectionId` when the grid groups by artist, else its first card,
/// under a list's sort and grouping.
struct AlbumPlaceRequest: Hashable {
    let albumId: String
    let sectionId: String?
    let sortCriteria: [BridgeSortCriterion]
    let groupByArtist: Bool
}

extension BridgeAlbumGridPlaced {
    /// What core's answer says of where a card stands: nil before it answers,
    /// and an answer of nil when it places no such card.
    init(answer: BridgeAlbumPlace??) {
        self =
            switch answer {
            case nil: .unanswered
            case .some(nil): .gone
            case .some(let found?): .at(found.position)
            }
    }
}

/// Where core places album cards in the grid, each read live under the
/// request that names the card and the list's order: each write that moves a
/// card moves its place.
@MainActor
@Observable
final class AlbumGridPlaces {
    /// Core's last answer for each request a follow reads and core has
    /// answered. The place is nil when core places no such card.
    private(set) var answers: [AlbumPlaceRequest: BridgeAlbumPlace?] = [:]
    /// The answer core gave last, which stands after its request's follows
    /// end, for the next request of the same album until core answers that.
    private(set) var latest:
        (request: AlbumPlaceRequest, place: BridgeAlbumPlace?)?
    /// The requests a follow reads whose read failed last.
    private var failures: Set<AlbumPlaceRequest> = []
    /// How many follows read each request.
    @ObservationIgnored
    private var follows: [AlbumPlaceRequest: Int] = [:]
    /// Core's reads, which this and the grid's other places share.
    @ObservationIgnored
    private let reads: AlbumPlaceReads

    init(reads: AlbumPlaceReads) {
        self.reads = reads
    }

    /// Core's answer for `request`: nil before it answers, and an answer of
    /// nil when core places no such card.
    func answer(_ request: AlbumPlaceRequest) -> BridgeAlbumPlace?? {
        answers[request]
    }

    /// Whether core's read of `request` failed, with no answer since.
    func failed(_ request: AlbumPlaceRequest) -> Bool {
        failures.contains(request)
    }

    /// What core says of where the card of `request` stands.
    func placed(_ request: AlbumPlaceRequest) -> BridgeAlbumGridPlaced {
        failed(request)
            ? .unread : BridgeAlbumGridPlaced(answer: answer(request))
    }

    /// Core's answer for `request`, or until it answers, its latest answer
    /// when that was for the same album under the same order, such as for the
    /// card in another group of the album the person opens next.
    func place(_ request: AlbumPlaceRequest) -> BridgeAlbumPlace?? {
        if let answer = answers[request] {
            return answer
        }
        guard let latest, latest.request.albumId == request.albumId,
            latest.request.sortCriteria == request.sortCriteria,
            latest.request.groupByArtist == request.groupByArtist
        else { return nil }
        return .some(latest.place)
    }

    /// Follow where core places `request`'s card until the calling task is
    /// cancelled, handing `onPlace` each place. The request's answer goes
    /// with its last follow.
    func follow(
        _ request: AlbumPlaceRequest,
        in library: Library,
        onPlace: @escaping @MainActor (BridgeAlbumPlace?) -> Void = { _ in },
        showError: @escaping @MainActor (any Error) -> Void
    ) async {
        follows[request, default: 0] += 1
        await reads.follow(
            request,
            in: library,
            onPlace: { [weak self] place in
                self?.take(place, for: request)
                onPlace(place)
            },
            showError: { [weak self] error in
                self?.failures.insert(request)
                showError(error)
            }
        )
        follows[request] = follows[request].flatMap { $0 > 1 ? $0 - 1 : nil }
        if follows[request] == nil {
            answers[request] = nil
            forgetFailure(request)
        }
    }

    /// Forget the answer core gave last: no album is open. A request that a
    /// follow still reads, such as that of a closing detail's card, keeps its
    /// answer.
    func forgetLatest() {
        latest = nil
    }

    private func take(
        _ place: BridgeAlbumPlace?,
        for request: AlbumPlaceRequest
    ) {
        // A follow that starts on a read another one has takes its last
        // answer again, which draws nothing again.
        if answers[request] != .some(place) {
            answers[request] = .some(place)
        }
        if latest?.request != request || latest?.place != place {
            latest = (request, place)
        }
        forgetFailure(request)
    }

    /// Removing a failure the set lacks would still tell the grid that the
    /// set changed, and draw it again.
    private func forgetFailure(_ request: AlbumPlaceRequest) {
        if failures.contains(request) {
            failures.remove(request)
        }
    }
}

/// Core's live reads of where it places album cards: one read for each
/// request, however many follows read it, so that every follow of a request
/// takes each of core's answers in the same call. Two reads of one request
/// would each answer in a delivery of its own, and the grid would draw
/// again for each.
@MainActor
final class AlbumPlaceReads {
    /// One live read and the follows that read it.
    @MainActor
    private final class Read {
        var subscription: ScreenSubscription<PulledValues<BridgeAlbumPlace?>>?
        /// What core's read last gave, a place or why it failed: nil
        /// before it gives either.
        var last: Result<BridgeAlbumPlace?, any Error>?
        var follows: [Int: Follow] = [:]

        /// Keeps `result` and hands it to every follow.
        func give(_ result: Result<BridgeAlbumPlace?, any Error>) {
            last = result
            for follow in follows.values {
                follow.take(result)
            }
        }
    }

    /// What one follow hands each answer and each failure to.
    private struct Follow {
        let onPlace: @MainActor (BridgeAlbumPlace?) -> Void
        let showError: @MainActor (any Error) -> Void

        @MainActor
        func take(_ result: Result<BridgeAlbumPlace?, any Error>) {
            switch result {
            case .success(let place): onPlace(place)
            case .failure(let error): showError(error)
            }
        }
    }

    private var reads: [AlbumPlaceRequest: Read] = [:]
    private var nextFollow = 0

    /// Follow where core places `request`'s card until the calling task is
    /// cancelled, handing `onPlace` each place and `showError` each failure,
    /// starting with the last of either when another follow already reads
    /// `request`.
    func follow(
        _ request: AlbumPlaceRequest,
        in library: Library,
        onPlace: @escaping @MainActor (BridgeAlbumPlace?) -> Void,
        showError: @escaping @MainActor (any Error) -> Void
    ) async {
        let id = nextFollow
        nextFollow += 1
        let read = reads[request] ?? start(request, in: library)
        let follow = Follow(onPlace: onPlace, showError: showError)
        read.follows[id] = follow
        if let last = read.last {
            follow.take(last)
        }
        await Task.untilCancelled()
        read.follows[id] = nil
        if read.follows.isEmpty {
            read.subscription?.stop()
            reads[request] = nil
        }
    }

    private func start(
        _ request: AlbumPlaceRequest,
        in library: Library
    ) -> Read {
        let read = Read()
        reads[request] = read
        read.subscription = ScreenSubscription(
            library.albumPlaceReads(
                request.sortCriteria,
                request.albumId,
                request.groupByArtist,
                request.sectionId
            ),
            onValue: { [weak read] place in
                read?.give(.success(place))
            },
            onError: { [weak read] error in
                read?.give(.failure(error))
            }
        )
        return read
    }
}
