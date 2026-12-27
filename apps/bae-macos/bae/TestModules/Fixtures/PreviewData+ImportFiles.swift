import BaeKit
import Foundation

@testable import MacServices

/// A release a shot candidate is picked as: the values the shots
/// spread over the candidate's link, its row and its cover.
public struct PreviewPickedRelease: Sendable {
    var releaseId: String
    var source: BridgeLookupCatalog
    var title: String
    public var defaultCover: BridgeCoverImageSource?
}

extension PreviewData {
    static let previewSourceAudioFormat = BridgeAudioFormat(
        codec: "FLAC",
        sampleRateHz: 44_100,
        bitsPerSample: 16,
        bitrateKbps: nil,
        channels: 2
    )

    static func previewFile(
        name: String,
        size: UInt64,
        dirPrefix: String? = nil
    ) -> PreviewCandidateFile {
        PreviewCandidateFile(
            file: PreviewFileInfo(
                name: dirPrefix.map { $0 + name } ?? name,
                size: size,
                fileName: name
            )
        )
    }

    private static func previewImage(
        name: String,
        size: UInt64,
        dirPrefix: String? = nil
    ) -> PreviewCandidateFile {
        previewFile(
            name: name,
            size: size,
            dirPrefix: dirPrefix
        )
    }

    /// A sheet bound to `Album Title.flac`, carving the release's nine
    /// tracks out of it.
    static let boundTrackSheet = previewFile(
        name: "Album Title.cue",
        size: 1200
    )

    static let mappedAudioContainer = previewFile(
        name: "Album Title.flac",
        size: 340_000_000
    )

    static let backImage = previewImage(
        name: "Back.png",
        size: 1_800_000
    )

    static let coverImage = previewImage(
        name: "Front.png",
        size: 2_500_000
    )

    static let scanImage = previewImage(
        name: "scan-1.jpg",
        size: 1_400_000,
        dirPrefix: "scans/"
    )

    /// What core offers a sheet in this folder: the FLAC it can use, and
    /// the MP3 it can't, refused with its codec named.
    static let sheetReferenceOptions =
        BridgeSheetLine(
            fileReference: mappedAudioContainer.file.name,
            bound: BridgeMappingContainer(
                fileId: mappedAudioContainer.file.name,
                name: mappedAudioContainer.file.name
            ),
            choices: .listed(options: [
                BridgeSheetBindingOption(
                    fileId: mappedAudioContainer.file.name,
                    name: mappedAudioContainer.file.name,
                    offer: .offered
                ),
                BridgeSheetBindingOption(
                    fileId: "Album Title.mp3",
                    name: "Album Title.mp3",
                    offer: .refusedCodec(codec: "MP3")
                ),
            ])
        )

    static let infoLog = previewFile(
        name: "info.log",
        size: 6000
    )

    static let notesDocument = previewFile(
        name: "notes.txt",
        size: 1200
    )

    /// An image whose bytes do not decode: carried, never artwork.
    static let damagedFrontImage = previewFile(
        name: "front.png",
        size: 512
    )

    static let supplementalVideo = previewFile(
        name: "video.mkv",
        size: 24_000_000
    )

    static let previewLogDocuments = [
        "checksum.txt",
        "drive.txt",
        "read.txt",
        "verify.txt",
    ]
    .map {
        previewFile(
            name: $0,
            size: 6000,
            dirPrefix: "logs/"
        )
    }

    static let bridgeCandidateFiles = PreviewFolderFiles(
        fileMetadataIdentity: "cue-backed-preview-audio",
        files: [
            backImage,
            boundTrackSheet,
            mappedAudioContainer,
            coverImage,
            scanImage,
            infoLog,
            notesDocument,
            damagedFrontImage,
            supplementalVideo,
        ]
            + previewLogDocuments,
        coverFiles: [backImage, coverImage, scanImage],
        sourceAudio: .uniform(
            descriptor: BridgeSourceAudioDescriptor(
                layout: .cue,
                format: previewSourceAudioFormat
            )
        )
    )

    public static let releaseDetailBridge = PreviewPickedRelease(
        releaseId: "rel-123",
        source: .musicBrainz,
        title: "Album Title One",
        defaultCover: .local(file: previewArtFile("Front.png"))
    )

    /// Editor seed for the confirming shots — the raw release edit the
    /// prefetch's seed projects into.
    public static let confirmEditValues = editMetadataDraft()

    /// The tracks of `confirmEditValues`' form.
    static let confirmEditTracks = editMetadataTracks(trackCount: 9)

    /// Per-track audio candidate (nine FLAC files) plus one cover image, two
    /// documents, and a sheet describing nothing yet — the file-per-track
    /// counterpart to `bridgeCandidateFiles`.
    private static let trackAudioFiles: [PreviewCandidateFile] = (1...9)
        .map { (i: Int) -> PreviewCandidateFile in
            previewFile(
                name: "Track \(i).flac",
                size: UInt64(35_000_000 + i * 2_000_000)
            )
        }

    static let candidateFilesTracks = PreviewFolderFiles(
        fileMetadataIdentity: "file-backed-preview-audio",
        files: trackAudioFiles
            + [
                coverImage,
                infoLog,
                notesDocument,
                previewFile(
                    name: "Album.cue",
                    size: 1100
                ),
            ],
        coverFiles: [coverImage],
        sourceAudio: .uniform(
            descriptor: BridgeSourceAudioDescriptor(
                layout: .file,
                format: previewSourceAudioFormat
            )
        )
    )
}

extension BridgeSheetLine {
    /// The choices the line lists; none where a menu reads them.
    var listedOptions: [BridgeSheetBindingOption] {
        switch choices {
        case .listed(let options): options
        case .readOnOpen: []
        }
    }
}
