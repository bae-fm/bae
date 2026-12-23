import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person picks a picture in a person's pictures sheet, which the editor's
/// **Browse sources…** opens, in a window of the test's own over a fake core
/// (`FakePeopleState.runLibrary`).
///
/// Spec, §2.3, *Editing a person*: on a Mac each picture is a button that
/// picks it, which VoiceOver reads by its section, and VoiceOver says which
/// picture is picked.
@MainActor
@Suite("Picking in a person's pictures sheet")
struct PersonPicturesInteractionTests {
    @Test("A click on a kept picture picks it")
    func clickPicksAKeptPicture() async throws {
        let kept = ["main-picture", "other-picture"]
            .map {
                BridgePersonPicture(
                    pictureId: $0,
                    image: nil,
                    isMain: $0 == "main-picture",
                    originUrl: nil
                )
            }
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            artistPictures: kept,
            artistSources: BridgePersonSourcePictures(
                sections: [],
                asking: nil,
                unreachable: nil
            )
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let pictures = try await run.openPersonPictures()
                let name = "Kept in your library"
                let tiles = try run.pictureTiles(named: name, in: pictures)
                try #require(tiles.count == 2)
                #expect(tiles.map { $0.selected == true } == [false, false])

                let over = try await run.overBudget(
                    .pickKeptPicture,
                    settling: "the picked picture to show large",
                    until: {
                        !run.calls("subscribePersonPicture").isEmpty
                    }
                ) {
                    try run.press(
                        LayerControl(window: pictures, node: tiles[1])
                    )
                }

                #expect(
                    try run.layerWords(in: pictures).contains("Use as main")
                )
                #expect(
                    try run.pictureTiles(named: name, in: pictures)
                        .map { $0.selected == true } == [false, true]
                )
                #expect(
                    run.calls("subscribePersonPicture")
                        == ["person-artist, other-picture"]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A click on a source's picture picks it")
    func clickPicksASourcesPicture() async throws {
        let url = "https://commons.invalid/picture"
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            artistSources: BridgePersonSourcePictures(
                sections: [
                    BridgePictureSection(
                        source: .commons,
                        state: .pictures(
                            pictures: [
                                BridgeSourcePicture(url: url, kept: false)
                            ],
                            count: 1
                        )
                    )
                ],
                asking: nil,
                unreachable: nil
            ),
            sourceImage: FakeAlbumPage.runCover
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let pictures = try await run.openPersonPictures()
                let name = "Wikimedia Commons"
                let tiles = try run.pictureTiles(named: name, in: pictures)
                try #require(tiles.count == 1)
                #expect(tiles.map { $0.selected == true } == [false])

                let over = try await run.overBudget(
                    .pickSourcePicture,
                    settling: "the picked picture to show large",
                    until: {
                        !run.calls("subscribeSourcePictureKept").isEmpty
                    }
                ) {
                    try run.press(
                        LayerControl(window: pictures, node: tiles[0])
                    )
                }

                #expect(try run.layerWords(in: pictures).contains("Keep"))
                #expect(
                    try run.pictureTiles(named: name, in: pictures)
                        .map { $0.selected == true } == [true]
                )
                #expect(
                    run.calls("subscribeSourcePictureKept")
                        == ["person-artist, \(url)"]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
