import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The pane's *Change cover* picker over a folder with two image files.
extension ImportPaneFixture {
    /// Presses the pane's *Change cover* and waits for the picker it opens.
    static func openPicker(in run: HarnessWindow) async throws -> NSWindow {
        try run.press("Change cover")
        return try await shownPicker(in: run)
    }

    /// Waits for the cover picker, and returns its sheet.
    static func shownPicker(in run: HarnessWindow) async throws
        -> NSWindow
    {
        _ = try await run.layerControl(
            named: "Done",
            "the cover picker's Done button"
        )
        return try #require(run.window.attachedSheet)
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
