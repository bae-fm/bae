import BaeKit
import SwiftUI

/// The stacked, centred head of a page about one thing, so its buttons never
/// move with the title's length: the `picture` in its 240-point square, the
/// `title`, the `byline` under it, and `actions` across the page.
struct IosPageHead<Picture: View, Byline: View, Actions: View>: View {
    private let title: String
    private let picture: Picture
    private let byline: Byline
    private let actions: Actions

    /// The picture's side, as the boards draw it.
    private static var pictureSide: CGFloat { 240 }

    init(
        title: String,
        @ViewBuilder picture: () -> Picture,
        @ViewBuilder byline: () -> Byline,
        @ViewBuilder actions: () -> Actions
    ) {
        self.title = title
        self.picture = picture()
        self.byline = byline()
        self.actions = actions()
    }

    var body: some View {
        VStack(spacing: ThemeSpace.inline) {
            picture
                .frame(width: Self.pictureSide, height: Self.pictureSide)
                .padding(.bottom, ThemeSpace.group)
            Text(verbatim: title)
                .themeText(.title)
                .foregroundStyle(Theme.textPrimary)
                .multilineTextAlignment(.center)
                .accessibilityAddTraits(.isHeader)
            byline
            VStack(spacing: 0) {
                actions
            }
            .frame(maxWidth: .infinity)
            .padding(.top, ThemeSpace.group)
        }
        .frame(maxWidth: .infinity)
        .padding(.top, ThemeSpace.related)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.section)
    }
}

/// The releases of an album, and the one its page shows.
struct IosAlbumReleaseChoice {
    /// Each release's name, in the order the menu lists them.
    let names: [String]
    /// The place of the shown release among `names`.
    let shown: Int
    /// Runs with the place of the release the person chose.
    let pick: (Int) -> Void
}

/// The album page's head, stacked and centred so its buttons never move with
/// the title's length: the cover, which `onCover` opens as the release's
/// images, then the title, then the artist and the year on one line with the
/// person's rating as the library's system shows it (`rating`) after them.
/// An album of several releases (`releases`) shows the release it shows as a
/// pop-up button after the line, which wraps under the line when the line is
/// long. Under them the page's actions, such as Play, span the page.
/// `unplayable`: only another device holds the files, so Not on this device
/// and the button that says where it is, which runs `unplayable`, stand where
/// the page's actions stood.
struct IosAlbumHeader<Actions: View>: View {
    private let title: String
    private let artist: String
    private let year: String?
    private let rating: BridgeAlbumRating
    private let cover: ImageContent?
    private let releases: IosAlbumReleaseChoice?
    private let onCover: (() -> Void)?
    private let unplayable: (() -> Void)?
    private let actions: Actions

    /// The rating mark's size, as the board draws it.
    private static var markSize: CGFloat { 13 }

    init(
        title: String,
        artist: String,
        year: String?,
        rating: BridgeAlbumRating,
        cover: ImageContent?,
        releases: IosAlbumReleaseChoice? = nil,
        onCover: (() -> Void)? = nil,
        unplayable: (() -> Void)? = nil,
        @ViewBuilder actions: () -> Actions
    ) {
        self.title = title
        self.artist = artist
        self.year = year
        self.rating = rating
        self.cover = cover
        self.releases = releases
        self.onCover = onCover
        self.unplayable = unplayable
        self.actions = actions()
    }

    var body: some View {
        IosPageHead(title: title) {
            coverView
        } byline: {
            byline
        } actions: {
            if let unplayable {
                notOnThisDevice(unplayable)
            }
            else {
                actions
            }
        }
    }

    /// The artist, the year and the rating, then the release pop-up after
    /// them, or under them when they leave it no room.
    @ViewBuilder
    private var byline: some View {
        if let releases {
            ViewThatFits(in: .horizontal) {
                HStack(spacing: ThemeSpace.related) {
                    artistLine
                    releaseButton(releases)
                }
                VStack(spacing: ThemeSpace.inline) {
                    artistLine
                    releaseButton(releases)
                }
            }
        }
        else {
            artistLine
        }
    }

    private var artistLine: some View {
        HStack(spacing: 0) {
            Text(verbatim: artist)
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
                .multilineTextAlignment(.center)
            if let year {
                Text(verbatim: FactList.separator + year)
                    .themeText(.body)
                    .foregroundStyle(Theme.textTertiary)
            }
            ratingMark
        }
    }

    private func releaseButton(_ releases: IosAlbumReleaseChoice) -> some View {
        IosPullDownButton(Text(verbatim: releases.names[releases.shown])) {
            Picker(
                selection: Binding(get: { releases.shown }, set: releases.pick),
                label: Text("Release")
            ) {
                ForEach(releases.names.indices, id: \.self) { index in
                    Text(verbatim: releases.names[index]).tag(index)
                }
            }
        }
    }

    /// Not on this device, and the button that says where it is.
    private func notOnThisDevice(_ show: @escaping () -> Void) -> some View {
        HStack(spacing: 0) {
            Text("Not on this device")
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
                // The button's hit area starts above the words,
                // which VoiceOver still reads first.
                .accessibilitySortPriority(1)
            Button(action: show) {
                Image(systemName: "info.circle")
                    .themeIcon(.medium)
                    .frame(
                        minWidth: ThemeSize.hitTarget,
                        minHeight: ThemeSize.hitTarget
                    )
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .foregroundStyle(Theme.accent)
            .accessibilityLabel(Text("Show where it is"))
        }
        .accessibilityElement(children: .contain)
    }

    /// The cover, which opens the release's images when there are any.
    @ViewBuilder
    private var coverView: some View {
        let artwork = Artwork(cover, cornerRadius: ThemeRadius.cover)
        if let onCover {
            Button(action: onCover) { artwork }
                .buttonStyle(.plain)
                .accessibilityLabel(Text(verbatim: title))
        }
        else {
            artwork
        }
    }

    /// The person's stars, or a heart when they hearted the album, after
    /// the artist and the year; nothing for a library that rates no albums.
    @ViewBuilder
    private var ratingMark: some View {
        switch RatingMark(rating) {
        case .stars(let stars):
            Stars(rating: stars, size: Self.markSize)
                .padding(.leading, ThemeSpace.related)
        case .heart:
            Heart(on: true, size: Self.markSize)
                .padding(.leading, ThemeSpace.related)
        case nil:
            EmptyView()
        }
    }
}

/// The mark an album header shows for the person's rating: their stars, or
/// a heart when they hearted the album.
private enum RatingMark {
    case stars(BridgeStars)
    case heart

    /// Nil when the library rates no albums, or the person gave no stars or
    /// no heart.
    init?(_ rating: BridgeAlbumRating) {
        switch rating {
        case .hidden: return nil
        case .stars(let mine, _):
            guard let mine else { return nil }
            self = .stars(mine)
        case .heart(let hearted, _):
            guard hearted else { return nil }
            self = .heart
        }
    }
}
