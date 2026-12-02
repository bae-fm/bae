import BaeKit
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

/// Where core places album cards in the grid, each read live under the
/// request that names the card and the list's order: each write that moves a
/// card moves its place.
@MainActor
@Observable
final class AlbumGridPlaces {
    /// Core's last answer for each request a follow reads and core has
    /// answered. The place is nil when core places no such card.
    private(set) var answers: [AlbumPlaceRequest: BridgeAlbumPlace?] = [:]
    /// How many follows read each request.
    @ObservationIgnored
    private var follows: [AlbumPlaceRequest: Int] = [:]
    /// Whether an album's first place, when the places of no earlier request
    /// show that album, comes through `firstChange`.
    @ObservationIgnored
    private let animatesFirstPlace: Bool
    /// Runs the change that takes an album's first place as an animated
    /// change of the grid's rows.
    @ObservationIgnored
    var firstChange: ((() -> Void) -> Void)?

    init(animatesFirstPlace: Bool = false) {
        self.animatesFirstPlace = animatesFirstPlace
    }

    /// Core's answer for `request`: nil before it answers, and an answer of
    /// nil when core places no such card.
    func answer(_ request: AlbumPlaceRequest) -> BridgeAlbumPlace?? {
        answers[request]
    }

    /// Core's answer for `request`, or until it answers, the answer of an
    /// earlier request for the same album under the same order, such as the
    /// card in another group of the album the person opens next.
    func place(_ request: AlbumPlaceRequest) -> BridgeAlbumPlace?? {
        if let answer = answers[request] {
            return answer
        }
        return
            answers.first {
                $0.key.albumId == request.albumId
                    && $0.key.sortCriteria == request.sortCriteria
                    && $0.key.groupByArtist == request.groupByArtist
            }
            .map(\.value)
    }

    /// Follow where core places `request`'s card until the calling task is
    /// cancelled, handing `onPlace` each place. Each answer drops the
    /// answers of requests that no follow reads any more.
    func follow(
        _ request: AlbumPlaceRequest,
        in library: Library,
        onPlace: @escaping @MainActor (BridgeAlbumPlace?) -> Void = { _ in },
        showError: @escaping @MainActor (any Error) -> Void
    ) async {
        follows[request, default: 0] += 1
        let pulls = ScreenSubscription(
            library.albumPlaceReads(
                request.sortCriteria,
                request.albumId,
                request.groupByArtist,
                request.sectionId
            ),
            onValue: { [weak self] place in
                self?.take(place, for: request)
                onPlace(place)
            },
            onError: { error in showError(error) }
        )
        await Task.untilCancelled()
        pulls.stop()
        follows[request] = follows[request].flatMap { $0 > 1 ? $0 - 1 : nil }
    }

    /// Forget every place: no album is open.
    func clear() {
        answers = [:]
    }

    private func take(
        _ place: BridgeAlbumPlace?,
        for request: AlbumPlaceRequest
    ) {
        let shown = answers.keys.contains { $0.albumId == request.albumId }
        var next = answers.filter { follows[$0.key] != nil }
        next[request] = .some(place)
        if animatesFirstPlace, !shown, let firstChange {
            firstChange { answers = next }
        }
        else {
            answers = next
        }
    }
}
