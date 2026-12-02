import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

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
        let modals = ModalWindows()
        let release = persistedRelease()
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
            CoverSheetView(
                owner: .release(
                    id: release.id,
                    open: { .fixedGallery(gallery(of: release)) }
                ),
                lightboxLoad: LightboxImageLoad(),
                refreshCovers: {},
                onSelect: { recorder.select($0) },
                onDone: {}
            )
            .lightboxLayerEnvironment(images)
            .modalWindows(modals)
            .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            try await Wait.until { !recorder.reads.isEmpty }
            try await SnapshotTestSupport.settle(host)
            #expect(recorder.reads.contains("release-test/library-image-id"))
            try await SnapshotTestSupport.settle(host)
            #expect(!recorder.reads.contains("release-test/bitmap-image-id"))
            try HostedInput.keyEquivalent(.return, in: host)
            try await Wait.until { recorder.selected != nil }
            #expect(
                recorder.selected == .releaseImage(fileId: "library-image-id")
            )
        }
    }

    /// The pictures core reads for `release`: its image files, which are the
    /// images bae can show. Saving one selects it by its library file id.
    private func gallery(of release: BridgeRelease) -> BridgeReleaseGallery {
        let files = release.imageFiles.map {
            BridgeReleasePicture(
                key: .file(fileId: $0.id),
                image: .releaseImage(
                    releaseId: release.id,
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

    private func persistedRelease() -> BridgeRelease {
        let file = BridgeFile(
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
        let bitmap = BridgeFile(
            id: "bitmap-image-id",
            originalFilename: "scans/booklet.bmp",
            name: "booklet.bmp",
            folder: "scans",
            kind: .image(format: "BMP"),
            fileSize: 120,
            contentType: "image/bmp",
            isImage: true,
            audioFormat: nil
        )
        let facts = PreviewData.pressingFacts()
        return BridgeRelease(
            id: "release-test",
            albumId: "album-test",
            name: .named(name: "Release"),
            editionTerms: bridgeEditionTerms(
                year: nil,
                labels: [],
                area: facts.area
            ),
            facts: facts,
            mediaTerms: bridgeMediaTerms(media: facts.media),
            pressingDetails: bridgePressingDetails(facts: facts),
            storageState: .inStorage(pinned: false),
            storageActions: [],
            upload: nil,
            transitioning: false,
            tracks: [],
            trackGroups: [],
            credits: [],
            sourceAudio: nil,
            otherFiles: [bitmap],
            hasOtherFiles: true,
            imageFiles: [file],
            galleryItems: [],
            galleryItemCount: 0,
            playability: .playable,
            offersPlayback: true,
            showsTransferLines: false,
            moveToThisDevice: nil,
            downloadStatus: nil,
            records: [],
            hasRecords: false,
            totalDuration: nil,
            fileCount: 2,
            totalSize: 220,
            cover: nil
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

    /// Each picture names its source: the group it is in. The
    /// `cover-picker-wide` shot checks how the sections look.
    @MainActor
    @Test("Import cover picker groups each catalog and the release files")
    func sourceSections() throws {
        let remote = try #require(PreviewData.remoteCovers.first)
        let remoteCover = BridgeGalleryCover(
            key: .remote(url: "front"),
            image: remote.coverChoice.image,
            label: .remote(
                sourceName: remote.sourceName,
                label: remote.label,
                selection: remote.coverChoice.selection
            )
        )
        let fileCover = BridgeGalleryCover(
            key: .file(fileId: "front.png"),
            image: .local(file: PreviewData.previewArtFile("front.png")),
            label: .file(
                name: "front.png",
                selection: .releaseImage(fileId: "front.png")
            )
        )
        let content = GalleryContent(
            BridgeCoverGallery(
                fetch: .linked,
                groups: [
                    BridgeCoverGroup(
                        kind: .catalog(sourceName: remote.sourceName),
                        count: 1,
                        pictures: [remoteCover]
                    ),
                    BridgeCoverGroup(
                        kind: .releaseFiles,
                        count: 1,
                        pictures: [fileCover]
                    ),
                ],
                showsStrip: true,
                shown: nil
            )
        )
        #expect(
            content.groups.map { $0.title }
                == [
                    remote.sourceName,
                    BridgeGalleryGroupKind.releaseFiles.title,
                ]
        )
        #expect(
            content.groups.flatMap(\.items).map { $0.sourceLabel }
                == [
                    remote.sourceName,
                    BridgeGalleryGroupKind.releaseFiles.title,
                ]
        )
    }
}
