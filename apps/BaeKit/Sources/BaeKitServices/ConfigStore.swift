import BaeKit
import BaeKitStore
import SwiftUI

/// Mirrors core's live reads of preferences, saving and recorded storage.
/// The saving read updates each observable field when its value changes.
@Observable
public class ConfigStore {
    public var config: Config
    public private(set) var savePresets: [BridgeSavePreset]
    public private(set) var canDeleteSavePreset: Bool
    public private(set) var lastSavePreset: BridgeSavePreset
    public private(set) var filenamePattern: BridgeSaveFilenamePattern
    public private(set) var folderPattern: BridgeSaveFolderPattern
    public var recorded: BridgeRecordedStorage

    /// Where the library is stored, as core's recorded storage says.
    public var storage: BridgeStorageLocation? { recorded.location }

    /// This person's access as the library records it.
    public var storageAccess: BridgeMemberAccess? { recorded.access }

    public var syncs: Bool { storage != nil }

    /// Where the library is kept.
    public var home: LibraryHome { LibraryHome(storage) }

    /// Whether the person says where an import goes: to this device or to the
    /// library's home. The computer that keeps the library is both.
    public var choosesImportDestination: Bool {
        syncs && home != .thisComputer
    }

    public init(
        config: Config,
        saving: BridgeSaving,
        recorded: BridgeRecordedStorage
    ) {
        self.config = config
        savePresets = saving.savePresets
        canDeleteSavePreset = saving.canDeleteSavePreset
        lastSavePreset = saving.lastSavePreset
        filenamePattern = saving.filenamePattern
        folderPattern = saving.folderPattern
        self.recorded = recorded
    }

    public func applyConfigSnapshot(_ config: BridgeConfig) {
        self.config = Config(bridge: config)
    }

    public func applySavingSnapshot(_ saving: BridgeSaving) {
        savePresets = saving.savePresets
        canDeleteSavePreset = saving.canDeleteSavePreset
        lastSavePreset = saving.lastSavePreset
        filenamePattern = saving.filenamePattern
        folderPattern = saving.folderPattern
    }

    public func applyRecordedStorageSnapshot(_ recorded: BridgeRecordedStorage)
    {
        self.recorded = recorded
    }
}
