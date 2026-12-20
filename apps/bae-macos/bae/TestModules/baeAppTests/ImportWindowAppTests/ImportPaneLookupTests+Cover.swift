import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The cover choice of a Found folder's pane: its *Change cover* picker
/// writes the picture the person uses at once. Spec §3.7 and §3.8, The
/// cover.
extension ImportPaneLookupTests {
    @Test("Use as cover in Change cover makes the picture the draft's cover")
    func usesPictureAsCover() async throws {
        try await ImportPaneFixture.open(
            pictureBytes: BoardArtwork.gradient(named: "Import pane cover"),
            prepare: Self.offerCovers
        ) { run in
            // The picker is a sheet, which takes the key focus for its life.
            try await run.withKeyFocus {
                try run.press("Change cover")
                _ = try await run.layerControl(
                    named: "Done",
                    "the cover picker's Done button"
                )
                let picker = try #require(run.window.attachedSheet)
                try run.press(
                    LayerControl(
                        window: picker,
                        node: try #require(
                            try run.enabledLayerControl(
                                named: Self.back.name,
                                in: picker
                            )
                        )
                    )
                )
                let use = try await run.layerControl(
                    named: "Use as cover",
                    "the picker's Use as cover"
                )
                let fetched = Self.pictureCalls(of: Self.back, in: run)
                let over = try await run.overBudget(
                    .importPane(.changeCover),
                    settling: "the picker to close on the new cover",
                    until: { run.window.attachedSheet == nil }
                ) {
                    try run.press(use)
                }
                #expect(
                    run.calls("import.setCandidateCover") == [
                        "\(ImportPaneFixture.encodedKey), \(Self.back.choice.selection)"
                    ]
                )
                #expect(
                    Self.pictureCalls(of: Self.back, in: run) > fetched,
                    "the pane draws the new cover"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// A fake whose folder has the front cover, whose picker offers the
    /// folder's two image files, and whose cover write takes `back`.
    nonisolated static func offerCovers(in fake: FakeImport) {
        fake.candidates.candidates.change {
            $0[ImportPaneFixture.key]?.summary?.cover = front.choice
        }
        fake.candidates.gallery.change {
            $0 = { request, candidate in
                gallery(request, of: candidate)
            }
        }
        fake.candidates.write.change {
            $0 = { command, candidate in
                guard case .setCover(back.choice.selection) = command
                else { throw unexpected(command) }
                var after = candidate
                after.summary?.cover = back.choice
                return after
            }
        }
    }

    /// One of the folder's image files, as the picker lists it.
    struct FolderCover {
        let name: String
        let picture: BridgeGalleryCover
        let choice: BridgeCoverChoice
    }

    nonisolated static let front = cover("front")
    nonisolated static let back = cover("back")

    nonisolated static func cover(_ stem: String) -> FolderCover {
        let name = "\(stem).png"
        let image = BridgeCoverImageSource.local(
            file: BridgeFileVersion(
                path: Data("/imports/\(ImportPaneFixture.title)/\(name)".utf8),
                size: 1,
                modifiedAtNs: 1
            )
        )
        let selection = BridgeCoverSelection.releaseImage(fileId: stem)
        return FolderCover(
            name: name,
            picture: BridgeGalleryCover(
                key: .file(fileId: stem),
                image: image,
                label: .file(name: name, selection: selection)
            ),
            choice: BridgeCoverChoice(selection: selection, image: image)
        )
    }

    /// The folder's two image files, shown on the cover the request focuses,
    /// or on the candidate's own cover.
    nonisolated static func gallery(
        _ request: BridgeCoverGalleryRequest,
        of candidate: FakeImportCandidates.Candidate
    ) -> BridgeCoverGallery {
        let covers = [front, back]
        let saved = candidate.summary?.cover?.selection
        let shown =
            covers.firstIndex { $0.picture.key == request.focus }
            ?? covers.firstIndex { $0.choice.selection == saved } ?? 0
        let other = covers[1 - shown].picture.key
        return BridgeCoverGallery(
            fetch: .linked,
            groups: [
                BridgeCoverGroup(
                    kind: .releaseFiles,
                    count: UInt32(covers.count),
                    pictures: covers.map(\.picture)
                )
            ],
            showsStrip: true,
            shown: BridgeCoverShown(
                picture: covers[shown].picture,
                group: .releaseFiles,
                position: UInt32(shown),
                total: UInt32(covers.count),
                neighbours: BridgeGalleryNeighbours(
                    previous: other,
                    next: other
                )
            )
        )
    }

    /// How many times the window asked the fake for `cover`'s picture.
    static func pictureCalls(of cover: FolderCover, in run: HarnessWindow)
        -> Int
    {
        run.calls("picture")
            .filter { $0.hasPrefix("\(cover.choice.image), ") }
            .count
    }
}
