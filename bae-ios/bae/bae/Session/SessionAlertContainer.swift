import BaeKit
import BaeKitViews
import SwiftUI

/// The session's message as an alert over the whole screen: a failure, with
/// Retry when making the same call again can get past it and its causes to
/// copy; a bug, which asks for the causes in a bug report; how many tracks an
/// add put in the queue; or a problem the Activity sheet lists.
struct SessionAlertContainer: View {
    @CountsBody(SessionAlertContainer.self)
    private var countsBody

    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        Group {
            if let shown = messages.shown {
                alert(shown)
            }
        }
        .countsLayout(countsBody)
    }

    private var isPresented: Binding<Bool> {
        Binding(
            get: { messages.shown != nil },
            set: { if !$0 { messages.dismiss() } }
        )
    }

    @ViewBuilder
    private func alert(_ message: SessionMessage) -> some View {
        switch message {
        case .failure(let error, let retry):
            FailureAlert(error, retry: retry, isPresented: isPresented)
        case .added(let count):
            IosAlert(
                Text("Added \(count) tracks to queue"),
                isPresented: isPresented,
                buttons: [IosAlertButton(Text("OK"), preferred: true)]
            )
        case .problem(let problem):
            IosAlert(
                Text(verbatim: problem.title),
                message: problem.advice.map { Text(verbatim: $0) },
                isPresented: isPresented,
                buttons: [IosAlertButton(Text("OK"), preferred: true)]
            ) {
                IosErrorDetails(problem.error.detailText)
            }
        }
    }
}

extension DisplayError {
    /// The causes a notice's details show: the category's line, then the
    /// detail when there is one.
    var detailText: String {
        guard let detail else { return line }
        return "\(line)\n\(detail)"
    }
}
