import BaeKit
import SwiftUI

/// The Play on sheet: why the last receiver stopped when its link was lost,
/// a receiver's refusal of the last cast, and the receivers, the one playing
/// first with Disconnect, the one bae connects to saying so on its row. bae
/// searches for receivers while the sheet is open, and the sheet closes once
/// a cast it started plays. With Play on other devices off, it says where to
/// turn it on.
struct IosPlaybackCastPicker: View {
    @Environment(Cast.self)
    private var cast
    @Environment(CastStore.self)
    private var castStore
    @Environment(CastStart.self)
    private var castStart
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(\.dismiss)
    private var dismiss
    /// The start this sheet began. It closes when that one plays, not when
    /// one an earlier sheet began does.
    @State
    private var asked: CastStart.Attempt?
    /// Whether this sheet asked core to search for receivers.
    @State
    private var isBrowsing = false

    var body: some View {
        IosSheet(Text("Play on"), end: .done) {
            ScrollView {
                if configStore.config.castEnabled {
                    receivers
                }
                else {
                    IosContentUnavailable(
                        Text("Turn on Play on other devices in Settings › Playback.")
                    )
                }
            }
        }
        .presentationDetents([.medium, .large])
        .onChange(of: configStore.config.castEnabled, initial: true) { _, enabled in
            browse(enabled)
        }
        .onChange(of: castStart.started) {
            if castStart.didStart(asked) { dismiss() }
        }
        .onDisappear {
            browse(false)
            castStart.dismissRefusal()
        }
        .castCodeSheet(shown: true)
    }

    private var receivers: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.related) {
            if let ended = castStore.endedFailure {
                IosNotice(
                    Text(verbatim: ended.line),
                    subtitle: ended.detail.map { Text(verbatim: $0) },
                    tone: .warning,
                    look: .quiet
                )
                .padding(.horizontal, ThemeSpace.edge)
            }
            if let refusal = castStart.refusal {
                IosNotice(
                    Text("Could not play on \(refusal.receiver)"),
                    subtitle: Text(verbatim: refusal.error.line),
                    tone: .danger,
                    look: .quiet
                )
                .padding(.horizontal, ThemeSpace.edge)
            }
            IosSection(flush: true) {
                IosList {
                    rows
                }
            }
            .padding(.horizontal, ThemeSpace.edge)
        }
        .padding(.top, ThemeSpace.related)
    }

    @ViewBuilder
    private var rows: some View {
        let list = castStore.receivers
        if list.isEmpty {
            IosCastRow(.looking(Text("Looking for receivers…")), end: end)
        }
        if let casting = list.casting {
            IosCastRow(receiver(casting, active: true), end: end)
        }
        ForEach(list.found, id: \.id) { found in
            IosCastRow(receiver(found, active: false), end: end(playing: found))
        }
    }

    private var end: IosCastRowEnd {
        .picker(onPlay: {}, onDisconnect: disconnect)
    }

    private func end(playing found: BridgeCastReceiver) -> IosCastRowEnd {
        .picker(
            onPlay: { asked = castStart.cast(to: found) },
            onDisconnect: disconnect
        )
    }

    /// Search for receivers while `on`, and stop the search this sheet
    /// started otherwise.
    private func browse(_ on: Bool) {
        guard on != isBrowsing else { return }
        isBrowsing = on
        if on {
            cast.startDiscovery(.picker)
        }
        else {
            cast.stopDiscovery(.picker)
        }
    }

    private func disconnect() {
        cast.stopCasting()
        dismiss()
    }

    /// The row of `receiver`, saying what bae waits on while the cast
    /// connecting is to it.
    private func receiver(
        _ receiver: BridgeCastReceiver,
        active: Bool
    ) -> IosCastRowReceiver {
        var waiting: Text?
        if let connecting = castStart.connecting, connecting.receiver.id == receiver.id {
            waiting =
                connecting.ownerDeciding
                ? Text("Accept on \(receiver.name)…") : Text("Connecting…")
        }
        return .receiver(name: receiver.name, kind: receiver.kind, active: active, waiting: waiting)
    }
}
