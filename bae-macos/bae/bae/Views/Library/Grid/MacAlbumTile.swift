import BaeKit
import SwiftUI

/// One album card in the grid, as wide as its slot. Hover and selection chrome
/// toggle by opacity so a state change never re-measures the row.
struct MacAlbumTile: View {
    let title: String
    let artistNames: String?
    let year: Int32?
    let cover: BridgeImageRef?
    /// The album's detail is open; shown as the accent ring on the art.
    let isExpanded: Bool
    /// The album is in the multi-selection; shown as a tint behind the card.
    let isSelected: Bool
    let isUnplayable: Bool
    let isHovered: Bool
    let menu: AlbumCardMenu

    @Environment(\.accessibilityVoiceOverEnabled)
    private var voiceOverEnabled
    @Environment(\.albumCoverDecodeSide)
    private var givenCoverDecodeSide

    /// Whether the ⋯ menu is open, which keeps the ⋯ shown after the pointer
    /// leaves the cover for the menu.
    @State
    private var menuOpen = false

    private var showsMenu: Bool { isHovered || menuOpen || voiceOverEnabled }

    /// The side the card's host decodes its cover at; every host gives one.
    private var coverDecodeSide: CGFloat {
        guard let givenCoverDecodeSide else {
            preconditionFailure(
                "An album card's host gave no cover decode side"
            )
        }
        return givenCoverDecodeSide
    }

    var body: some View {
        AlbumCardStack(
            title: title,
            artistNames: artistNames,
            year: year,
            isUnplayable: isUnplayable
        ) {
            Artwork(
                imageRef: cover,
                pointSize: coverDecodeSide,
                fillsWidth: true,
                ring: isExpanded,
                shadow: .tile,
                dimmed: isUnplayable
            )
            .overlay(alignment: .topTrailing) {
                MacMoreMenu(
                    look: .overlay,
                    label: Text("Album options"),
                    isOpen: $menuOpen
                ) {
                    MacMenuItem(
                        verbatim: menu.playLabel,
                        action: menu.onPlay
                    )
                    MacMenuItem.divider
                    MacMenuItem(
                        verbatim: menu.addToQueueLabel,
                        action: menu.onAddToQueue
                    )
                    MacMenuItem(
                        verbatim: menu.addNextLabel,
                        action: menu.onAddNext
                    )
                    if let onDelete = menu.onDelete {
                        MacMenuItem.divider
                        MacMenuItem(
                            verbatim: menu.deleteLabel,
                            action: onDelete
                        )
                    }
                }
                .padding(ThemeSpace.compact)
                .opacity(showsMenu ? 1 : 0)
                .allowsHitTesting(showsMenu)
                .accessibilityHidden(!showsMenu)
            }
        }
        .background(
            RoundedRectangle(cornerRadius: ThemeRadius.card, style: .circular)
                .fill(Theme.accentSoft)
                .opacity(isSelected ? 1 : 0)
        )
        .contextMenu {
            AlbumCardMenuItems(menu: menu)
        }
        .accessibilityElement(children: .contain)
    }
}

struct MacAlbumTileContainer: View {
    let album: BridgeAlbum
    let artistNames: String?
    let isExpanded: Bool
    /// The multi-selection, which the card reads itself, so that a change of
    /// it draws only the cards whose selection changed.
    let selection: AlbumGridSelection
    let isUnplayable: Bool
    let menu: AlbumCardMenu

    @State
    private var isHovered = false
    @Environment(\.motionRecorder)
    private var motionRecorder

    var body: some View {
        #if DEBUG
            motionRecorder?.did(.cardBody)
        #endif
        return MacAlbumTile(
            title: album.title,
            artistNames: artistNames,
            year: album.year,
            cover: album.cover,
            isExpanded: isExpanded,
            isSelected: selection.contains(album.id),
            isUnplayable: isUnplayable,
            isHovered: isHovered,
            menu: menu
        )
        .contentShape(Rectangle())
        .onHover { isHovered = $0 }
    }
}

/// The space the grid reserves while an album's row loads: a card's, with
/// a line for its artists when `showsArtists`.
struct AlbumCardPlaceholder: View {
    var showsArtists = true

    var body: some View {
        AlbumCardStack(
            title: " ",
            artistNames: showsArtists ? " " : nil,
            year: nil
        ) {
            Color.clear.aspectRatio(1, contentMode: .fit)
        }
        .hidden()
    }
}

/// The padding around a card's art and text.
private let albumCardPadding = ThemeSpace.compact

/// The side of the cover of a card `cardWidth` wide.
func albumCoverSide(cardWidth: CGFloat) -> CGFloat {
    max(0, cardWidth - 2 * albumCardPadding)
}

extension EnvironmentValues {
    /// The points on a side an album card decodes its cover at: the side of
    /// the cover of the grid's cards when the grid drew the card's slot. The
    /// cover fills the card's width, so a later change of the width, such as
    /// each step of a window resize, scales the decoded image. nil outside a
    /// host of album cards.
    @Entry
    var albumCoverDecodeSide: CGFloat?
}

/// A card's layout, as wide as the card: the square art over the title, the
/// artists and the year.
private struct AlbumCardStack<Art: View>: View {
    let title: String
    let artistNames: String?
    let year: Int32?
    var isUnplayable = false
    @ViewBuilder
    let art: () -> Art

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.line) {
            art()
                .padding(.bottom, ThemeSpace.compact)
            Text(title)
                .themeText(.rowTitle)
                .foregroundStyle(Theme.textPrimary)
                .lineLimit(1)
                .unplayableAlbumText(isUnplayable, names: true)
            if let artistNames {
                Text(artistNames)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .lineLimit(1)
                    .unplayableAlbumText(isUnplayable)
            }
            StableOptionalText(
                text: year.map(String.init),
                role: .detail,
                foreground: .tertiary
            )
            .unplayableAlbumText(isUnplayable)
        }
        // The art takes the card's width and the text its own height, at
        // any height the card is offered.
        .fixedSize(horizontal: false, vertical: true)
        .padding(albumCardPadding)
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

#if DEBUG
    #Preview("Album Card") {
        let album = PreviewData.albums[0]
        let selected = PreviewData.albums[3]
        let menu = AlbumCardMenu(
            targetCount: 1,
            onPlay: {},
            onAddToQueue: {},
            onAddNext: {},
            onDelete: {}
        )
        HStack(spacing: ThemeSpace.section) {
            MacAlbumTile(
                title: album.title,
                artistNames: album.artistLine.text,
                year: album.year,
                cover: nil,
                isExpanded: false,
                isSelected: false,
                isUnplayable: false,
                isHovered: false,
                menu: menu,
            )
            .frame(width: 200)
            MacAlbumTile(
                title: selected.title,
                artistNames: selected.artistLine.text,
                year: selected.year,
                cover: nil,
                isExpanded: false,
                isSelected: true,
                isUnplayable: false,
                isHovered: false,
                menu: menu,
            )
            .frame(width: 200)
        }
        .padding()
        .environment(\.albumCoverDecodeSide, albumCoverSide(cardWidth: 200))
        .environment(ImageStore.stub())
    }
#endif
