import BaeKit
import BaeKitViews
import MacComponents
import PictureGallery
import SwiftUI

/// One row of a library list: a cover, a title over a second line, and an
/// optional trailing label. A row with no second line centres its title on
/// the cover. Search's results, the artist and composer lists,
/// and a composer's or work's page all draw it.
///
/// The row is padded 8pt. `bleed` is for a row on a page: the fill reaches
/// 8pt past the layout on each side, so the text lines up with the page's
/// headings. `credit` is the text-only row of a credit or recording, with no
/// cover; the list that draws it adds what a click opens and the track menu.
/// `part` indents a work under its group's heading work.
/// `chip` is a status in the accent after the title (*New*, on a person a
/// credit adds); `chevron` ends the row in › when clicking it picks what it
/// names; `remove` ends it in a ✕ button that removes the row, which then
/// opens nothing. `hover` fills the row, `selected` tints it while its page is open beside
/// the list, `dropping` draws it in the accent while tracks dragged over it
/// would go into it when let go (a playlist in the side pane), and `loading`
/// is the row before it has arrived.
public struct MacLibraryRow: View {
    @CountsBody(MacLibraryRow.self)
    private var countsBody

    /// A ✕ button's removal: the name of what it removes, which the button's
    /// accessibility label reads, and what it does.
    public struct Removal {
        let name: String
        let action: () -> Void

        public init(
            name: String,
            action: @escaping () -> Void
        ) {
            self.name = name
            self.action = action
        }

        var label: String { String(localized: "Remove \(name)") }
    }

    var picture: BridgeImageRef?
    /// A playlist's picture, in place of `picture`.
    var playlistCover: BridgePlaylistCover?
    /// The address of a picture a source shows, in place of `picture`: a
    /// catalog's thumbnail of a person it found.
    var remotePicture: String?
    var title: String?
    var subtitle: String?
    var trailing: String?
    var chip: String?
    var chevron = false
    var remove: Removal?
    var hover = false
    var selected = false
    var dropping = false
    var loading = false
    var bleed = false
    var credit = false
    var part = false

    public init(
        picture: BridgeImageRef? = nil,
        playlistCover: BridgePlaylistCover? = nil,
        remotePicture: String? = nil,
        title: String? = nil,
        subtitle: String? = nil,
        trailing: String? = nil,
        chip: String? = nil,
        chevron: Bool = false,
        remove: Removal? = nil,
        hover: Bool = false,
        selected: Bool = false,
        dropping: Bool = false,
        loading: Bool = false,
        bleed: Bool = false,
        credit: Bool = false,
        part: Bool = false
    ) {
        self.picture = picture
        self.playlistCover = playlistCover
        self.remotePicture = remotePicture
        self.title = title
        self.subtitle = subtitle
        self.trailing = trailing
        self.chip = chip
        self.chevron = chevron
        self.remove = remove
        self.hover = hover
        self.selected = selected
        self.dropping = dropping
        self.loading = loading
        self.bleed = bleed
        self.credit = credit
        self.part = part
    }

    public var body: some View {
        content
            // A credit has no fill to pad: its words start at the row's edge.
            .padding(.horizontal, credit ? 0 : ThemeSpace.related)
            .padding(.vertical, credit ? ThemeSpace.inline : ThemeSpace.related)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(
                RoundedRectangle(cornerRadius: ThemeRadius.control)
                    .fill(fill)
            )
            .overlay {
                RoundedRectangle(cornerRadius: ThemeRadius.control)
                    .strokeBorder(Theme.accent, lineWidth: 2)
                    .opacity(dropping ? 1 : 0)
            }
            .contentShape(RoundedRectangle(cornerRadius: ThemeRadius.control))
            .padding(.leading, -reach.leading)
            .padding(.trailing, -reach.trailing)
            .countsLayout(countsBody)
    }

    private var reach: (leading: CGFloat, trailing: CGFloat) {
        Self.fillReach(bleed: bleed, part: part)
    }

    /// The height of a row with a cover: the cover and the padding above and
    /// below it.
    public static let coveredHeight =
        ThemeSize.rowArtwork + 2 * ThemeSpace.related

    /// How far the fill reaches past the row's layout on each side (negative:
    /// short of it): a bleed row reaches `related` on both, and a part starts
    /// `edge` in from the left. The accessibility box of the row's button
    /// follows the same numbers.
    static func fillReach(bleed: Bool, part: Bool) -> (
        leading: CGFloat, trailing: CGFloat
    ) {
        (
            leading: (bleed ? ThemeSpace.related : 0)
                - (part ? ThemeSpace.edge : 0),
            trailing: bleed ? ThemeSpace.related : 0
        )
    }

