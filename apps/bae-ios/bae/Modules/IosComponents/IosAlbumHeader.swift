import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The releases of an album, and the one its page shows.
public struct IosReleasePicker {
    /// Each release's name, in the order the menu lists them.
    let names: [String]
    /// The place of the shown release among `names`.
    let shown: Int
    /// Runs with the place of the release the person chose.
    let pick: (Int) -> Void

    public init(
        names: [String],
        shown: Int,
        pick: @escaping (Int) -> Void
    ) {
        self.names = names
        self.shown = shown
        self.pick = pick
    }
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
/// the page's actions stood. The page of an album the library lacks has
/// `IosAlbumNotInLibrary` for its actions.
public struct IosAlbumHeader<Actions: View>: View {
    @CountsBody(IosAlbumHeader.self)
    private var countsBody

    private let title: String
    private let artist: String
    private let year: String?
    private let rating: BridgeAlbumRating
    private let cover: ImageContent?
    private let releases: IosReleasePicker?
    private let onCover: (@MainActor () -> Void)?
    private let unplayable: (@MainActor () -> Void)?
    private let actions: Actions

    /// The rating mark's size, as the board draws it.
    private static var markSize: CGFloat { 13 }

    public init(
        title: String,
        artist: String,
        year: String?,
        rating: BridgeAlbumRating,
        cover: ImageContent?,
        releases: IosReleasePicker? = nil,
        onCover: (@MainActor () -> Void)? = nil,
        unplayable: (@MainActor () -> Void)? = nil,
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

    public var body: some View {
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
        .countsLayout(countsBody)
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
                .lineLimit(1)
            if let year {
                // An album whose catalog lists no artist shows its year alone.
                Text(verbatim: artist.isEmpty ? year : FactList.separator + year)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                    .fixedSize()
            }
            ratingMark
                .fixedSize()
        }
    }

    private func releaseButton(_ releases: IosReleasePicker) -> some View {
        IosPullDownButton(Text(verbatim: releases.names[releases.shown]), tinted: true) {
            Picker(
                selection: Binding(get: { releases.shown }, set: { releases.pick($0) }),
                label: Text("Release")
            ) {
                ForEach(releases.names.indices, id: \.self) { index in
                    Text(verbatim: releases.names[index]).tag(index)
                }
            }
            .pickerStyle(.inline)
        }
    }

    /// Not on this device, and the button that says where it is.
    private func notOnThisDevice(_ show: @escaping @MainActor () -> Void) -> some View {
        HStack(spacing: ThemeSpace.related) {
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

/// The head of the page of an album the library lacks: its cover, title,
/// artist and year, with no rating and no release to pick.
extension IosAlbumHeader where Actions == IosAlbumNotInLibrary {
    public init(
        notInLibraryTitle title: String,
        artist: String,
        year: String?,
        cover: ImageContent?,
        onViewInLibrary: (() -> Void)?
    ) {
        self.init(
            title: title,
            artist: artist,
            year: year,
            rating: .hidden,
            cover: cover
        ) {
            IosAlbumNotInLibrary(onViewInLibrary: onViewInLibrary)
        }
    }
}

/// Where Play would be on the page of an album the library lacks: Not in your
/// library, or once the library holds the album, View in library, which runs
/// `onViewInLibrary`.
public struct IosAlbumNotInLibrary: View {
    @CountsBody(IosAlbumNotInLibrary.self)
    private var countsBody

    let onViewInLibrary: (() -> Void)?

    public var body: some View {
        Group {
            if let onViewInLibrary {
                IosButton(
                    Text(verbatim: .viewInLibrary),
                    kind: .plain,
                    action: onViewInLibrary
                )
            }
            else {
                Text.notInLibrary
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .countsLayout(countsBody)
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
