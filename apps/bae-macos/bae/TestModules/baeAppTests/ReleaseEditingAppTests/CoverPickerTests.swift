import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import ImportConfirmation
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("Cover picker")
struct CoverPickerTests {
    private final class CoverRecorder: Sendable {
        private let readLog = CallLog<String>()
        private let selection = Recorded<BridgeCoverSelection?>(nil)

        var reads: [String] { readLog.all }
        var selected: BridgeCoverSelection? { selection.value }

        func read(_ releaseId: String, _ source: BridgeGallerySource) {
            if case .releaseFile(let fileId) = source {
                readLog.record("\(releaseId)/\(fileId)")
            }
        }

        func select(_ selected: BridgeCoverSelection) {
            selection.change { $0 = selected }
        }
    }

    @MainActor
    @Test("Persisted artwork is previewed and saved by library file ID")
    func persistedArtworkUsesLibraryIdentity() async throws {
        let modals = ModalWindows(bugReporter: BugReports.recording())
        let releaseId = "release-test"
        let file = persistedImage()
        let recorder = CoverRecorder()
        let png = try imageBytes()
        let images = ImageStore(fetchReleaseImageBytes: {
            releaseId,
            source,
            _ in
            recorder.read(releaseId, source)
            return png
        })
        let size = NSSize(width: 960, height: 700)
        try await SnapshotTestSupport.withHostedWindow(
            MacAlbumChangeCover(
                owner: .release(
                    id: releaseId,
                    open: { .fixedGallery(gallery(of: releaseId, [file])) }
                ),
                lightboxLoad: LightboxImageLoad(),
                counting: nil,
                refreshCovers: {},
                onSelect: { recorder.select($0) },
                onDone: {}
            )
            .environment(UiStore())
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
            .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            try await Wait.until { !recorder.reads.isEmpty }
            try await SnapshotTestSupport.settle(host)
            #expect(recorder.reads.contains("release-test/library-image-id"))
            try HostedInput.keyEquivalent(.return, in: host)
            try await Wait.until { recorder.selected != nil }
            #expect(
                recorder.selected == .releaseImage(fileId: "library-image-id")
            )
        }
    }

    /// The pictures core reads for a release: `images`, its image files, which
    /// are the images bae can show. Saving one selects it by its library file
    /// id.
    private func gallery(
        of releaseId: String,
        _ images: [BridgeFile]
    ) -> BridgeReleaseGallery {
        let files = images.map {
            BridgeReleasePicture(
                key: .file(fileId: $0.id),
                image: .releaseImage(
                    releaseId: releaseId,
                    source: .releaseFile(fileId: $0.id)
                ),
                name: .file(name: $0.originalFilename),
                selection: .releaseImage(fileId: $0.id),
                isCover: false
            )
        }
        return BridgeReleaseGallery(
            groups: [
                BridgeReleasePictureGroup(
                    kind: .releaseFiles,
                    count: UInt32(files.count),
                    waiting: false,
                    pictures: files
                )
            ],
            pending: [],
            catalogLinked: true,
            waiting: false,
            cover: nil,
            showsStrip: files.count > 1,
            shown: nil
        )
    }

    private func persistedImage() -> BridgeFile {
        BridgeFile(
            id: "library-image-id",
            originalFilename: "scans/front.png",
            name: "front.png",
            folder: "scans",
            kind: .image(format: "PNG"),
            fileSize: 100,
            contentType: "image/png",
            isImage: true,
            audioFormat: nil
        )
    }

    @MainActor
    private func imageBytes() throws -> Data {
        let bitmap = try #require(
            NSBitmapImageRep(
                bitmapDataPlanes: nil,
                pixelsWide: 1,
                pixelsHigh: 1,
                bitsPerSample: 8,
                samplesPerPixel: 4,
                hasAlpha: true,
                isPlanar: false,
                colorSpaceName: .deviceRGB,
                bytesPerRow: 4,
                bitsPerPixel: 32
            )
        )
        bitmap.setColor(.blue, atX: 0, y: 0)
        return try #require(
            bitmap.representation(using: .png, properties: [:])
        )
    }

}
