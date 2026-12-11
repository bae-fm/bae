import BaeKit
import BaeKitViews
import SwiftUI

/// What the Activity sheet shows under its bar: Needs attention, with a row
/// for each problem (`problems`); then Transfers, with a line for each
/// transfer (`transfers`); or, with neither, Everything is up to date.
public struct IosActivity<Problems: View, Transfers: View>: View {
    @CountsBody(IosActivity.self)
    private var countsBody

    private let problems: Problems
    private let transfers: Transfers

    public init(
        @ViewBuilder problems: () -> Problems,
        @ViewBuilder transfers: () -> Transfers
    ) {
        self.problems = problems()
        self.transfers = transfers()
    }

    public var body: some View {
        Group(subviews: problems) { problemRows in
            Group(subviews: transfers) { transferLines in
                if problemRows.isEmpty, transferLines.isEmpty {
                    IosContentUnavailable(
                        Text(verbatim: localizedCoreString("core.activity.idle"))
                    )
                }
                else {
                    ScrollView {
                        VStack(spacing: 0) {
                            if !problemRows.isEmpty {
                                IosSection(
                                    Text(verbatim: localizedCoreString("core.activity.attention"))
                                ) {
                                    IosList { cells(problemRows) }
                                }
                            }
                            if !transferLines.isEmpty {
                                IosSection(Text("Transfers")) {
                                    IosList { cells(transferLines) }
                                }
                            }
                        }
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func cells(_ rows: SubviewsCollection) -> some View {
        ForEach(rows) { row in
            row
                .padding(.vertical, ThemeSpace.fieldInset)
                .padding(.horizontal, ThemeSpace.edge)
        }
    }
}
