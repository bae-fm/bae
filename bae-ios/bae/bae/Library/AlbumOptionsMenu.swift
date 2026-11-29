import BaeKit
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
/// view: Shuffle, Play next and Add to queue while the release plays here;
/// then Rate under Stars, who hearted the album and Add heart or Remove
/// heart under Heart, and nothing under None; Pin or Unpin while core lists
/// that storage action and no unpin runs (`unpinning`); Set as primary
/// release while the release can become the primary; then Delete album….
struct AlbumOptionsMenu: View {
    let detail: BridgeAlbumDetail
    /// The person's rating as the page shows it.
    let rating: BridgeAlbumRating
    let unpinning: Bool
    let actions: AlbumMenuActions

    @Environment(Playback.self)
    private var playback
    @Environment(Queue.self)
    private var queue

    var body: some View {
        let shown = detail.shownRelease
        Menu {
            if shown.offersPlayback {
                Section {
                    Button("Shuffle") { playback.playRelease(shown.id, nil, true) }
                    Button("Play next") { queue.addNext(shown.tracks.map(\.id)) }
                    Button("Add to queue") { queue.addToQueue(shown.tracks.map(\.id)) }
                }
            }
            Section {
                ratingItem
                if shown.storageActions.contains(.pin) {
                    Button("Pin", action: actions.pin)
                }
                if shown.storageActions.contains(.unpin), !unpinning {
                    Button("Unpin", action: actions.unpin)
                }
                if detail.shownReleaseCanBecomePrimary {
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
        } label: {
            Image(systemName: "ellipsis")
                .themeIcon(.medium)
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                .contentShape(Rectangle())
        }
        .foregroundStyle(Theme.accent)
        .accessibilityLabel(Text("Album options"))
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
