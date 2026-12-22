import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI
import os.log

private let logger = Logger.bae("PlayFailureAlertContainer")

/// Why playback last failed, as an alert over the whole screen wherever the
/// person is. Its OK clears the failure in core, so a later failure shows
/// again, even one with the same reason; a second failure while it shows
/// replaces the first. When core can't clear it, the session's alert says
/// why over this one, which shows again so its OK can try once more. An
/// AirPlay speaker that no longer accepts this device gets Could not play on
/// the receiver, with Pair again…, which plays on the speaker again and so
/// asks for its code, and Cancel.
struct PlayFailureAlertContainer: View {
    @CountsBody(PlayFailureAlertContainer.self)
    private var countsBody

    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Playback.self)
    private var playback
    @Environment(CastStart.self)
    private var castStart
    @Environment(SessionMessages.self)
    private var messages
    /// The person pressed OK and core has not cleared the failure yet.
    @Environment(\.commandCount)
    private var commandCount
    @State
    private var isClearing = false
    /// The clear that OK started.
    @State
    private var clearing: Task<Void, Never>?

    var body: some View {
        Group {
            if !isClearing, let failure = playbackStore.failure,
                let error = DisplayError(failure)
            {
                if case .audioOutput(.airPlayPairingLost(let receiver)) = failure {
                    IosAlert(
                        Text("Could not play on the receiver"),
                        message: Text(verbatim: error.line),
                        isPresented: isPresented,
                        buttons: [
                            IosAlertButton(Text("Cancel")),
                            IosAlertButton(Text("Pair again…"), preferred: true) {
                                castStart.cast(to: receiver)
                            },
                        ]
                    )
                }
                else {
                    IosAlert(
                        Text(verbatim: error.line),
                        isPresented: isPresented,
                        buttons: [IosAlertButton(Text("OK"), preferred: true)]
                    ) {
                        if let detail = error.detail {
                            IosErrorDetails(detail)
                        }
                    }
                }
            }
        }
        .onChange(of: playbackStore.failure == nil) { _, cleared in
            if cleared { isClearing = false }
        }
        .onDisappear { clearing?.cancel() }
        .countsLayout(countsBody)
    }

    private var isPresented: Binding<Bool> {
        Binding(
            get: { true },
            set: { if !$0 { dismiss() } }
        )
    }

    private func dismiss() {
        isClearing = true
        clearing?.cancel()
        clearing = UnansweredCommand.task(counting: commandCount) {
            do {
                try await playback.dismissFailure()
            }
            catch is CancellationError {
                return
            }
            catch {
                logger.error(
                    "Failed to dismiss the playback failure: \(String(reflecting: error))"
                )
                isClearing = false
                messages.show(error)
            }
        }
    }
}
