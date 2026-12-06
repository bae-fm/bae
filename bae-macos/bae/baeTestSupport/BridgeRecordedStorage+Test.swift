import BaeKit

@testable import bae

extension BridgeRecordedStorage {
    /// The storage of a freshly opened library in a test: none unless a test
    /// names it.
    static func test(
        storage: BridgeStorageLocation? = nil
    ) -> BridgeRecordedStorage {
        BridgeRecordedStorage(location: storage, access: nil)
    }
}
