import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import Observation

/// The `SavePresetWrites` of each save format of one open library. A format's
/// sheet and its unanswered writes keep its object alive, and this finds it
/// there, so it keeps none alive itself.
@MainActor
@Observable
public final class SavePresetEditors {
    private struct Weakly {
        weak var writes: SavePresetWrites?
    }

    @ObservationIgnored
    private var byFormat: [String: Weakly] = [:]

    public init() {}

    /// The writes of the format `id`: the object that its sheet or an
    /// unanswered write keeps, or else a new one.
    func writes(of id: String) -> SavePresetWrites {
        byFormat = byFormat.filter { $0.value.writes != nil }
        if let kept = byFormat[id]?.writes { return kept }
        let made = SavePresetWrites()
        byFormat[id] = Weakly(writes: made)
        return made
    }
}

/// What the sheets of one save format share while its writes are unanswered:
/// the turns of the writes, what the person chose, and the name being written.
/// A sheet opened again meanwhile shows those, and its writes wait for the
/// earlier ones.
@MainActor
final class SavePresetWrites {
    /// Sends the format's writes one at a time in the order the person made
    /// them, so that core ends with what they did last. Core names a default
    /// format anew only after it has a name typed before the codec was chosen.
    let turns = SerialCommands()
    /// The format chosen in the Format pop-up.
    let formatChoice = PresetChoice<BridgeSaveFormat>()
    /// The bit depth chosen in the Bit depth pop-up.
    let bitDepthChoice = PresetChoice<BridgeSaveBitDepth>()
    /// The bitrate chosen in the Bitrate pop-up.
    let bitrateChoice = PresetChoice<UInt32>()
    /// The name core is writing, until its write returns.
    var sentName: String?
    /// The write of the last name the person committed, which a newer name
    /// replaces, so a reply to an older name never marks the name the field
    /// holds now. Closing the sheet leaves it running.
    let renaming = CancellableTaskSlot()
    /// The sheet that showed the format last, which takes core's answer to a
    /// name.
    weak var opening: SavePresetOpening?
}

/// What one opening of a format's sheet takes from core's answers to the
/// format's names.
@MainActor
@Observable
final class SavePresetOpening {
    /// The name core last refused because another format has it, which the
    /// field marks while it holds it.
    var refusedName: String?
    /// The name core last refused, whether the field or an alert said so, which
    /// the sheet does not send again until it sends another.
    @ObservationIgnored
    var unsendableName: String?
    @ObservationIgnored
    let presence = ScreenPresence()

    /// Takes core's refusal of `name`, worded `line`: the sheet's field says it
    /// while the sheet is on screen, and else the app's alert does.
    func refuse(
        _ name: String,
        saying line: DisplayError,
        orAlertIn uiStore: UiStore
    ) {
        unsendableName = name
        presence.show(line, orAlertIn: uiStore) { _ in refusedName = name }
    }
}
