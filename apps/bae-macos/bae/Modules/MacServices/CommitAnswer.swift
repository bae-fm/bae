/// Whether core stored the text of the fields a command asked to finish.
public enum CommitAnswer: Sendable {
    /// Core stored each field's text, or no field had text to store.
    case stored
    /// Core did not store a field's text. The field's writer has said why.
    case notStored
}
