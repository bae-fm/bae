import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// What a row's menu acts on: that row alone, or the selection it is part of.
struct CandidateActionMenu {
    let offers: [ImportCandidateActionOffer]
    /// Whether the menu is a selection's rather than one row's.
    let isSelection: Bool

    static let empty = CandidateActionMenu(offers: [], isSelection: false)
}

/// What a row's menu offers, in core's order, with a divider between groups, as
/// the pane a selection opens lists them. One row's menu names its actions for
/// that row; a selection's names each with how many folders it applies to.
///
/// `menu` is asked for in this view's body, which a context menu evaluates
/// when it opens rather than when the row it hangs off is drawn.
struct CandidateActionMenuItems: MacMenuPart {
    let menu: () -> CandidateActionMenu
    let onPerform: (ImportCandidateActionOffer) -> Void

    var entries: [MacMenuEntry] {
        let menu = menu()
        var entries: [MacMenuEntry] = []
        for (index, offer) in menu.offers.enumerated() {
            if index > 0, offer.group != menu.offers[index - 1].group {
                entries.append(.divider)
            }
            entries.append(
                .item(
                    MacMenuItem(
                        verbatim: title(offer, in: menu),
                        disabled: !offer.enabled
                    ) { onPerform(offer) }
                )
            )
        }
        return entries
    }

    private func title(
        _ offer: ImportCandidateActionOffer,
        in menu: CandidateActionMenu
    ) -> String {
        guard menu.isSelection else { return offer.action.rowLabel }
        return offer.action.label(count: offer.applicable)
    }
}
