import BaeKit
import Foundation

/// One action the selection or one row's menu offers, the number shown
/// beside it, and whether it can run now. Core sends these for the pane a
/// selection opens and for the list's menu.
public struct ImportCandidateActionOffer: Identifiable, Sendable {
    public let action: BridgeCandidateAction
    /// The number shown beside the action: how many rows it runs on.
    public let applicable: Int
    public let enabled: Bool
    /// The group the action is listed in.
    public let group: BridgeCandidateActionGroup
    /// The row a row's menu offers the action for; absent when the selection
    /// offers it.
    public let rowKey: Data?
    public var id: BridgeCandidateAction { action }

    /// One of core's offers, for the row at `rowKey` or, with none, for the
    /// selection.
    public init(_ offer: BridgeSelectionOffer, rowKey: Data?) {
        action = offer.action
        applicable = Int(offer.count)
        enabled = offer.enabled
        group = offer.group
        self.rowKey = rowKey
    }

    /// What the selection offers, as core's summary of it says.
    public static func selection(
        _ summary: BridgeSelectionSummary
    ) -> [ImportCandidateActionOffer] {
        summary.offers.map { ImportCandidateActionOffer($0, rowKey: nil) }
    }
}
