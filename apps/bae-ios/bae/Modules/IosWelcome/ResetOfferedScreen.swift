import BaeKit
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("ResetOfferedScreen")

/// bae can't open this iPhone's copy of the library, and only a device reset
/// fixes it: Reset from cloud… asks first, with the reset's warning. After a
/// failed open, the notice says the library did not open and that its data
/// is wrong. When a reset fails, the notice names the failed step instead,
/// and Retry resets again without the warning the person already accepted.
/// Preparing the reset reads this iPhone's state and can fail, which shows
/// as a failed reset does.
public struct ResetOfferedScreen: View {
    @CountsBody(ResetOfferedScreen.self)
    private var countsBody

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

    public init(
        libraryId: String,
        failure: ScreenFailure?,
        prepare: @escaping () throws -> BridgeDeviceReset,
        onReset: @escaping (BridgeDeviceReset) -> Void
    ) {
        self.libraryId = libraryId
        self.failure = failure
        self.prepare = prepare
        self.onReset = onReset
    }

    public var body: some View {
        NoticeScreen(notice: notice, details: $details)
            .countsLayout(countsBody)
    }

    private var notice: IosNotice {
        let shown = prepareFailure ?? failure
        let offer = IosNoticeButton(
            label: Text("Reset from cloud…"),
            confirmation: .reset($offered, onReset: onReset)
        ) {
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
        case .startup, .secureStorage, .libraryList, .removal, nil:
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

extension IosConfirmation {
    /// The question a reset asks while `offered` holds a prepared reset:
    /// Reset from cloud?, the reset's warning, and Reset, which runs
    /// `onReset`.
    public static func reset(
        _ offered: Binding<BridgeDeviceReset?>,
        onReset: @escaping (BridgeDeviceReset) -> Void
    ) -> IosConfirmation {
        // The question shows only while a reset is offered, so Reset runs
        // the reset it was drawn for.
        let reset = offered.wrappedValue
        return IosConfirmation(
            Text("Reset from cloud?"),
            message: Text(verbatim: localizedCoreString(bridgeRecoveryLines().resetWarning)),
            confirm: Text("Reset"),
            isPresented: Binding(
                get: { offered.wrappedValue != nil },
                set: { if !$0 { offered.wrappedValue = nil } }
            )
        ) {
            offered.wrappedValue = nil
            if let reset {
                onReset(reset)
            }
        }
    }
}
