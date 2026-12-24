import BaeKit
import Foundation

/// The text pools extracted from one candidate's files, which feed the search
/// form's autocomplete.
public struct Signals: Equatable, Sendable {
    public let text: BridgeTextSignal

    public init(bridge: BridgeSignals) {
        text = bridge.text
    }
}

extension BridgeTextSignal {
    /// The catalog numbers, for the catalog-search autocomplete.
    public var catalogValues: [String] {
        switch self {
        case .scanning(let catalogs, _),
            .settled(let catalogs, _):
            catalogs
        case .failed:
            []
        }
    }

    public var freeText: [String] {
        switch self {
        case .scanning(_, let freeText),
            .settled(_, let freeText):
            freeText
        case .failed:
            []
        }
    }

    public var isScanning: Bool {
        if case .scanning = self {
            return true
        }
        return false
    }
}
