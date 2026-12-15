import BaeKit
import BaeKitServices
import SwiftUI

/// Each launch problem as a danger notice: what failed and what to do next,
/// with the error behind its Details.
public struct LaunchProblemNotices: View {
    @CountsBody(LaunchProblemNotices.self)
    private var countsBody

    private let problems: LaunchProblems

    public init(_ problems: LaunchProblems) {
        self.problems = problems
    }

    public var body: some View {
        ForEach(problems.problems) { problem in
            MacNotice(
                title: problem.title,
                advice: problem.advice,
                error: problem.error
            )
        }
        .countsLayout(countsBody)
    }
}

private struct LaunchProblemsKey: EnvironmentKey {
    static let defaultValue = LaunchProblems.none
}

extension EnvironmentValues {
    /// What launch found wrong, for every screen of the run to show.
    public var launchProblems: LaunchProblems {
        get { self[LaunchProblemsKey.self] }
        set { self[LaunchProblemsKey.self] = newValue }
    }
}
