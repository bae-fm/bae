import BaeKit
import BaeKitViews
import SwiftUI

/// A sheet's buttons: the secondary ones, then the one primary button, on the
/// right. With a `lead`, that button sits on the left instead, for an action
/// beside the flow rather than a step of it ("New folder…", "Use my key
/// instead", Close beside Decline and Approve).
public struct MacSheetFooter<Lead: View, Trailing: View>: View {
    @CountsBody(MacSheetFooter.self)
    private var countsBody

    private let lead: Lead
    private let trailing: Trailing

    public init(
        @ViewBuilder lead: () -> Lead,
        @ViewBuilder trailing: () -> Trailing
    ) {
        self.lead = lead()
        self.trailing = trailing()
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        HStack(spacing: ThemeSpace.related) {
            lead
            Spacer()
            trailing
        }
        .themeText(.body)
        .padding(.top, ThemeSpace.inline)
        .containerValue(\.isBlockFooter, true)
    }
}

extension MacSheetFooter where Lead == EmptyView {
    public init(@ViewBuilder _ trailing: () -> Trailing) {
        self.init(lead: { EmptyView() }, trailing: trailing)
    }
}
