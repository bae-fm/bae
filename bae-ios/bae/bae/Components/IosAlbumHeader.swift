import BaeKit
import SwiftUI

/// The album page's head: the cover beside a column as tall as it, of the
/// title, the artist, the year, the edition and copy lines, and the page's
/// actions, such as Play, at the column's foot. `unplayable`: only another
/// device holds the files, so Not on this device stands where the actions
/// stood.
struct IosAlbumHeader<Actions: View>: View {
    private let title: String
    private let artist: String
    private let year: String?
    private let edition: String
    private let copy: String
    private let cover: ImageContent?
    private let isUnplayable: Bool
    private let actions: Actions

    /// The cover's side, as the board draws it.
    private static var coverSide: CGFloat { 150 }

    init(
        title: String,
        artist: String,
        year: String?,
        edition: String,
        copy: String,
        cover: ImageContent?,
        unplayable: Bool,
        @ViewBuilder actions: () -> Actions
    ) {
        self.title = title
        self.artist = artist
        self.year = year
        self.edition = edition
        self.copy = copy
        self.cover = cover
        self.isUnplayable = unplayable
        self.actions = actions()
    }

    var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.edge) {
            Artwork(cover, cornerRadius: ThemeRadius.cover)
                .frame(width: Self.coverSide, height: Self.coverSide)
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .themeText(.title)
                    .foregroundStyle(Theme.textPrimary)
                    .accessibilityAddTraits(.isHeader)
                Text(verbatim: artist)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                if let year {
                    fact(year, color: Theme.textSecondary)
                }
                if !edition.isEmpty {
                    fact(edition, color: Theme.textTertiary)
                        .padding(.top, ThemeSpace.line)
                }
                if !copy.isEmpty {
                    fact(copy, color: Theme.textTertiary)
                }
                Spacer(minLength: ThemeSpace.compact)
                if isUnplayable {
                    Text("Not on this device")
                        .themeText(.body)
                        .foregroundStyle(Theme.textSecondary)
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

    private func fact(_ text: String, color: Color) -> some View {
        Text(verbatim: text)
            .themeText(.detail)
            .lineLimit(1)
            .foregroundStyle(color)
    }
}
