import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("LibraryLifecycleScreens")

/// A notice that fills the screen, centred, as a failed open or a recovery
/// shows it, with Details over its error when it has one.
private struct NoticeScreen: View {
    let notice: IosNotice
    @Binding
    var details: DisplayError?

    var body: some View {
        IosScreen {
            notice
                .padding(.vertical, ThemeSpace.page)
                .padding(.horizontal, ThemeSpace.edge)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .failureAlert($details)
    }
}

/// What stopped the app getting further: bae could not start, could not
/// list this iPhone's libraries, or a library did not open. A listing or an
/// open offers Retry when making the same call again can get past the
/// failure, and Details shows the causes.
struct FailedScreen: View {
    let failure: ScreenFailure
    let onRetry: () -> Void

    @State
    private var details: DisplayError?

    var body: some View {
        NoticeScreen(
            notice: IosNotice(
                Text(verbatim: failure.step.title),
                subtitle: advice.map { Text(verbatim: $0) },
                tone: .danger,
                look: .centered,
                primary: retry,
                secondary: failure.error.map { error in
                    IosNoticeButton(label: Text("Details")) { details = error }
                }
            ),
            details: $details
        )
    }

    /// What to do next, except after a failed open, which offers Retry in
    /// place of opening bae again.
    private var advice: String? {
        if case .libraryOpen = failure.step { return nil }
        return failure.step.advice
    }

    private var retry: IosNoticeButton? {
        guard failure.error?.offersRetry == true else { return nil }
        switch failure.step {
        case .libraryOpen, .libraryList:
            return IosNoticeButton(label: Text("Retry"), action: onRetry)
        case .startup, .deviceReset, .removal:
            return nil
        }
    }
}

/// bae can't open this iPhone's copy of the library, and only a device reset
/// fixes it: Reset from cloud… asks first, with the reset's warning. After a
/// failed open, the notice says the library did not open and that its data
/// is wrong. When a reset fails, the notice names the failed step instead,
/// and Retry resets again without the warning the person already accepted.
/// Preparing the reset reads this iPhone's state and can fail, which shows
/// as a failed reset does.
struct ResetOfferedScreen: View {
    let libraryId: String
    let failure: ScreenFailure?
    let prepare: () throws -> BridgeDeviceReset
    let onReset: (BridgeDeviceReset) -> Void

    @State
    private var offered: BridgeDeviceReset?
    @State
    private var prepareFailure: ScreenFailure?
    @State
    private var details: DisplayError?

    var body: some View {
        NoticeScreen(notice: notice, details: $details)
            .confirmationDialog(
                Text("Reset from cloud?"),
                isPresented: Binding(
                    get: { offered != nil },
                    set: { if !$0 { offered = nil } }
                ),
                titleVisibility: .visible,
                presenting: offered
            ) { reset in
                Button(role: .destructive) {
                    offered = nil
                    onReset(reset)
                } label: {
                    Text("Reset")
                }
            } message: { _ in
                Text(verbatim: localizedCoreString(bridgeRecoveryLines().resetWarning))
            }
    }

    private var notice: IosNotice {
        let shown = prepareFailure ?? failure
        let offer = IosNoticeButton(label: Text("Reset from cloud…")) {
            prepared { offered = $0 }
        }
        let detailsButton = shown?.error
            .map { error in
                IosNoticeButton(label: Text("Details")) { details = error }
            }
        switch shown?.step {
        case .deviceReset:
            return IosNotice(
                Text(verbatim: FailedStep.deviceReset.title),
                tone: .danger,
                look: .centered,
                primary: shown?.error?.offersRetry == true
                    ? IosNoticeButton(label: Text("Retry")) {
                        prepared(then: onReset)
                    } : nil,
                secondary: detailsButton
            )
        case .libraryOpen:
            return IosNotice(
                Text(verbatim: FailedStep.libraryOpen(libraryId: libraryId).title),
                subtitle: Text("Something is wrong with this library’s data."),
                tone: .danger,
                look: .centered,
                primary: offer,
                secondary: detailsButton
            )
        case .startup, .libraryList, .removal, nil:
            return IosNotice(
                Text(
                    verbatim: localizedCoreString(
                        bridgeRecoveryLines().deviceResetRequired
                    )
                ),
                tone: .danger,
                look: .centered,
                primary: offer
            )
        }
    }

