import BaeKit
import BaeKitStore
import SwiftUI

/// Mirror of core's library configuration, one property for each live read
/// the settings screens run: the preferences (`config`), how this device
/// saves (`saving`) and the recorded storage (`recorded`). Each value stream
/// writes only its own property, and a view that reads one of them is
/// redrawn only when that one changes.
@Observable
public class ConfigStore {
    public var config: Config
    public var saving: BridgeSaving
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
        self.saving = saving
        self.recorded = recorded
    }

    public func applyConfigSnapshot(_ config: BridgeConfig) {
        self.config = Config(bridge: config)
    }

    public func applySavingSnapshot(_ saving: BridgeSaving) {
        self.saving = saving
    }

    public func applyRecordedStorageSnapshot(_ recorded: BridgeRecordedStorage)
    {
        self.recorded = recorded
    }
}
