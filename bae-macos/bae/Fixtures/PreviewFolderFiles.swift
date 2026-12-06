import BaeKit
import Foundation

/// What a fixture folder holds, which the boards and the shots draw as the
/// folder's files, the covers its picker offers and the audio they summarize.
/// Core's reads return none of this as one value: the boards build the parts
/// of a candidate's draft from it.
struct PreviewFolderFiles {
    var fileMetadataIdentity: String
    var files: [PreviewCandidateFile]
    var coverFiles: [PreviewCandidateFile]
    var sourceAudio: BridgeSourceAudioSummary?
}

/// One file of a fixture folder, with its role.
struct PreviewCandidateFile {
    var file: PreviewFileInfo
    var role: PreviewFileRole
}

struct PreviewFileInfo {
    var name: String
    var size: UInt64
    /// The name without its directory, such as `front.jpg`.
    var fileName: String
    var audioFormat: BridgeAudioFormat?
}

/// The job a fixture file has in its folder.
enum PreviewFileRole {
    case audio
    case trackSheet(trackCount: UInt32)
    case artwork
    case damagedImage
    case document
    case other

    var isAudio: Bool {
        if case .audio = self { return true }
        return false
    }
}

extension BridgeFolderCandidate {
    /// A fixture folder over the files `files` describes.
    init(
        parts: [BridgeReleasePart],
        candidateKey: Data,
        folderPath: Data,
        sourceFolderName: String,
        watchedFolderPath: Data,
        files: PreviewFolderFiles,
        skipped: Bool
    ) {
        self.init(
            parts: parts,
            candidateKey: candidateKey,
            folderPath: folderPath,
            sourceFolderName: sourceFolderName,
            watchedFolderPath: watchedFolderPath,
            fileMetadataIdentity: files.fileMetadataIdentity,
            skipped: skipped
        )
    }
}
