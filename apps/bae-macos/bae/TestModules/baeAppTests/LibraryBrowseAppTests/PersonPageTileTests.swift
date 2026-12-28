import AppKit
import BaeKit
import BaeKitServices
import MacServices
import SwiftUI
import Testing

@testable import LibraryBrowse

/// The album tile of a person's page.
@MainActor
@Suite("A person page's album tile")
struct PersonPageTileTests {
    @Test("A tile joins its artists and year, in the locale's digits")
    func aTileJoinsItsArtistsAndYear() {
        let english = Locale(identifier: "en_US")
        func line(_ artist: String?, _ year: Int32?) -> String? {
            MacArtistAlbumTile.detailLine(
                of: entry(artist, year),
                locale: english
            )
        }
        #expect(line("Mara Quill", 1990) == "Mara Quill, 1990")
        #expect(line(nil, 1990) == "1990")
        #expect(line("Mara Quill", nil) == "Mara Quill")
        #expect(line(nil, nil) == nil)
        #expect(
            MacArtistAlbumTile.detailLine(
                of: entry(nil, 1990),
                locale: Locale(identifier: "fa")
            ) == "۱۹۹۰"
        )
        // A tile with neither keeps the line's height.
        #expect(height(entry(nil, nil)) == height(entry("Mara Quill", 1990)))
    }

    @Test("The place of an unread tile is as tall as its tile")
    func anUnreadTileIsAsTallAsItsTile() {
        #expect(
            slotHeight(nil, width: 140)
                == slotHeight(entry("Mara Quill", 1990), width: 140)
        )
    }

    @Test("The place of an unread wide tile is as tall as its tile")
    func anUnreadWideTileIsAsTallAsItsTile() {
        #expect(
            slotHeight(nil, width: 178)
                == slotHeight(entry("Mara Quill", 1990), width: 178)
        )
    }

    private func entry(
        _ artist: String?,
        _ year: Int32?
    ) -> BridgeAlbumAppearance {
        BridgeAlbumAppearance(
            album: BridgeAlbum(
                id: "album",
                title: "Low Tide Hours",
                year: year,
                isCompilation: false,
                artistLine: .named("Mara Quill"),
                primaryReleaseId: "release",
                cover: nil
            ),
            primaryReleaseUnplayable: false,
            displayArtistLine: artist.map(BridgeCreditLine.named)
        )
    }

    private func height(_ entry: BridgeAlbumAppearance) -> CGFloat {
        let tile = MacArtistAlbumTile(
            entry: entry,
            coverDecodeSide: 160,
            onTap: {}
        )
        .frame(width: 160)
        .environment(ImageStore(fetchRemoteImage: { _, _ in nil }))
        return NSHostingView(rootView: tile).fittingSize.height
    }

    private func slotHeight(
        _ entry: BridgeAlbumAppearance?,
        width: CGFloat
    ) -> CGFloat {
        let slot = MacArtistAlbumSlot(
            item: entry.map { .album(album: $0) },
            columns: 1
        )
        .frame(width: width)
        .environment(UiStore())
        .environment(ImageStore(fetchRemoteImage: { _, _ in nil }))
        return NSHostingView(rootView: slot).fittingSize.height
    }
}
