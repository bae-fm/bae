import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// What launch found wrong that no library changes, as a danger notice each,
/// whose Details shows the error (`onDetails`): an open library lists them
/// in its Activity sheet instead.
public struct LaunchProblemNotices: View {
    @CountsBody(LaunchProblemNotices.self)
    private var countsBody

    let problems: LaunchProblems
    let onDetails: (DisplayError) -> Void

    public init(
        problems: LaunchProblems,
        onDetails: @escaping (DisplayError) -> Void
    ) {
        self.problems = problems
        self.onDetails = onDetails
    }

    public var body: some View {
        Group {
            if !problems.problems.isEmpty {
                VStack(spacing: ThemeSpace.related) {
                    ForEach(problems.problems) { problem in
                        IosNotice(
                            Text(verbatim: problem.title),
                            subtitle: problem.advice.map { Text(verbatim: $0) },
                            tone: .danger,
                            primary: IosNoticeButton(label: Text("Details")) {
                                onDetails(problem.error)
                            }
                        )
                    }
                }
                .padding(.horizontal, ThemeSpace.edge)
                .padding(.vertical, ThemeSpace.related)
            }
        }
        .countsLayout(countsBody)
    }
}
