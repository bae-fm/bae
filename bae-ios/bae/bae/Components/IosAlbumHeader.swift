import BaeKit
import SwiftUI

/// The album page's head: the cover beside a column as tall as it, of the
/// title, the artist, the year and the person's rating as the library's
/// system shows it (`rating`), the edition and copy lines, and the page's
/// actions, such as Play, at the column's foot. `onCover`: the cover opens
/// the release's images. `unplayable`: only another device holds the files,
/// so Not on this device and the button that says where it is, which runs
/// `unplayable`, stand where the actions stood.
struct IosAlbumHeader<Actions: View>: View {
    private let title: String
    private let artist: String
    private let year: String?
    private let edition: String
    private let copy: String
    private let rating: BridgeAlbumRating
    private let cover: ImageContent?
    private let onCover: (() -> Void)?
    private let unplayable: (() -> Void)?
    private let actions: Actions

    /// The cover's side, as the board draws it.
    private static var coverSide: CGFloat { 150 }
    /// The rating mark's size, as the board draws it.
    private static var markSize: CGFloat { 13 }

    init(
        title: String,
        artist: String,
        year: String?,
        edition: String,
        copy: String,
        rating: BridgeAlbumRating,
        cover: ImageContent?,
        onCover: (() -> Void)? = nil,
        unplayable: (() -> Void)? = nil,
        @ViewBuilder actions: () -> Actions
    ) {
        self.title = title
        self.artist = artist
        self.year = year
        self.edition = edition
        self.copy = copy
        self.rating = rating
        self.cover = cover
        self.onCover = onCover
        self.unplayable = unplayable
        self.actions = actions()
    }

    var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.edge) {
            coverView
                .frame(width: Self.coverSide, height: Self.coverSide)
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .themeText(.title)
                    .foregroundStyle(Theme.textPrimary)
                    .accessibilityAddTraits(.isHeader)
                Text(verbatim: artist)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                yearAndRating
                if !edition.isEmpty {
                    fact(edition, color: Theme.textTertiary)
                        .padding(.top, ThemeSpace.line)
                }
                if !copy.isEmpty {
                    fact(copy, color: Theme.textTertiary)
                }
                Spacer(minLength: ThemeSpace.compact)
                if let unplayable {
                    HStack(spacing: 0) {
                        Text("Not on this device")
                            .themeText(.body)
                            .foregroundStyle(Theme.textSecondary)
                            // The button's hit area starts above the words,
                            // which VoiceOver still reads first.
                            .accessibilitySortPriority(1)
                        Button(action: unplayable) {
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
                else {
                    HStack(spacing: ThemeSpace.related) { actions }
                }
            }
            .frame(maxWidth: .infinity, minHeight: Self.coverSide, alignment: .topLeading)
        }
        .padding(.top, ThemeSpace.related)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.section)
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

    /// The year, then the person's stars, or a heart when they hearted the
    /// album; nothing for a library that rates no albums.
    @ViewBuilder
    private var yearAndRating: some View {
        let mark = RatingMark(rating)
        if year != nil || mark != nil {
            HStack(spacing: 0) {
                if let year {
                    fact(year, color: Theme.textSecondary)
                }
                if year != nil, mark != nil {
                    fact(FactList.separator, color: Theme.textSecondary)
                }
                switch mark {
                case .stars(let stars):
                    Stars(rating: stars, size: Self.markSize)
                case .heart:
                    Heart(on: true, size: Self.markSize)
                case nil:
                    EmptyView()
                }
            }
        }
    }

    private func fact(_ text: String, color: Color) -> some View {
        Text(verbatim: text)
            .themeText(.detail)
            .lineLimit(1)
            .foregroundStyle(color)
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
