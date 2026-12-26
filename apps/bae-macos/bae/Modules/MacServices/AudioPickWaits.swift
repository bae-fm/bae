import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import os.log

private let audioPickWaitsLogger = Logger.bae("AudioPickWaits")

/// The waits for core's answers to the picks made of one folder's audio. A
/// change of that audio ends them: core stores a pick under the files it read,
/// so a pick of other audio changes nothing that a later change reads.
@MainActor
public final class AudioPickWaits {
    private let waiting = Waiting()
    private var ended = false

    nonisolated init() {}

    /// Ends each wait, those asked for later included.
    func end() {
        ended = true
        waiting.releaseAll()
    }

    /// What core answers `ask`, or a `CancellationError` once these waits
    /// end. `ask` goes on then, and a failure it answers is only logged. A
    /// pick asked for after the end does not run `ask`.
    public func answer(
        counting unanswered: UnansweredCount?,
        to ask: @escaping @MainActor () async throws -> BridgePaneOutcome
    ) async throws -> BridgePaneOutcome {
        guard !ended else { throw CancellationError() }
        var answer: Result<BridgePaneOutcome, any Error>?
        // A command of its own: the command that waits here goes on once these
        // waits end, while this call still waits for core.
        UnansweredCommand.apart {
            _ = UnansweredCommand.task(counting: unanswered) {
                do { answer = .success(try await ask()) }
                catch {
                    audioPickWaitsLogger.warning(
                        "core failed a metadata pick: \(String(reflecting: error))"
                    )
                    answer = .failure(error)
                }
                self.waiting.releaseAll()
            }
        }
        await waiting.wait(unless: answer != nil)
        guard let answer else { throw CancellationError() }
        return try answer.get()
    }
}
