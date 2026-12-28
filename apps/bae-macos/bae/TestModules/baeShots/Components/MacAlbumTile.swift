import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import AlbumGrid
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacAlbumTile`, one shot for each row of its preview.
    public static let macAlbumTileScenes: [ShotScene] = [
        albumTileScene("mac.component.album-tile.resting"),
        albumTileScene("mac.component.album-tile.unplayable", unplayable: true),
        albumTileScene("mac.component.album-tile.hover", hover: true),
        albumTileScene("mac.component.album-tile.open", open: true),
        albumTileScene("mac.component.album-tile.selected", selected: true),
        albumTileScene("mac.component.album-tile.no-cover", covered: false),
        albumTileScene("mac.component.album-tile.no-year", year: nil),
        albumTileScene("mac.component.album-tile.no-artists", artist: nil),
    ]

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
        let width = bridgeAlbumGridColumns(
            width: wideColumn,
            fullWidth: false
        )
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
        ShotAlbumTile(
            props: MacAlbumTile.Props(
                title: title,
                artist: artist,
                year: year,
                cover: covered ? cover(title) : nil,
                open: open,
                selected: selected,
                unplayable: unplayable,
                hover: hover
            ),
            menu: menu,
            width: width
        )
    }
}

/// A tile of the grid, drawn as the grid draws it at `width`, with the
/// grid's ⋯ button over its cover when `hover`.
private struct ShotAlbumTile: View {
    let props: MacAlbumTile.Props
    let menu: AlbumCardMenu
    let width: CGFloat

    @Environment(ImageStore.self)
    private var images

    var body: some View {
        ShotAlbumTileView(
            props: props,
            menu: menu,
            width: width,
            images: images
        )
        .frame(
            width: width,
            height: AlbumCardLayout(
                width: width,
                showsArtistLine: props.artist != nil
            )
            .height
        )
    }
}

private struct ShotAlbumTileView: NSViewRepresentable {
    let props: MacAlbumTile.Props
    let menu: AlbumCardMenu
    let width: CGFloat
    let images: ImageStore

    final class Stage: NSView {
        override var isFlipped: Bool { true }
        let tile: MacAlbumTile
        let more = AlbumGridMoreMenu()

        init(_ tile: MacAlbumTile) {
            self.tile = tile
            super.init(frame: .zero)
            addSubview(tile)
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { nil }
    }

    func makeNSView(context: Context) -> Stage {
        let menu = menu
        var resting = props
        resting.hover = false
        return Stage(
            MacAlbumTile(
                resting,
                actions: MacAlbumTile.Actions(
                    tap: { _ in },
                    menu: { menu },
                    payload: { "" }
                ),
                // The side the grid decodes a tile's cover at.
                decodeSide: albumCoverSide(cardWidth: width),
                locale: context.environment.locale,
                images: images,
                bugReporter: nil
            )
        )
    }

    func updateNSView(_ stage: Stage, context: Context) {
        let tile = stage.tile
        tile.colors = AlbumCardColors(in: context.environment)
        tile.locale = context.environment.locale
        tile.finalWidth = width
        let layout = AlbumCardLayout(
            width: width,
            showsArtistLine: props.artist != nil
        )
        tile.frame = CGRect(x: 0, y: 0, width: width, height: layout.height)
        tile.modelFrame = tile.frame
        if props.hover {
            stage.more.show(
                on: tile,
                hosted: context.environment.hostedEnvironment
            )
        }
    }
}
