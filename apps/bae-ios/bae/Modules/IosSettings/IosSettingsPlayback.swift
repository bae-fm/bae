import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// Playback: pausing between sides and discs, how a pause ends, whether the
/// app restores the last session on launch, and Play on other devices with,
/// while it is on, the receivers on the network and what a track a receiver
/// can't play is converted to, then how playback evens out loudness. The page searches for receivers while it
/// shows with Play on other devices on, and only while the app is active.
struct IosSettingsPlayback: View {
    @CountsBody(IosSettingsPlayback.self)
    private var countsBody

    let back: Text

    @Environment(ConfigStore.self)
    private var configStore
    @Environment(Playback.self)
    private var playback
    @Environment(Cast.self)
    private var cast
    @Environment(CastStore.self)
    private var castStore
    @Environment(SessionMessages.self)
    private var messages
    @Environment(\.scenePhase)
    private var scenePhase

    @AppStorage(RestorePlayback.key)
    private var restoresOnLaunch = RestorePlayback.standard
    @State
    private var setRestores = LatestActionSlot<@MainActor (Bool) -> Void>()
    @State
    private var setPauses = LatestActionSlot<@MainActor (Bool) -> Void>()
    @State
    private var setCast = LatestActionSlot<@MainActor (Bool) -> Void>()
    @State
    private var choosing: PlaybackChoice?
    /// The name of the receiver whose play turning Play on other devices
    /// off would stop, while the page asks first.
    @State
    private var stopping: String?
    /// Whether this page asked core to search for receivers.
    @State
    private var isBrowsing = false

    var body: some View {
        IosScreen(Text("Playback"), back: back) {
            ScrollView {
                VStack(spacing: 0) {
                    IosSection {
                        IosList {
                            IosRow(Text("Pause between sides and discs")) {
                                IosSwitch(
                                    Text("Pause between sides and discs"),
                                    isOn: config.pauseBetweenSides,
                                    set: setPauses.keep(setPauseBetweenSides)
                                )
                            }
                            IosRow(
                                Text("Resume automatically"),
                                value: Text(verbatim: config.sidePauseCountdown.title),
                                press: .opens { choosing = .countdown },
                                off: !config.pauseBetweenSides
                            )
                            IosRow(
                                Text("Restore on launch"),
                                subtitle: Text(
                                    "Restores the last session’s track, position, queue and volume when the app opens."
                                )
                            ) {
                                IosSwitch(
                                    Text("Restore on launch"),
                                    isOn: restoresOnLaunch,
                                    set: setRestores.keep { restoresOnLaunch = $0 }
                                )
                            }
                        }
                    }
                    IosSection(
                        note: Text("Scan for Cast, AirPlay, and UPnP receivers on your network.")
                    ) {
                        IosList {
                            IosRow(Text("Play on other devices")) {
                                IosSwitch(
                                    Text("Play on other devices"),
                                    isOn: config.castEnabled,
                                    set: setCast.keep(turnCastSwitch)
                                )
                            }
                        }
                    }
                    if config.castEnabled {
                        IosSection(Text("Receivers on your network")) {
                            IosList {
                                PlaybackReceiverRows()
                            }
                        }
                        IosSection(note: transcodeNote) {
                            IosList {
                                IosRow(
                                    Text("Convert to"),
                                    value: config.castTranscodeFormat.title,
                                    press: .opens { choosing = .transcodeFormat }
                                )
                            }
                        }
                    }
                    SettingsChoiceSection(
                        title: Text("Loudness"),
                        choices: BridgeLoudness.offered,
                        chosen: config.loudness,
                        note: loudnessNote,
                        words: { $0.title },
                        choose: { loudness in
                            messages.perform("set loudness") {
                                try await playback.setLoudness(loudness)
                            }
                        }
                    )
                }
            }
        }
        .navigationDestination(item: $choosing) { choice in
            choiceScreen(choice)
        }
        .overlay {
            if let stopping {
                IosAlert(
                    String(localized: "Stop playing on \(stopping)?"),
                    isPresented: Binding(
                        get: { true },
                        set: { if !$0 { self.stopping = nil } }
                    ),
                    buttons: [
                        IosAlertButton(String(localized: "Cancel")),
                        IosAlertButton(String(localized: "Turn off"), preferred: true) {
                            setCastEnabled(false)
                        },
                    ]
                )
            }
        }
        .onChange(of: browses, initial: true) { _, browses in
            browse(browses)
        }
        .onDisappear { browse(false) }
        .countsLayout(countsBody)
    }

    private var config: Config { configStore.config }

    private var loudnessNote: Text {
        Text(
            "Per album keeps an album’s quiet and loud songs as the artist set them and evens out one album against another; per track evens out every track, for shuffle and playlists."
        )
    }

    private var transcodeNote: Text {
        Text(
            "For tracks a receiver cannot play as they are. WAV keeps full quality but can cut out on weak Wi‑Fi; MP3 holds up better."
        )
    }

    /// Whether the page searches for receivers: while Play on other devices
    /// is on and the app is active.
    private var browses: Bool {
        config.castEnabled && scenePhase == .active
    }