    @ViewBuilder
    private var content: some View {
        if credit {
            lines
        }
        else {
            HStack(spacing: ThemeSpace.group) {
                cover
                lines
                Spacer(minLength: ThemeSpace.related)
                if let trailing {
                    Text(trailing)
                        .themeText(.detail)
                        .monospacedDigit()
                        .foregroundStyle(Theme.textSecondary)
                }
                if chevron {
                    Image(systemName: "chevron.forward")
                        .foregroundStyle(Theme.textTertiary)
                }
                if let remove {
                    Button(action: remove.action) {
                        Image(systemName: "xmark")
                            .themeIcon(.badge)
                            .padding(.horizontal, ThemeSpace.inline)
                    }
                    .foregroundStyle(Theme.textSecondary)
                    .buttonStyle(.accentBorderless)
                    .accessibilityLabel(Text(remove.label))
                }
            }
        }
    }

    @ViewBuilder
    private var cover: some View {
        if loading {
            MacPlaceholderLine(
                width: ThemeSize.rowArtwork,
                height: ThemeSize.rowArtwork,
                radius: ThemeRadius.artwork
            )
        }
        else if let playlistCover {
            PlaylistPicture(cover: playlistCover, size: ThemeSize.rowArtwork)
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
        }
        else if let remotePicture {
            RemotePicture(address: remotePicture)
                .frame(
                    width: ThemeSize.rowArtwork,
                    height: ThemeSize.rowArtwork
                )
                .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
        }
        else {
            Artwork(
                imageRef: picture,
                pointSize: ThemeSize.rowArtwork,
                cornerRadius: nil
            )
            .frame(
                width: ThemeSize.rowArtwork,
                height: ThemeSize.rowArtwork
            )
            .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
        }
    }

    @ViewBuilder
    private var lines: some View {
        if loading {
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                MacPlaceholderLine(width: 140, height: 11)
                MacPlaceholderLine(width: 80, height: 10)
            }
        }
        else {
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                HStack(spacing: ThemeSpace.inline) {
                    StableOptionalText(
                        text: title,
                        role: .rowTitle,
                        foreground: .primary,
                        lineLimit: 1
                    )
                    if let chip {
                        StatusChip(verbatim: chip, tone: .accent)
                            .fixedSize()
                    }
                }
                // A credit's empty second line holds its height; a row with
                // a cover and no second line centres its title on the cover,
                // as its ✕ or › is.
                if credit {
                    StableOptionalText(
                        text: subtitle,
                        role: .detail,
                        foreground: .secondary,
                        lineLimit: 1
                    )
                }
                else if let subtitle, !subtitle.isEmpty {
                    Text(verbatim: subtitle)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                        .lineLimit(1)
                }
            }
        }
    }

    /// A selected row keeps its accent fill under hover. A credit opens
    /// nothing, so nothing fills it.
    private var fill: Color {
        if credit || loading {
            return .clear
        }
        if selected || dropping {
            return Theme.accentSoft
        }
        return hover ? Theme.hover : .clear
    }
}

/// A `MacLibraryRow` that opens something, and so fills under the pointer.
/// A loading row cannot be pressed.
public struct MacLibraryRowButton: View {
    @CountsBody(MacLibraryRowButton.self)
    private var countsBody

    var picture: BridgeImageRef?
    var playlistCover: BridgePlaylistCover?
    var remotePicture: String?
    var title: String?
    var subtitle: String?
    var trailing: String?
    var chevron = false
    var selected = false
    var dropping = false
    var loading = false
    var bleed = false
    var part = false
    /// Draw the row as if the pointer were on it, which a shot cannot do.
    var showsHover = false
    let action: () -> Void

    @State
    private var hovering = false

    public init(
        picture: BridgeImageRef? = nil,
        playlistCover: BridgePlaylistCover? = nil,
        remotePicture: String? = nil,
        title: String? = nil,
        subtitle: String? = nil,
        trailing: String? = nil,
        chevron: Bool = false,
        selected: Bool = false,
        dropping: Bool = false,
        loading: Bool = false,
        bleed: Bool = false,
        part: Bool = false,
        showsHover: Bool = false,
        action: @escaping () -> Void
    ) {
        self.picture = picture
        self.playlistCover = playlistCover
        self.remotePicture = remotePicture
        self.title = title
        self.subtitle = subtitle
        self.trailing = trailing
        self.chevron = chevron
        self.selected = selected
        self.dropping = dropping
        self.loading = loading
        self.bleed = bleed
        self.part = part
        self.showsHover = showsHover
        self.action = action
    }

    public var body: some View {
        let reach = MacLibraryRow.fillReach(bleed: bleed, part: part)
        Button(action: action) {
            MacLibraryRow(
                picture: picture,
                playlistCover: playlistCover,
                remotePicture: remotePicture,
                title: title,
                subtitle: subtitle,
                trailing: trailing,
                chevron: chevron,
                hover: hovering || showsHover,
                selected: selected,
                dropping: dropping,
                loading: loading,
                bleed: bleed,
                part: part
            )
        }
        .buttonStyle(.accentPlain)
        // The board boxes the row by its fill, which a bleed row draws 8pt
        // past its layout on each side, a part's left side excepted.
        .accessibilityBox(leading: reach.leading, trailing: reach.trailing)
        .disabled(loading)
        .onHover { hovering = $0 }
        .countsLayout(countsBody)
    }
}
