import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// What leads an `IosLibraryRow`'s text.
public enum IosLibraryRowArt {
    /// A cover, or the missing-art tile while there is none.
    case cover(ImageContent?)
    /// A person's or an artist's round picture.
    case picture(ImageContent?)
    /// A playlist's picture: one cover, or four in a grid.
    case playlist(BridgePlaylistCover)
    /// No art: the text starts at the row's inset.
    case none
}

extension IosLibraryRowArt {
    /// Whether there is no art.
    var isNone: Bool {
        if case .none = self { return true }
        return false
    }

    /// The art in a square of `side` points, in its shape: nothing for `none`.
    @MainActor
    @ViewBuilder
    func drawn(side: CGFloat) -> some View {
        switch self {
        case .cover(let cover):
            Artwork(cover)
                .frame(width: side, height: side)
        case .picture(let picture):
            Artwork(picture, round: true)
                .frame(width: side, height: side)
        case .playlist(let cover):
            PlaylistPicture(cover, cornerRadius: ThemeRadius.artwork)
                .frame(width: side, height: side)
        case .none:
            EmptyView()
        }
    }
}

/// One row of a plain library list, such as the artist and composer lists
/// and the artist, composer and work pages' rows: its art, its `title` over
/// its `subtitle`, and its `trailing` words. A row with art keeps its height
/// with no `subtitle`, its title centred, and a row without art is then
/// shorter. `part` sets the row in from its
/// work's row, as a movement under its work. No line divides the rows. A tap runs `action`; a row
/// with no `action` opens nothing, and its words are plain texts.
/// `notInLibrary` is for an album or work that a person's page lists and the
/// library lacks: its art and words are dimmed, and VoiceOver reads them as
/// one, followed by *Not in your library*. A track's row is `IosTrackRow`.
public struct IosLibraryRow: View {
    @CountsBody(IosLibraryRow.self)
    private var countsBody

    @Environment(\.dynamicTypeSize)
    private var dynamicTypeSize
    @Environment(\.pixelLength)
    private var pixelLength

    private let title: String
    private let subtitle: String?
    private let trailing: String?
    private let art: IosLibraryRowArt
    private let isPart: Bool
    private let isAccent: Bool
    private let isNotInLibrary: Bool
    private let action: (() -> Void)?

    public init(
        title: String,
        subtitle: String? = nil,
        trailing: String? = nil,
        art: IosLibraryRowArt,
        part: Bool = false,
        accent: Bool = false,
        notInLibrary: Bool = false,
        action: (() -> Void)?
    ) {
        self.title = title
        self.subtitle = subtitle
        self.trailing = trailing
        self.art = art
        self.isPart = part
        self.isAccent = accent
        self.isNotInLibrary = notInLibrary
        self.action = action
    }

    public var body: some View {
        Group {
            if let action {
                Button(action: action) { content }
                    .buttonStyle(IosLibraryRowPressStyle())
                    // The trailing words' priority orders them within the
                    // row, so the row keeps its own place among its siblings.
                    .accessibilitySortPriority(0)
            }
            else {
                // The sort that reads the trailing words after the subtitle
                // holds within the row's container.
                content.accessibilityElement(children: .contain)
            }
        }
        .saysNotInLibrary(isNotInLibrary, after: [title, subtitle, trailing])
        .countsLayout(countsBody)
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
            .padding(.vertical, textPadding)
            .frame(maxWidth: .infinity, alignment: .leading)
            if let trailing {
                Text(verbatim: trailing)
                    .themeText(.detail)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
                    // The words sit between the title's and the subtitle's
                    // heights, and VoiceOver reads them after both.
                    .accessibilitySortPriority(-1)
            }
        }
        .opacity(isNotInLibrary ? ThemeOpacity.dimmed : 1)
        .padding(.vertical, ThemeSpace.compact)
        .padding(.leading, isPart ? ThemeSpace.page : ThemeSpace.edge)
        .padding(.trailing, ThemeSpace.edge)
        .frame(minHeight: ThemeSize.hitTarget)
        .contentShape(.rect)
    }

    private var artView: some View {
        art.drawn(side: ThemeSize.rowArtwork)
    }

    private var hasArt: Bool { !art.isNone }

    /// The space above and below the text. A row without art pads its text.
    /// A row with art and no `subtitle` puts half of the second line's height
    /// on each side of its title, so that the row keeps its height.
    private var textPadding: CGFloat {
        guard hasArt else { return ThemeSpace.compact }
        guard subtitle == nil else { return 0 }
        return ThemeText.detail.iOSLineBoxHeight(
            at: dynamicTypeSize,
            pixelLength: pixelLength
        ) / 2
    }
}

/// The place of an `IosLibraryRow` with art that its list has not read yet.
/// It draws nothing.
public struct IosLibraryRowPlaceholder: View {
    @CountsBody(IosLibraryRowPlaceholder.self)
    private var countsBody

    @Environment(\.dynamicTypeSize)
    private var dynamicTypeSize
    @Environment(\.pixelLength)
    private var pixelLength

    public init() {}

    public var body: some View {
        // The row is as tall as its art or its two lines, the taller, in its
        // padding.
        let lines = [ThemeText.body, .detail]
            .map {
                $0.iOSLineBoxHeight(at: dynamicTypeSize, pixelLength: pixelLength)
            }
        Color.clear
            .frame(
                height: max(ThemeSize.rowArtwork, lines.reduce(0, +))
                    + 2 * ThemeSpace.compact
            )
            .countsLayout(countsBody)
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
