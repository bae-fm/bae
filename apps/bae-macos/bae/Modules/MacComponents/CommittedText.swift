import MacServices

/// The text of a committed field: the stored value, the person's draft over
/// it, and the write that sends the draft. `CommittedTextField` tells it each
/// event, and starts the task of each write it returns.
struct CommittedText {
    /// The stored value that last reached the field.
    private var reached = ""
    /// The text core has stored since that value reached the field. Its own
    /// read has not arrived.
    private var written: String?
    /// The text the field draws in place of the stored one.
    private var draft: Draft?
    /// How many writes the field has made, which numbers each one.
    private var writes = 0

    private struct Draft {
        /// The last text that the field and the store both had.
        var agreed: String
        var stage: Stage
    }

    private enum Stage {
        /// The person's edit is open. `text` is what a write of it sends.
        case editing(typed: String, text: String, write: Write?)
        /// The edit has ended, and core has not stored its text.
        case left(Write)
    }

    struct Write {
        let id: Int
        let text: String
        var answer: Answer
    }

    /// Where a write stands until core has stored its text.
    enum Answer {
        /// `valueReached`: a stored value reached the field since the send.
        case waiting(valueReached: Bool)
        case refused
    }

    /// The newest stored text the field knows of.
    private var stored: String { written ?? reached }

    /// The text the field draws.
    var shown: String {
        switch draft?.stage {
        case .editing(let typed, _, _): typed
        case .left(let write): write.text
        case nil: stored
        }
    }

    /// Whether a write waits for core's answer.
    var waits: Bool {
        if case .waiting = write?.answer {
            true
        }
        else {
            false
        }
    }

    /// The write of the draft's text. A left draft goes with its write.
    private var write: Write? {
        get {
            switch draft?.stage {
            case .editing(_, _, let write): write
            case .left(let write): write
            case nil: nil
            }
        }
        set {
            switch draft?.stage {
            case .editing(let typed, let text, _):
                draft?.stage = .editing(
                    typed: typed,
                    text: text,
                    write: newValue
                )
            case .left:
                if let newValue {
                    draft?.stage = .left(newValue)
                }
                else {
                    draft = nil
                }
            case nil:
                break
            }
        }
    }

    /// Takes a stored value that reaches the field.
    mutating func take(_ value: String) {
        guard value != reached else { return }
        reached = value
        written = nil
        if waits { write?.answer = .waiting(valueReached: true) }
    }

    /// This text once it has taken `value`.
    func taking(_ value: String) -> CommittedText {
        var next = self
        next.take(value)
        return next
    }

    /// Opens an edit of the drawn text, as the focus does.
    mutating func edit() {
        switch draft?.stage {
        case .editing:
            break
        case .left(let write):
            draft?.stage = .editing(
                typed: write.text,
                text: write.text,
                write: write
            )
        case nil:
            draft = Draft(
                agreed: stored,
                stage: .editing(typed: stored, text: stored, write: nil)
            )
        }
    }

    /// Sets the open edit's text: `typed` is drawn, and a write sends `text`.
    mutating func type(_ typed: String, writing text: String) {
        edit()
        let write = write
        draft?.stage = .editing(typed: typed, text: text, write: write)
    }

    /// Sends the open edit's text, and returns the write if it is a new one.
    mutating func send() -> Write? {
        guard case .editing(_, let text, let last) = draft?.stage else {
            return nil
        }
        if let last, case .waiting = last.answer {
            if last.text == text { return nil }
        }
        // There is nothing to write. A refused text goes on to a new write.
        else if text == stored || text == draft?.agreed {
            draft?.agreed = text
            write = nil
            return nil
        }
        writes += 1
        let new = Write(
            id: writes,
            text: text,
            answer: .waiting(valueReached: false)
        )
        write = new
        return new
    }

    /// `send`, except that a refused text is not sent again.
    mutating func sendUnsent() -> Write? {
        if case .editing(_, let text, let last?) = draft?.stage,
            last.text == text
        {
            return nil
        }
        return send()
    }

    /// Ends the open edit and sends its text, as losing the focus does.
    mutating func leave() -> Write? {
        guard case .editing = draft?.stage else { return nil }
        let new = send()
        if let write {
            draft?.stage = .left(write)
        }
        else {
            draft = nil
        }
        return new
    }

    /// `leave` for a request to finish the edits, which also sends a refused
    /// text again.
    mutating func finish() -> Write? {
        if case .left(let write) = draft?.stage, case .refused = write.answer {
            edit()
        }
        return leave()
    }

    /// Takes core's answer to the write numbered `id`, which changes no text
    /// once a later write has replaced it.
    mutating func answered(_ id: Int, _ answer: CommitAnswer) {
        guard var write, write.id == id,
            case .waiting(let valueReached) = write.answer
        else { return }
        switch answer {
        case .stored:
            // A value that reached the field since the send stands.
            if !valueReached { written = write.text }
            draft?.agreed = write.text
            self.write = nil
        case .notStored:
            write.answer = .refused
            self.write = write
        }
    }
}
