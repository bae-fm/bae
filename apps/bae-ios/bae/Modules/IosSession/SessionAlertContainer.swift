import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosPeople
import IosServices
import SwiftUI

/// The session's message as an alert over the whole screen: a failure, with
/// Retry when making the same call again can get past it and its causes to
/// copy; a bug, which asks for the causes in a bug report; how many tracks an
/// add put in the queue; a problem the Activity sheet lists; or what a removed
/// device's cut-off leaves to do.
struct SessionAlertContainer: View {
    @CountsBody(SessionAlertContainer.self)
    private var countsBody

    @Environment(SessionMessages.self)
    private var messages
    @Environment(Sync.self)
    private var sync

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
        case .cutOff(let step):
            DeviceCutOffAlert(
                step,
                isPresented: isPresented,
                confirmCutOff: confirmCutOff
            )
        }
    }

    private func confirmCutOff(_ device: UInt64) {
        let (sync, messages) = (sync, messages)
        messages.perform("confirm a device cut off") {
            if let step = try await sync.confirmDeviceCutOffLeavingStep(device) {
                messages.show(step)
            }
        }
    }
}
