import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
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
                let picker = try await Self.openPicker(in: run)
                try run.press(
                    run.listedControl(named: Self.back.name, in: picker)
                )
                let use = try await run.layerControl(
                    named: "Use as cover",
                    "the picker's Use as cover"
                )
                let fetched = ImportPaneFixture.pictureCalls(
                    of: Self.back.picture.image,
                    in: run
                )
                let over = try await run.overBudget(
                    .importPane(.changeCover),
                    settling: "the picker to close on the new cover",
                    until: { run.window.attachedSheet == nil }
                ) {
                    try run.press(use)
                }
                #expect(
                    run.calls("import.setCandidateCover") == [
                        "\(ImportPaneFixture.encodedKey), \(Self.back.selection)"
                    ]
                )
                #expect(
                    ImportPaneFixture.pictureCalls(
                        of: Self.back.picture.image,
                        in: run
                    ) > fetched,
                    "the pane draws the new cover"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The arrows leave the preview's picture while a save runs")
    func arrowsWaitForTheSave() async throws {
        try await ImportPaneFixture.open(
            pictureBytes: BoardArtwork.gradient(named: "Import pane cover"),
            prepare: Self.offerCovers
        ) { run in
            try await run.withKeyFocus {
                let picker = try await Self.openPicker(in: run)
                try run.press(
                    run.listedControl(named: Self.back.name, in: picker)
                )
                let use = try await run.layerControl(
                    named: "Use as cover",
                    "the picker's Use as cover"
                )
                run.app.line.hold(call: "import.setCandidateCover")
                try run.press(use)
                try await run.settled("the save to reach core") {
                    run.calls("import.setCandidateCover").count == 1
                }
                let requests = run.calls("coverGallery.setCandidate")
                let over = try await run.overBudget(
                    .importPane(.arrowsDuringCoverSave)
                ) {
                    try HostedInput.keyDown(.leftArrow, in: picker)
                    try HostedInput.keyDown(.rightArrow, in: picker)
                }
                #expect(run.calls("coverGallery.setCandidate") == requests)
                #expect(try run.layerWords(in: picker).contains("2 of 2"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                #expect(
                    run.app.line.handOnHeld(call: "import.setCandidateCover")
                )
                try await run.settled("the picker to close on the new cover") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    @Test(
        "A lookup that fails after a release was linked shows why and Retry"
    )
    func showsAFailedLookup() async throws {
        try await ImportPaneFixture.open(
            pictureBytes: BoardArtwork.gradient(named: "Import pane cover")
        ) { fake in
            Self.offerCovers(in: fake, catalogLinked: false)
            fake.candidateCoverRefreshFailure.change {
                $0 = .Diagnostic(
                    category: .catalogLookupFailed(
                        catalog: "Discogs",
                        failure: .network
                    ),
                    detail: "offline"
                )
            }
        } _: { run in
            try await run.withKeyFocus {
                let change = try run.control("Change cover")
                let over = try await run.overBudget(
                    .importPane(.openCoverPicker)
                ) {
                    try run.click(centerOf: change)
                }
                let picker = try await Self.shownPicker(in: run)
                let words = try run.layerWords(in: picker)
                #expect(
                    words.contains(
                        "Failed to load covers: Could not reach Discogs."
                    ),
                    "\(words)"
                )
                #expect(!words.contains("No linked release"), "\(words)")
                #expect(
                    try run.enabledLayerControl(named: "Retry", in: picker)
                        != nil
                )
                #expect(
                    run.calls("import.refreshCandidateCovers") == [
                        ImportPaneFixture.encodedKey
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A picker with no picture keeps Use as cover, off")
    func keepsUseAsCoverWithNoPicture() async throws {
        try await ImportPaneFixture.open(prepare: Self.offerNoCovers) { run in
            try await run.withKeyFocus {
                let change = try run.control("Change cover")
                let over = try await run.overBudget(
                    .importPane(.openCoverPicker)
                ) {
                    try run.click(centerOf: change)
                }
                let picker = try await Self.shownPicker(in: run)
                let tree = try AccessibilityTree.layerNodes(in: picker)
                let use = try #require(
                    tree.first { $0.controlName == "Use as cover" },
                    "the picker lists no Use as cover"
                )
                #expect(use.enabled == false)
                #expect(
                    try run.layerWords(in: picker)
                        .contains(
                            "No cover art available"
                        )
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A cover changed while the picker is open moves the Cover chip")
    func followsACoverChange() async throws {
        try await ImportPaneFixture.open(
            pictureBytes: BoardArtwork.gradient(named: "Import pane cover"),
            prepare: Self.offerCovers
        ) { run in
            try await run.withKeyFocus {
                let picker = try await Self.openPicker(in: run)
                try run.press(
                    run.listedControl(named: Self.back.name, in: picker)
                )
                let importing = run.app.handle.fakeImport
                var candidate = try #require(
                    importing.candidates.candidates.value[ImportPaneFixture.key]
                )
                candidate.summary?.cover = Self.back.picture.image
                importing.candidates.deliver(
                    candidate,
                    for: ImportPaneFixture.key
                )
                try await run.settled("the Cover chip to move to back") {
                    try run.enabledLayerControl(
                        named: "\(Self.back.name), Cover",
                        in: picker
                    ) != nil
                }
                let tree = try AccessibilityTree.layerNodes(in: picker)
                #expect(tree.contains { $0.controlName == Self.front.name })
                let use = try #require(
                    tree.first { $0.controlName == "Use as cover" },
                    "the picker lists no Use as cover"
                )
                #expect(use.enabled == false)
            }
        }
    }

    /// Presses the pane's *Change cover* and waits for the picker it opens.
    static func openPicker(in run: HarnessWindow) async throws -> NSWindow {
        try run.press("Change cover")
        return try await shownPicker(in: run)
    }

    /// Waits for the cover picker, and returns its sheet.
    private static func shownPicker(in run: HarnessWindow) async throws
        -> NSWindow
    {
        _ = try await run.layerControl(
            named: "Done",
            "the cover picker's Done button"
        )
        return try #require(run.window.attachedSheet)
    }

    /// A fake whose folder has no picture for its picker to offer.
    nonisolated static func offerNoCovers(in fake: FakeImport) {
        fake.candidates.gallery.change {
            $0 = { _, _ in
                BridgeCoverGallery(
                    catalogLinked: true,
                    groups: [],
                    showsStrip: false,
                    keepsDiscogsLine: false,
                    shown: nil
                )
            }
        }
    }

    /// A fake whose folder has the front cover, whose picker offers the
    /// folder's two image files, and whose cover write takes `back`.
    nonisolated static func offerCovers(in fake: FakeImport) {
        offerCovers(in: fake, catalogLinked: true)
    }

    /// The same, where `catalogLinked` says whether a catalog links the
    /// folder.
    nonisolated static func offerCovers(
        in fake: FakeImport,
        catalogLinked: Bool
    ) {
        fake.candidates.candidates.change {
            $0[ImportPaneFixture.key]?.summary?.cover = front.picture.image
        }
        fake.candidates.gallery.change {
            $0 = { request, candidate in
                gallery(request, of: candidate, catalogLinked: catalogLinked)
            }
        }
        fake.candidates.write.change {
            $0 = { command, candidate in
                guard case .setCover(back.selection) = command
                else { throw ImportPaneFixture.unexpected(command) }
                var after = candidate
                after.summary?.cover = back.picture.image
                return after
            }
        }
    }

    /// One of the folder's image files, as the picker lists it.
    struct FolderCover {
        let name: String
        let picture: BridgeGalleryCover
        let selection: BridgeCoverSelection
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
                label: .file(name: name),
                choice: .offered(selection: selection),
                discogsPage: nil
            ),
            selection: selection
        )
    }

    /// The folder's two image files, the candidate's own cover marked, shown
    /// on the cover the request focuses, or on that one.
    nonisolated static func gallery(
        _ request: BridgeCoverGalleryRequest,
        of candidate: FakeImportCandidates.Candidate,
        catalogLinked: Bool
    ) -> BridgeCoverGallery {
        let saved = candidate.summary?.cover
        let covers = [front, back]
            .map { cover in
                var picture = cover.picture
                picture.choice =
                    cover.picture.image == saved
                    ? .cover : .offered(selection: cover.selection)
                return picture
            }
        return BridgeCoverGallery(
            catalogLinked: catalogLinked,
            groups: [
                BridgeCoverGroup(
                    kind: .releaseFiles,
                    count: UInt32(covers.count),
                    discogsPage: nil,
                    pictures: covers
                )
            ],
            showsStrip: true,
            keepsDiscogsLine: false,
            shown: nil
        )
        .shown(focus: request.focus)
    }
}
