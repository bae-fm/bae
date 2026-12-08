import AppKit
import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `MacAlbumTile`, one shot for each row of its preview.
    static let macAlbumTileScenes: [ShotScene] = [
        albumTileScene("mac.component.album-tile.resting"),
        albumTileScene("mac.component.album-tile.unplayable", unplayable: true),
        albumTileScene("mac.component.album-tile.hover", hover: true),
        albumTileScene("mac.component.album-tile.open", open: true),
        albumTileScene("mac.component.album-tile.selected", selected: true),
        albumTileScene("mac.component.album-tile.no-cover", covered: false),
        albumTileScene("mac.component.album-tile.no-year", year: nil),
        albumTileScene("mac.component.album-tile.no-artists", artist: nil),
    ]

    /// The cover a scene's albums show: placeholder art named after the album.
    static func cover(_ title: String) -> BridgeImageRef {
        BridgeImageRef(id: title, version: "1", imageType: .cover)
    }

    private static func albumTileScene(
        _ id: String,
        open: Bool = false,
        selected: Bool = false,
        covered: Bool = true,
        unplayable: Bool = false,
        hover: Bool = false,
        year: Int32? = 1992,
        artist: String? = "Mara Quill"
    ) -> ShotScene {
        // The width the album grid gives a tile in the wide column.
        let width = AlbumGridMetrics(width: wideColumn, fullWidth: false)
            .cardWidth
        return component(
            id,
            width: wideColumn,
            height: 330,
            images: coverStore()
        ) {
            albumTile(
                "Low Tide Hours",
                artist,
                year,
                open: open,
                selected: selected,
                covered: covered,
                unplayable: unplayable,
                hover: hover,
                width: width,
                menu: AlbumCardMenu(
                    targetCount: 1,
                    onPlay: {},
                    onAddToQueue: {},
                    onAddNext: {},
                    onDelete: {}
                )
            )
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.bottom, ThemeSpace.edge)
        }
    }

    static func albumTile(
        _ title: String,
        _ artist: String?,
        _ year: Int32?,
        open: Bool = false,
        selected: Bool = false,
        covered: Bool = true,
        unplayable: Bool = false,
        hover: Bool = false,
        width: CGFloat = 160,
        menu: AlbumCardMenu
    ) -> some View {
        let album = BridgeAlbum(
            id: title,
            title: title,
            year: year,
            isCompilation: false,
            artistLine: .named(artist ?? title),
            primaryReleaseId: title,
            cover: covered ? cover(title) : nil
        )
        return ShotAlbumCard(
            content: AlbumCardContent(
                appearance: BridgeAlbumAppearance(
                    album: album,
                    primaryReleaseUnplayable: unplayable,
                    displayArtistLine: artist.map { .named($0) }
                ),
                isOpen: open
            ),
            menu: menu,
            selected: selected,
            hover: hover,
            width: width
        )
    }
}

/// A card of the grid, drawn as the grid draws it at `width`, with the
/// grid's ⋯ button over its cover when `hover`.
private struct ShotAlbumCard: View {
    let content: AlbumCardContent
    let menu: AlbumCardMenu
    let selected: Bool
    let hover: Bool
    let width: CGFloat

    @Environment(ImageStore.self)
    private var images

    var body: some View {
        ShotAlbumCardView(
            content: content,
            menu: menu,
            selected: selected,
            hover: hover,
            width: width,
            images: images
        )
        .frame(
            width: width,
            height: AlbumCardLayout(
                width: width,
                showsArtistLine: content.artistLine != nil
            )
            .height
        )
    }
}

private struct ShotAlbumCardView: NSViewRepresentable {
    let content: AlbumCardContent
    let menu: AlbumCardMenu
    let selected: Bool
    let hover: Bool
    let width: CGFloat
    let images: ImageStore

    final class Stage: NSView {
        override var isFlipped: Bool { true }
        let card: AlbumCardView
        let more = AlbumGridMoreMenu()

        init(images: ImageStore) {
            card = AlbumCardView(images: images)
            super.init(frame: .zero)
            addSubview(card)
            addSubview(more.button)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { nil }
    }

    func makeNSView(context: Context) -> Stage {
        Stage(images: images)
    }

    func updateNSView(_ stage: Stage, context: Context) {
        let card = stage.card
        let menu = menu
        card.colors = AlbumCardColors(in: context.environment)
        // The side the grid decodes a card's cover at.
        card.show(content, decodeSide: albumCoverSide(cardWidth: width))
        card.actions = AlbumCardActions(
            tap: { _ in },
            menu: { menu },
            payload: { "" }
        )
        card.isSelected = selected
        card.finalWidth = width
        let layout = AlbumCardLayout(
            width: width,
            showsArtistLine: content.artistLine != nil
        )
        card.frame = CGRect(x: 0, y: 0, width: width, height: layout.height)
        card.modelFrame = card.frame
        if hover {
            stage.more.show(
                over: .album(content.album.id),
                menu: menu,
                hosted: context.environment.hostedEnvironment
            )
            stage.more.place(over: card.frame, layout: layout)
        }
    }
}
