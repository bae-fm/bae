import BaeKit
import BaeKitStore
import SwiftUI

/// A saved name pattern and core's reason if it cannot make a name.
public struct SaveNamePattern<Piece: Equatable>: Equatable {
    public let pieces: [Piece]
    public let error: BridgeNamePatternError?

    public init(pieces: [Piece], error: BridgeNamePatternError?) {
        self.pieces = pieces
        self.error = error
    }
}

/// Mirrors core's live reads of preferences, saving and recorded storage.
/// The saving read updates each observable field when its value changes.
@Observable
public class ConfigStore {
    public var config: Config
    public private(set) var savePresets: [BridgeSavePreset]
    public private(set) var lastSavePreset: BridgeSavePreset
    public private(set) var filenamePattern:
        SaveNamePattern<BridgeSaveFilenamePiece>
    public private(set) var folderPattern:
        SaveNamePattern<BridgeSaveFolderPiece>
    public var recorded: BridgeRecordedStorage

    /// Where the library is stored, as core's recorded storage says.
    public var storage: BridgeStorageLocation? { recorded.location }

    /// This person's access as the library records it.
    public var storageAccess: BridgeMemberAccess? { recorded.access }

    public var syncs: Bool { storage != nil }

    public init(
        config: Config,
        saving: BridgeSaving,
        recorded: BridgeRecordedStorage
    ) {
        self.config = config
        savePresets = saving.savePresets
        lastSavePreset = saving.lastSavePreset
        filenamePattern = SaveNamePattern(
            pieces: saving.filenamePieces,
            error: saving.filenamePatternError
        )
        folderPattern = SaveNamePattern(
            pieces: saving.folderPieces,
            error: saving.folderPatternError
        )
        self.recorded = recorded
    }

    public func applyConfigSnapshot(_ config: BridgeConfig) {
        self.config = Config(bridge: config)
    }

    public func applySavingSnapshot(_ saving: BridgeSaving) {
        let filename = SaveNamePattern(
            pieces: saving.filenamePieces,
            error: saving.filenamePatternError
        )
        let folder = SaveNamePattern(
            pieces: saving.folderPieces,
            error: saving.folderPatternError
        )
        if savePresets != saving.savePresets {
            savePresets = saving.savePresets
        }
        if lastSavePreset != saving.lastSavePreset {
            lastSavePreset = saving.lastSavePreset
        }
        if filenamePattern != filename { filenamePattern = filename }
        if folderPattern != folder { folderPattern = folder }
    }

    public func applyRecordedStorageSnapshot(_ recorded: BridgeRecordedStorage)
    {
        self.recorded = recorded
    }
}
