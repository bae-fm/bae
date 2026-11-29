import Foundation

extension BridgeRendererKind {
    /// The kind by its product's name, the same in every language.
    public var productName: String {
        switch self {
        case .cast: "Chromecast"
        case .airPlay: "AirPlay"
        case .dlna: "UPnP"
        }
    }
}