    /// Run `then` on the prepared reset; a failed preparation replaces the
    /// screen's failure.
    private func prepared(then: (BridgeDeviceReset) -> Void) {
        prepareFailure = nil
        do {
            then(try prepare())
        }
        catch {
            logger.error(
                "Preparing the reset of \(libraryId) failed: \(String(reflecting: error))"
            )
            prepareFailure = DisplayError(error)
                .map {
                    ScreenFailure(step: .deviceReset, error: $0)
                }
        }
    }
}

/// A reset of this iPhone's copy stopped partway, and finishing it failed;
/// finishing tries again from what core kept, without the warning the
/// person already accepted. With no failure, the screen says the reset
/// didn't finish.
struct ResetUnfinishedScreen: View {
    let failure: ScreenFailure?
    let onFinish: () -> Void

    @State
    private var details: DisplayError?

    var body: some View {
        let finish = IosNoticeButton(
            label: Text("Finish reset from cloud"),
            action: onFinish
        )
        NoticeScreen(
            notice: failure.map { failure in
                IosNotice(
                    Text(verbatim: failure.step.title),
                    tone: .danger,
                    look: .centered,
                    primary: finish,
                    secondary: failure.error.map { error in
                        IosNoticeButton(label: Text("Details")) { details = error }
                    }
                )
            }
                ?? IosNotice(
                    Text(
                        verbatim: localizedCoreString(
                            bridgeRecoveryLines().resetUnfinished
                        )
                    ),
                    tone: .warning,
                    look: .centered,
                    primary: finish
                ),
            details: $details
        )
    }
}

/// Removing a library from this iPhone stopped partway, after this iPhone
/// began leaving it; finishing removes it. Cancel leaves it waiting.
struct DeletionUnfinishedScreen: View {
    let failure: ScreenFailure?
    let onFinish: () -> Void
    let onLeave: () -> Void

    @State
    private var details: DisplayError?

    var body: some View {
        IosScreen {
            VStack(spacing: ThemeSpace.section) {
                IosNotice(
                    Text(
                        verbatim: localizedCoreString(
                            bridgeRecoveryLines().deletionUnfinished
                        )
                    ),
                    tone: .warning,
                    look: .centered,
                    primary: IosNoticeButton(
                        label: Text("Finish removing this library"),
                        action: onFinish
                    ),
                    secondary: IosNoticeButton(label: Text("Cancel"), action: onLeave)
                )
                if let failure, let error = failure.error {
                    IosNotice(
                        Text(verbatim: failure.step.title),
                        subtitle: Text(verbatim: error.line),
                        tone: .danger,
                        primary: error.detail == nil
                            ? nil
                            : IosNoticeButton(label: Text("Details")) {
                                details = error
                            }
                    )
                }
            }
            .padding(.vertical, ThemeSpace.page)
            .padding(.horizontal, ThemeSpace.edge)
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .failureAlert($details)
    }
}

/// A library left its store, but deleting this iPhone's files for it
/// failed; Retry finishes deleting them when core says a second attempt can
/// succeed. The library already left its store, so there is nothing to
/// reset from the cloud.
struct RemovalIncompleteScreen: View {
    let error: DisplayError?
    let onRetry: () -> Void

    @State
    private var details: DisplayError?

    var body: some View {
        NoticeScreen(
            notice: IosNotice(
                Text(verbatim: FailedStep.removal.title),
                tone: .danger,
                look: .centered,
                primary: error?.offersRetry == false
                    ? nil
                    : IosNoticeButton(label: Text("Retry"), action: onRetry),
                secondary: error.map { error in
                    IosNoticeButton(label: Text("Details")) { details = error }
                }
            ),
            details: $details
        )
    }
}

/// What launch found wrong that no library changes, as a danger notice each,
/// whose Details shows the error (`onDetails`): an open library lists them
/// in its Activity sheet instead.
struct LaunchProblemNotices: View {
    let problems: LaunchProblems
    let onDetails: (DisplayError) -> Void

    var body: some View {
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
}
