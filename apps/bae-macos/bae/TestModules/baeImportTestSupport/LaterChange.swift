/// A change the person makes after pressing *Import*, while it waits.
enum LaterChange: CaseIterable {
    /// A title stored with Return.
    case typedTitle
    /// A title still in the field, which core gets when *Import* asks.
    case unsentTitle
    case unlink, sheetAudio

    static let title = "Edited Album Title"

    var call: String {
        switch self {
        case .typedTitle, .unsentTitle: "import.setCandidateEditField"
        case .unlink: PendingWrite.unlink.call
        case .sheetAudio: PendingWrite.sheetAudio.call
        }
    }
}
