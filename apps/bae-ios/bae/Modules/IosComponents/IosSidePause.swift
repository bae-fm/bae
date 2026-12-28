import BaeKit
import BaeKitViews
import SwiftUI

/// The alert when playback pauses at the end of a side or disc: `title`,
/// such as Side A ended, the line that playback is paused, with Close and
/// Play. `countdown` counts down to the next side or disc starting, redrawn
/// as each second passes. The switch keeps the pause between sides on
/// (`keepPausing`, named by `switchLabel`), and once it is off the alert says
/// where to turn the pause back on.
public struct IosSidePause: View {
    @CountsBody(IosSidePause.self)
    private var countsBody

    private let title: String
    private let countdown: BridgeCountdown?
    private let switchLabel: String
    @Binding
    private var keepPausing: Bool
    @State
    private var setKeepPausing = LatestActionSlot<@MainActor (Bool) -> Void>()
    private let onAnswer: (_ play: Bool) -> Void

    public init(
        title: String,
        countdown: BridgeCountdown?,
        switchLabel: String,
        keepPausing: Binding<Bool>,
        onAnswer: @escaping (_ play: Bool) -> Void
    ) {
        self.title = title
        self.countdown = countdown
        self.switchLabel = switchLabel
        self._keepPausing = keepPausing
        self.onAnswer = onAnswer
    }

    public var body: some View {
        IosAlert(
            title,
            message: localizedCoreString("core.playback.pause.message"),
            isPresented: .constant(true),
            buttons: [
                IosAlertButton(String(localized: "Close")) { onAnswer(false) },
                IosAlertButton(String(localized: "Play"), preferred: true) { onAnswer(true) },
            ]
        ) {
            if let countdown {
                CountdownLine(
                    countdown,
                    text: .detail,
                    color: Theme.textPrimary,
                    alignment: .center
                )
            }
            HStack(spacing: ThemeSpace.group) {
                Text(verbatim: switchLabel)
                    .themeText(.body)
                    .multilineTextAlignment(.leading)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .accessibilityHidden(true)
                IosSwitch(
                    Text(verbatim: switchLabel),
                    isOn: keepPausing,
                    set: setKeepPausing.keep { keepPausing = $0 }
                )
            }
            .padding(.top, ThemeSpace.related)
            if !keepPausing {
                Text("You can turn this back on in Settings › Playback.")
                    .themeText(.detail)
            }
        }
        .countsLayout(countsBody)
    }
}
