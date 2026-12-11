import BaeKit
import SwiftUI

/// Presentation strings for a signal, all derived from the pre-shaped fields
/// core sends. Kept as a caseless namespace so the ledger's group labels and the
/// notes closing a result list word a signal the same way.
public enum SignalBadgeStyle {
    /// The identifying signals, as a failure line or the
    /// run's lookup row name them.
    public enum Signal {
        case discId
        case barcode
        case catalog
        case isrc
    }

    /// The signal's name on its own — a row label.
    public static func label(for kind: Signal) -> String {
        switch kind {
        case .discId: String(localized: "Disc ID")
        case .barcode: String(localized: "Barcode")
        case .catalog: String(localized: "Catalog")
        case .isrc: String(localized: "ISRC")
        }
    }

    /// The signal's name inside a sentence — "Discogs barcode results are
    /// missing from this list." A proper noun keeps its capitals; the rest
    /// are common nouns.
    public static func sentenceLabel(for kind: Signal) -> String {
        switch kind {
        case .discId: String(localized: "Disc ID")
        case .barcode: String(localized: "barcode")
        case .catalog: String(localized: "catalog number")
        case .isrc: String(localized: "ISRC")
        }
    }

    /// The same, for a step a provider was asked: the identifiers, or the
    /// title the run searched by.
    public static func sentenceLabel(for step: BridgeLookupStep) -> String {
        switch step {
        case .discId: sentenceLabel(for: Signal.discId)
        case .barcode: sentenceLabel(for: Signal.barcode)
        case .catalog: sentenceLabel(for: Signal.catalog)
        case .isrc: sentenceLabel(for: Signal.isrc)
        case .titleSearch: String(localized: "title search")
        case .pressing: String(localized: "pressing lookup")
        }
    }
}
