import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import SwiftUI

/// The Play on sheet: why the last receiver stopped when its link was lost,
/// a receiver's refusal of the last cast, and the receivers, the one playing
/// first with Disconnect, the one bae connects to saying so on its row. bae
/// searches for receivers while the sheet is open, and the sheet closes once
/// a cast it started plays, or once Play on other devices turns off.
struct IosPlaybackCastPicker: View {
    @CountsBody(IosPlaybackCastPicker.self)
    private var countsBody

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
                receivers
            }
        }
        .presentationDetents([.medium, .large])
        .onChange(of: configStore.config.castEnabled, initial: true) { _, enabled in
            browse(enabled)
            if !enabled { dismiss() }
        }
        .onChange(of: castStart.started) {
            if castStart.didStart(asked) { dismiss() }
        }
        .onDisappear {
            browse(false)
            castStart.dismissRefusal()
        }
        .castCodeSheet(shown: true)
        .countsLayout(countsBody)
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
        if castStore.listsNothing {
            IosCastRow(.looking(Text("Looking for receivers…")), end: end)
        }
        ForEach(list, id: \.receiver.id) { listed in
            IosCastRow(
                receiver(listed.receiver, active: listed.isCasting),
                end: listed.isCasting ? end : end(playing: listed.receiver)
            )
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
