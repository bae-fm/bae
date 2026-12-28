import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import SwiftUI

/// What the album's menu does to the release in view and to the album.
struct AlbumMenuActions {
    /// Rate the album with these stars, or clear the rating with none.
    let rate: (BridgeStars?) -> Void
    /// Turn the person's heart on the album on or off.
    let heart: (Bool) -> Void
    let pin: () -> Void
    let unpin: () -> Void
    let setPrimary: () -> Void
    let delete: () -> Void
}

/// The album page's More, "Album options" to VoiceOver, for the release in
/// view. It reads the heart the person chose and whether an unpin runs itself,
/// and hands its face what the menu shows, so a read's answer that leaves the menu as it was, such as
/// the storage read's, redraws nothing.
struct IosAlbumMenu: View {
    @CountsBody(IosAlbumMenu.self)
    private var countsBody

    let detail: AlbumPageValue
    /// The album's rating as its read answered it.
    let rating: BridgeAlbumRating
    /// A heart the person chose, which the menu shows in place of the read's
    /// until its write returns.
    let pendingHeart: PendingHeart
    /// The shown release's storage, nil until its read answers.
    let storage: BridgeReleaseStorageBand?
    /// An unpin that runs, which takes Unpin from the menu.
    let pendingUnpin: PendingUnpin
    let actions: AlbumMenuActions

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        IosAlbumMenuFace(
            releaseId: detail.release.id,
            offersPlayback: detail.release.offersPlayback,
            trackIds: detail.tracks.map(\.id),
            canBecomePrimary: detail.choices.shownReleaseCanBecomePrimary,
            rating: pendingHeart.shown(rating),
            storage: storage,
            unpinning: pendingUnpin.isRunning,
            actions: actions
        )
    }
}

/// The album's More as it shows the release and the rating: Shuffle, Play
/// next and Add to queue while the release plays here; then Rate under
/// Stars, who hearted the album and Add heart or Remove heart under Heart,
/// and nothing under None; Pin or Unpin while core lists that storage action
/// and no unpin runs (`unpinning`); Set as primary release while the release
/// can become the primary; then Delete album….
private struct IosAlbumMenuFace: View, Equatable {
    @CountsBody(IosAlbumMenuFace.self)
    private var countsBody

    let releaseId: String
    let offersPlayback: Bool
    /// The release's tracks in playing order, which Play next and Add to
    /// queue add.
    let trackIds: [String]
    let canBecomePrimary: Bool
    /// The album's rating as the album shows it.
    let rating: BridgeAlbumRating
    let storage: BridgeReleaseStorageBand?
    let unpinning: Bool
    let actions: AlbumMenuActions

    @Environment(Playback.self)
    private var playback
    @Environment(Queue.self)
    private var queue

    /// Whether the menu shows what `other` shows. Its actions act on the
    /// release it shows through the page's services, which stay while the
    /// page shows the album, so two menus of the same values act alike.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.releaseId == rhs.releaseId && lhs.offersPlayback == rhs.offersPlayback
            && lhs.trackIds == rhs.trackIds && lhs.canBecomePrimary == rhs.canBecomePrimary
            && lhs.rating == rhs.rating && lhs.storage == rhs.storage
            && lhs.unpinning == rhs.unpinning
    }

    var body: some View {
        let releaseId = releaseId
        let trackIds = trackIds
        IosMoreMenu(label: Text("Album options")) {
            if offersPlayback {
                Section {
                    Button("Shuffle") { playback.playRelease(releaseId, nil, true) }
                    Button("Play next") { queue.addNext(trackIds) }
                    Button("Add to queue") { queue.addToQueue(trackIds) }
                }
            }
            Section {
                ratingItem
                if storage?.storageActions.contains(.pin) == true {
                    Button("Pin", action: actions.pin)
                }
                if storage?.storageActions.contains(.unpin) == true, !unpinning {
                    Button("Unpin", action: actions.unpin)
                }
                if canBecomePrimary {
                    Button("Set as primary release", action: actions.setPrimary)
                }
            } header: {
                if case .heart(_, let hearters?) = rating {
                    Text(verbatim: hearters.text)
                }
            }
            Section {
                Button("Delete album…", role: .destructive, action: actions.delete)
            }
        }
        .countsLayout(countsBody)
    }

    /// Rate under Stars, Add heart or Remove heart under Heart, and nothing
    /// under None.
    @ViewBuilder
    private var ratingItem: some View {
        switch rating {
        case .hidden:
            EmptyView()
        case .stars(let mine, let raters):
            Menu("Rate") {
                Section {
                    Picker(
                        "Rate",
                        selection: Binding(
                            get: { mine },
                            set: { actions.rate($0) }
                        )
                    ) {
                        ForEach(BridgeStars.allCases.reversed(), id: \.self) { stars in
                            Text(verbatim: Self.starsText(stars))
                                .accessibilityLabel(Text("\(stars.number) of 5 stars"))
                                .tag(BridgeStars?.some(stars))
                        }
                    }
                    .pickerStyle(.inline)
                } header: {
                    if let raters {
                        Text(verbatim: raters.text)
                    }
                }
                Section {
                    Button("Clear rating") { actions.rate(nil) }
                        .disabled(mine == nil)
                }
            }
        case .heart(let hearted, _):
            if hearted {
                Button("Remove heart") { actions.heart(false) }
            }
            else {
                Button("Add heart") { actions.heart(true) }
            }
        }
    }

    /// `stars` as a menu row draws them: that many filled stars, then the
    /// rest of five as outlines. A menu row draws words only, so the stars
    /// are characters.
    private static func starsText(_ stars: BridgeStars) -> String {
        String(repeating: "★", count: stars.number)
            + String(repeating: "☆", count: 5 - stars.number)
    }
}