    @ViewBuilder
    private func choiceScreen(_ choice: PlaybackChoice) -> some View {
        switch choice {
        case .countdown:
            SettingsChoiceScreen(
                title: Text("Resume automatically"),
                back: Text("Playback"),
                choices: BridgeSidePauseCountdown.offered,
                chosen: config.sidePauseCountdown,
                words: { Text(verbatim: $0.title) },
                choose: { countdown in
                    messages.perform("update side-pause countdown setting") {
                        try await playback.setSidePauseCountdown(countdown)
                    }
                }
            )
        case .transcodeFormat:
            SettingsChoiceScreen(
                title: Text("Convert to"),
                back: Text("Playback"),
                choices: [BridgeCastTranscodeFormat.mp3, .wav],
                chosen: config.castTranscodeFormat,
                note: transcodeNote,
                words: { $0.title },
                choose: { format in
                    messages.perform("set the conversion format") {
                        try await cast.setTranscodeFormat(format)
                    }
                }
            )
        }
    }

    private func setPauseBetweenSides(_ pauses: Bool) {
        messages.perform("set pause between sides") {
            try await playback.setPauseBetweenSides(pauses)
        }
    }

    /// The Play on other devices switch: turning it off while a receiver
    /// plays asks first, since it stops that play.
    private func turnCastSwitch(_ enabled: Bool) {
        switch Cast.toggleAction(
            enabled: enabled,
            castingDeviceName: castStore.castingDeviceName
        ) {
        case .apply(let enabled): setCastEnabled(enabled)
        case .confirmDisconnect(let device): stopping = device
        }
    }

    private func setCastEnabled(_ enabled: Bool) {
        messages.perform("set play on other devices") {
            try await cast.setEnabled(enabled)
        }
    }

    /// Search for receivers while `on`, and stop the search this page
    /// started otherwise.
    private func browse(_ on: Bool) {
        guard on != isBrowsing else { return }
        isBrowsing = on
        if on {
            cast.startDiscovery(.settingsPage)
        }
        else {
            cast.stopDiscovery(.settingsPage)
        }
    }
}

/// The Playback setting whose choices show.
private enum PlaybackChoice: Hashable {
    case countdown
    case transcodeFormat
}

extension BridgeLoudness {
    /// The choices in the order Settings lists them.
    fileprivate static let offered: [BridgeLoudness] = [.off, .track, .album]

    /// The choice as the page names it.
    fileprivate var title: Text {
        switch self {
        case .off: Text("Off")
        case .track: Text("Per track")
        case .album: Text("Per album")
        }
    }
}

extension BridgeCastTranscodeFormat {
    /// The format as the page names it. MP3 is the format's name, the same
    /// in every language.
    fileprivate var title: Text {
        switch self {
        case .mp3: Text(verbatim: "MP3")
        case .wav: Text("WAV (lossless)")
        }
    }
}

/// The receivers the page lists: the one playing first, ending in its menu,
/// then the rest the search found, each saying so while bae connects to it
/// or waits for its owner, or Looking for receivers… before the first. A tap
/// plays on a receiver, and its menu's Details… opens its details.
private struct PlaybackReceiverRows: View {
    @CountsBody(PlaybackReceiverRows.self)
    private var countsBody

    @Environment(Cast.self)
    private var cast
    @Environment(CastStore.self)
    private var castStore
    @Environment(CastStart.self)
    private var castStart

    @State
    private var details: ShownReceiver?

    var body: some View {
        let list = castStore.receivers
        Group {
            if castStore.listsNothing {
                IosCastRow(.looking(Text("Looking for receivers…")), end: end(nil))
            }
            ForEach(list, id: \.receiver.id) { listed in
                IosCastRow(
                    receiver(listed.receiver, active: listed.isCasting),
                    end: end(listed.receiver)
                )
            }
        }
        .environmentSheet(item: $details) { shown in
            ReceiverDetailsSheet(receiver: shown.receiver)
        }
        .countsLayout(countsBody)
    }

    private func end(_ receiver: BridgeCastReceiver?) -> IosCastRowEnd {
        .menu(
            onPlay: { if let receiver { _ = castStart.cast(to: receiver) } },
            onDetails: { details = receiver.map(ShownReceiver.init) },
            onDisconnect: { cast.stopCasting() }
        )
    }

    /// The row of `receiver`, saying what bae waits on while the cast
    /// connecting is to it.
    private func receiver(_ receiver: BridgeCastReceiver, active: Bool) -> IosCastRowReceiver {
        var waiting: Text?
        if let connecting = castStart.connecting, connecting.receiver.id == receiver.id {
            waiting =
                connecting.ownerDeciding
                ? Text("Accept on \(receiver.name)…") : Text("Connecting…")
        }
        return .receiver(name: receiver.name, kind: receiver.kind, active: active, waiting: waiting)
    }
}

/// The receiver whose details show.
private struct ShownReceiver: Identifiable {
    let receiver: BridgeCastReceiver

    var id: String { receiver.id }
}

/// A receiver's details, titled with its name: its type, its model when it
/// states one, and its address.
struct ReceiverDetailsSheet: View {
    @CountsBody(ReceiverDetailsSheet.self)
    private var countsBody

    let receiver: BridgeCastReceiver

    /// The sheet's height, as the board draws it.
    private static var height: CGFloat { 420 }

    var body: some View {
        IosSheet(
            Text(verbatim: receiver.name),
            end: .done,
            height: IosSheetHeight(points: Self.height)
        ) {
            ScrollView {
                IosSection {
                    IosList {
                        IosRow(Text("Type"), value: Text(verbatim: receiver.kind.productName))
                        if let model = receiver.model {
                            IosRow(Text("Model"), wrappingValue: Text(verbatim: model))
                        }
                        IosRow(Text("Address"), wrappingValue: Text(verbatim: receiver.address))
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }
}
