import Foundation

extension BridgePersonSource {
    /// The source's name on a menu line or a From line.
    public var name: String {
        bridgePersonSourceName(source: self)
    }
}
