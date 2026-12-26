import BaeKit
import BaeKitConcurrency
import Foundation

/// The slot of each of the Import window's commands over found folders, which
/// it keeps by what the command acts on. A repeated command cancels the one it
/// replaces.
@MainActor
final class ImportCommandSlots {
    private var slots: [ImportTaskKey: CancellableTaskSlot] = [:]

    /// The slot of the commands of `key`, made at the first of them.
    subscript(_ key: ImportTaskKey) -> CancellableTaskSlot {
        if let slot = slots[key] { return slot }
        let slot = CancellableTaskSlot()
        slots[key] = slot
        return slot
    }

    /// Cancel the reads that reveal folders, and leave the writes running.
    func cancelReveals() {
        for (key, slot) in slots {
            switch key {
            case .revealSources, .revealSelection:
                slot.cancel()
            case .candidate, .combineFolder, .separateSelection:
                break
            }
        }
    }
}

/// What one of the import view's candidate commands acts on.
enum ImportTaskKey: Hashable {
    /// A write to one candidate, by its key.
    case candidate(Data)
    /// Revealing one candidate's folders in Finder.
    case revealSources(Data)
    /// Reading every release below a folder as one.
    case combineFolder(BridgeFolderReleaseDecisionKey)
    case separateSelection
    case revealSelection
}
