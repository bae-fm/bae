import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The side pause over the open library while playback waits at the end of
/// a side or disc, until the person answers it.
public struct IosSidePauseContainer: View {

    public init() {}
    @CountsBody(IosSidePauseContainer.self)
    private var countsBody

    @Environment(PlaybackStore.self)
    private var playbackStore

    public var body: some View {
        Group {
            if let prompt = playbackStore.presentedSidePausePrompt {
                SidePausePrompt(prompt: prompt)
                    .id(prompt.id)
            }
        }
        .countsLayout(countsBody)
    }
}

/// One prompt and its answer: the switch starts on because the prompt only
/// shows while the pause between sides is on, and the setting is written
/// only when the person answers.
private struct SidePausePrompt: View {
    @CountsBody(SidePausePrompt.self)
    private var countsBody

    let prompt: BridgeSidePausePrompt

    @Environment(Playback.self)
    private var playback
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.commandCount)
    private var commandCount

    @State
    private var keepPausing = true

    var body: some View {
        IosSidePause(
            title: prompt.title(),
            countdown: prompt.countdown,
            switchLabel: prompt.keepPausingLabel(),
            keepPausing: $keepPausing,
            onAnswer: answer
        )
        .countsLayout(countsBody)
    }

    private func answer(play: Bool) {
        playbackStore.dismissSidePausePrompt(prompt)
        let keepPausing = keepPausing
        // The answer plays or closes whether or not the setting's write
        // fails, so a failure shows with no Retry.
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await playback.answerSidePausePrompt(keepPausing: keepPausing, play: play)
            }
            catch {
                messages.show(error)
            }
        }
    }
}
