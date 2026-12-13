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

    /// The SF Symbol of the receiver's protocol.
    public var symbol: String {
        switch self {
        case .cast: "hifispeaker"
        case .airPlay: "airplayvideo"
        case .dlna: "tv"
        }
    }
}
