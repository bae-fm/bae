import BaeKit
import BaeKitViews
import Testing

@testable import ReleaseEditing

@MainActor
struct MacAlbumPickerTests {
    @Test("The picker names an untitled album without an artist")
    func untitledAlbumHasLabel() throws {
        #expect(try nameOfUntitledAlbum(artist: nil) == "Untitled album")
    }

    @Test("The picker includes an untitled album’s artist")
    func untitledAlbumIncludesArtist() throws {
        #expect(
            try nameOfUntitledAlbum(artist: .named("Artist Name"))
                == "Untitled album · Artist Name"
        )
    }

    private func nameOfUntitledAlbum(artist: BridgeCreditLine?) throws -> String
    {
        let album = BridgeDraftAlbum.named(
            albumId: "album",
            line: .untitled(artistLine: artist)
        )
        return try #require(
            MacAlbumPicker.albumOptions(album).first
                .flatMap { entry in
                    if case .option(let option) = entry { return option.title }
                    return nil
                }
        )
    }
}
