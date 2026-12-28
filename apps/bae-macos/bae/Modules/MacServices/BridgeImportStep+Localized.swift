import BaeKit
import Foundation

extension BridgeImportStep {
    /// The words of a wait on a MusicBrainz that turns everyone away, which
    /// an import's step and an identification's wait both say.
    public static var musicBrainzBusyText: String {
        preparing(step: .musicBrainzBusy).localizedText
    }

    /// The localized progress text for this step, resolved from the generated
    /// `Core` string table via the key the core owns. The core decides the step;
    /// this is the UI's locale rendering of it.
    public var localizedText: String {
        let key: String
        switch self {
        case .preparing(let step):
            key = bridgePrepareStepKey(step: step)
        case .running(let phase):
            key = bridgeImportPhaseKey(phase: phase)
        }
        return localizedCoreString(key)
    }
}
