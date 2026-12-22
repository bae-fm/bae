import BaeKit
import Foundation

extension BridgeInvalidReason {
    /// The localized failure reason, resolved from the generated `Core` string
    /// table via the key the core owns, with the name or the count of damaged
    /// files where the reason carries one.
    public var localizedText: String {
        let key = bridgeInvalidReasonKey(reason: self)
        switch self {
        case .sameName(let name):
            return localizedCoreString(key, name)
        case .damagedAudio(let count):
            return localizedCoreString(key, Int(count))
        case .deepAudio(let name, let bits):
            return localizedCoreString(key, name, Int(bits))
        case .noValidAudio:
            return localizedCoreString(key)
        }
    }

    /// The failure reason followed by how to repair the folder.
    public var localizedNotice: String {
        localizedCoreString(
            "core.import.invalid.notice",
            localizedText,
            localizedCoreString(bridgeInvalidReasonAdviceKey(reason: self))
        )
    }
}

extension BridgeAudioDamage {
    /// Why the audio file can't be played, in the user's language.
    public var localizedText: String {
        localizedCoreString(bridgeAudioDamageKey(damage: self))
    }
}

extension BridgeSingleSelection {
    /// The selected candidate's key, when the one selected row is one.
    public var candidateKey: Data? {
        guard case .candidate(let key) = self else { return nil }
        return key
    }

    /// The selected folder's key, when the one selected row failed
    /// validation.
    public var invalidCandidateKey: Data? {
        guard case .invalidCandidate(let key) = self else { return nil }
        return key
    }
}
