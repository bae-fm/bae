#if canImport(AppKit)
    import AppKit
    import BaeKit
    import BaeKitServices
    import BaeKitStore
    import SwiftUI

    /// The prompt core raises when playback pauses at the end of a side or disc,
    /// drawn as a card because a system alert cannot hold its checkbox.
    public struct MacSidePauseContainer: ViewModifier {
        @Environment(PlaybackStore.self)
        private var playbackStore

        /// Shows a failed write of the pause-between-sides setting.
        let showError: @MainActor (any Error) -> Void

        public func body(content: Content) -> some View {
            content
                .disabled(playbackStore.presentedSidePausePrompt != nil)
                .overlay(alignment: .top) {
                    if let prompt = playbackStore.presentedSidePausePrompt {
                        SidePausePromptCard(
                            prompt: prompt,
                            showError: showError
                        )
                        .id(prompt.id)
                    }
                }
        }
    }

    /// The card's state and its answer: the box starts checked because the prompt
    /// only appears while the setting is on, and the setting is written only when
    /// the prompt is answered.
    private struct SidePausePromptCard: View {
        @CountsBody(SidePausePromptCard.self)
        private var countsBody

        let prompt: BridgeSidePausePrompt
        let showError: @MainActor (any Error) -> Void

        @Environment(Playback.self)
        private var playback
        @Environment(PlaybackStore.self)
        private var playbackStore
        @Environment(\.commandCount)
        private var commandCount

        @State
        private var keepPausing = true

        var body: some View {
            MacSidePause(
                prompt: prompt,
                keepPausing: $keepPausing,
                onAnswer: answer
            )
            .countsLayout(countsBody)
        }

        private func answer(play: Bool) {
            playbackStore.dismissSidePausePrompt(prompt)
            let keepPausing = keepPausing
            UnansweredCommand.task(counting: commandCount) {
                do {
                    try await playback.answerSidePausePrompt(
                        keepPausing: keepPausing,
                        play: play
                    )
                }
                catch {
                    showError(error)
                }
            }
        }
    }

    /// The prompt as drawn: the card over the scrim, with the box's state and the
    /// answer given to it.
    public struct MacSidePause: View {
        @CountsBody(MacSidePause.self)
        private var countsBody

        private static let width: CGFloat = 500

        let prompt: BridgeSidePausePrompt
        @Binding
        var keepPausing: Bool
        /// Answers the prompt: `true` plays, `false` closes it.
        let onAnswer: (_ play: Bool) -> Void

        @FocusState
        private var focused: Bool

        public init(
            prompt: BridgeSidePausePrompt,
            keepPausing: Binding<Bool>,
            onAnswer: @escaping (_ play: Bool) -> Void
        ) {
            self.prompt = prompt
            _keepPausing = keepPausing
            self.onAnswer = onAnswer
        }

        public var body: some View {
            // The card hangs from the top of the window over the scrim, which
            // takes the tap that closes it.
            ZStack(alignment: .top) {
                MacScrim()
                    .contentShape(Rectangle())
                    .onTapGesture { onAnswer(false) }

                card
            }
            .countsLayout(countsBody)
        }

        private var card: some View {
            VStack(alignment: .leading, spacing: ThemeSpace.group) {
                Text(verbatim: prompt.title())
                    .themeText(.heading)
                Text(
                    verbatim: localizedCoreString("core.playback.pause.message")
                )
                .themeText(.body)
                .foregroundStyle(Theme.textSecondary)
                .fixedSize(horizontal: false, vertical: true)
                if let countdown = prompt.countdown {
                    SidePauseCountdownLine(countdown: countdown)
                }

                MacCheckbox(isOn: $keepPausing) {
                    Text(verbatim: prompt.keepPausingLabel())
                }
                // Unchecking turns the setting off, which also ends these
                // prompts, so the card says where to turn it back on.
                if !keepPausing {
                    Text("You can turn this back on in Settings › Playback.")
                        .themeText(.body)
                        .foregroundStyle(Theme.textSecondary)
                        .fixedSize(horizontal: false, vertical: true)
                }

                HStack(spacing: ThemeSpace.related) {
                    Spacer()
                    MacButton("Close") { onAnswer(false) }
                        .keyboardShortcut(.cancelAction)

                    MacButton("Play", kind: .primary) { onAnswer(true) }
                        .keyboardShortcut(.defaultAction)
                }
                .padding(.top, ThemeSpace.related)
            }
            .padding(ThemeSpace.section)
            .frame(width: Self.width, alignment: .leading)
            .sheetFace()
            .focusable()
            .focusEffectDisabled()
            .focused($focused)
            .onKeyPress(.escape) {
                onAnswer(false)
                return .handled
            }
            .onAppear { focused = true }
            // One modal element, named by the title, that holds the card's
            // controls. It comes after the focus modifiers: under them, the
            // group's box is only the checkbox.
            .accessibilityPanel(Text(verbatim: prompt.title()))
            .accessibilityAddTraits(.isModal)
        }
    }

    /// The countdown line, redrawn as each second before core's deadline runs out;
    /// core, not this view, starts the next side or disc.
    private struct SidePauseCountdownLine: View {
        @CountsBody(SidePauseCountdownLine.self)
        private var countsBody

        let countdown: BridgeCountdown

        var body: some View {
            CountdownTimeline(countdown) { line in
                CountdownLineLabel(countdown: countdown, line: line)
                    // The label's width is its countdown's.
                    .id(countdown)
                    .accessibilityAddTraits(.updatesFrequently)
            }
            .countsLayout(countsBody)
        }
    }

    /// The countdown's line in a label that ticks, as wide as the widest line the
    /// countdown has left to show, so that a new second draws the label again and
    /// lays out nothing.
    private struct CountdownLineLabel: NSViewRepresentable {
        let countdown: BridgeCountdown
        let line: String

        func makeNSView(context: Context) -> TickingLabel {
            let font = ThemeText.strong.tabularNSFont
            func width(_ text: String) -> CGFloat {
                (text as NSString).size(withAttributes: [.font: font]).width
            }
            let secondsLeft = countdown.secondsLeft(
                at: CurrentMoment.resolve(context.environment.clockNow)
            )
            let widest = (0...secondsLeft)
                .map(countdown.line(secondsLeft:))
                .reduce(line) { width($1) > width($0) ? $1 : $0 }
            let label = TickingLabel(
                font: font,
                color: NSColor(Theme.textPrimary),
                alignment: .natural,
                width: .widest(widest),
                height: .line
            )
            label.show(line)
            return label
        }

        func updateNSView(_ label: TickingLabel, context _: Context) {
            label.show(line)
        }

        func sizeThatFits(
            _: ProposedViewSize,
            nsView label: TickingLabel,
            context _: Context
        ) -> CGSize? {
            label.intrinsicContentSize
        }
    }

    extension View {
        public func sidePausePromptAlert(
            showError: @escaping @MainActor (any Error) -> Void
        ) -> some View {
            modifier(MacSidePauseContainer(showError: showError))
        }
    }
#endif
