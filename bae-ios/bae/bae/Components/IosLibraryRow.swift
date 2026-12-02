import BaeKit
import SwiftUI

/// What leads an `IosLibraryRow`'s text.
enum IosLibraryRowArt {
    /// A cover, or the missing-art tile while there is none.
    case cover(ImageContent?)
    /// A person's or an artist's round picture.
    case picture(ImageContent?)
    /// A playlist's picture: one cover, or four in a grid.
    case playlist(BridgePlaylistCover)
    /// No art: the text starts at the row's inset.
    case none
}

/// One row of a plain library list, such as the artist and composer lists
/// and the artist, composer and work pages' rows: its art, its `title` over
/// its `subtitle`, and its `trailing` words. `part` sets the row in from its
/// work's row, as a movement under its work. A hairline runs above the row
/// from its text unless it is `first` in its run. A tap runs `action`; a row
/// with no `action` opens nothing. A track's row is `IosTrackRow`.
struct IosLibraryRow: View {
    private let title: String
    private let subtitle: String?
    private let trailing: String?
    private let art: IosLibraryRowArt
    private let isPart: Bool
    private let isAccent: Bool
    private let isFirst: Bool
    private let action: (() -> Void)?

    init(
        title: String,
        subtitle: String? = nil,
        trailing: String? = nil,
        art: IosLibraryRowArt,
        part: Bool = false,
        accent: Bool = false,
        first: Bool,
        action: (() -> Void)?
    ) {
        self.title = title
        self.subtitle = subtitle
        self.trailing = trailing
        self.art = art
        self.isPart = part
        self.isAccent = accent
        self.isFirst = first
        self.action = action
    }

    var body: some View {
        Group {
            if let action {
                Button(action: action) { content }
                    .buttonStyle(IosLibraryRowPressStyle())
            }
            else {
                content.accessibilityElement(children: .combine)
            }
        }
        .background(Theme.background)
        .overlay(alignment: .top) {
            Rectangle()
                .fill(Theme.hairline)
                .frame(height: ThemeSpace.hairline)
                .padding(.leading, textStart)
                .opacity(isFirst ? 0 : 1)
                .accessibilityHidden(true)
        }
    }

    private var content: some View {
        HStack(spacing: ThemeSpace.group) {
            artView
            VStack(alignment: .leading, spacing: 0) {
                Text(verbatim: title)
                    .themeText(.body)
                    .foregroundStyle(isAccent ? Theme.accent : Theme.textPrimary)
                if let subtitle {
                    Text(verbatim: subtitle)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
            }
            .lineLimit(1)
            .padding(.vertical, hasArt ? 0 : ThemeSpace.compact)
            .frame(maxWidth: .infinity, alignment: .leading)
            if let trailing {
                Text(verbatim: trailing)
                    .themeText(.detail)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .padding(.vertical, ThemeSpace.compact)
        .padding(.leading, isPart ? ThemeSpace.page : ThemeSpace.edge)
        .padding(.trailing, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .contentShape(.rect)
    }

    @ViewBuilder
    private var artView: some View {
        switch art {
        case .cover(let cover):
            Artwork(cover)
                .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
        case .picture(let picture):
            Artwork(picture, round: true)
                .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
        case .playlist(let cover):
            PlaylistPicture(cover, cornerRadius: ThemeRadius.artwork)
                .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
        case .none:
            EmptyView()
        }
    }

    private var hasArt: Bool {
        if case .none = art { return false }
        return true
    }

    /// Where the row's text starts, where the hairline above it starts.
    private var textStart: CGFloat {
        var start = isPart ? ThemeSpace.page : ThemeSpace.edge
        if hasArt { start += ThemeSize.rowArtwork + ThemeSpace.group }
        return start
    }
}

/// A row's press: the pressed fill under the whole row while a finger is on
/// it.
private struct IosLibraryRowPressStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .background(configuration.isPressed ? Theme.pressed : .clear)
    }
}
