import BaeKit

/// What Unpin does on this device, decided from the "Ask before unpinning"
/// setting and the person's answer to the alert: whether to ask at all, and
/// which calls to send afterwards.
public enum UnpinAsk {
    /// One call Unpin sends, in the order it sends them.
    public enum Step: Equatable, Sendable {
        /// Turn "Ask before unpinning" off.
        case stopAsking
        /// Unpin the releases.
        case unpin
    }

    /// How the person closed the alert.
    public enum Answer: Equatable, Sendable {
        /// Unpin was chosen, with the "Don't show this again" box ticked or not.
        case unpin(dontShowAgain: Bool)
        /// Cancel was chosen. The box changes nothing: nothing was confirmed.
        case cancel
    }

    /// Whether Unpin shows the alert before doing anything.
    public static func asks(askBeforeUnpinning: Bool) -> Bool {
        askBeforeUnpinning
    }

    /// What Unpin sends when it does not ask.
    public static let withoutAsking: [Step] = [.unpin]

    /// What Unpin sends after the alert closed with `answer`.
    public static func steps(after answer: Answer) -> [Step] {
        switch answer {
        case .unpin(dontShowAgain: true):
            [.stopAsking, .unpin]
        case .unpin(dontShowAgain: false):
            [.unpin]
        case .cancel:
            []
        }
    }

    /// Send `steps` in order, stopping at the first that throws: a setting
    /// that could not be saved leaves the releases pinned, and the error
    /// reaches whoever started the Unpin.
    public static func run(
        _ steps: [Step],
        stopAsking: @Sendable () async throws -> Void,
        unpin: @Sendable () async throws -> Void
    ) async throws {
        for step in steps {
            switch step {
            case .stopAsking: try await stopAsking()
            case .unpin: try await unpin()
            }
        }
    }
}
