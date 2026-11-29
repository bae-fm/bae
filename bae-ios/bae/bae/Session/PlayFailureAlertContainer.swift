import BaeKit
import SwiftUI

/// Why playback last failed, as an alert over the whole screen wherever the
/// person is. Its OK clears the failure in core, so a later failure shows
/// again, even one with the same reason; a second failure while it shows
/// replaces the first.
struct PlayFailureAlertContainer: View {
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Playback.self)
    private var playback
    @Environment(SessionMessages.self)
    private var messages
    /// The person pressed OK and core has not cleared the failure yet.
    @State
    private var isClearing = false

    var body: some View {
        Group {
            if !isClearing, let failure = playbackStore.failure,
                let error = DisplayError(failure)
            {
                IosAlert(
                    Text(verbatim: error.line),
                    isPresented: Binding(
                        get: { true },
                        set: { if !$0 { dismiss() } }
                    ),
                    buttons: [IosAlertButton(Text("OK"), preferred: true)]
                ) {
                    if error.detail != nil {
                        IosErrorDetails(error.detailText)
                    }
                }
            }
        }
        .onChange(of: playbackStore.failure == nil) { _, cleared in
            if cleared { isClearing = false }
        }
    }

    private func dismiss() {
        isClearing = true
        let playback = playback
        messages.perform("dismiss the playback failure") {
            try await playback.dismissFailure()
        }
    }
}
