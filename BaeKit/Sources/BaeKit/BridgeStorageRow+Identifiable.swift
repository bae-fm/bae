import Foundation

extension BridgeStorageRow: Identifiable {
    public var id: String {
        release.id
    }
}
