import BaeKitServices
import Foundation
import MacServices
import Testing

/// What an import waits for before it is sent.
@MainActor
@Suite("Importer changes")
struct ImporterChangesTests {
    @Test("the wait lasts for a change made meanwhile that asks core later")
    func theWaitLastsForAChangeMadeMeanwhile() async {
        let importer = Importer()
        let key = Data("folder".utf8)
        let writes = importer.draftWrites[key]
        let (firstAnswer, answerFirst) = AsyncStream.makeStream(of: Void.self)
        let (secondAnswer, answerSecond) = AsyncStream.makeStream(of: Void.self)
        let (secondSent, sendSecond) = AsyncStream.makeStream(of: Void.self)
        writes.enqueue(counting: nil) { for await _ in firstAnswer {} }
        var ended = false
        let wait = Task { @MainActor in
            await importer.changesAnswered(for: [key])
            ended = true
        }
        // The wait has started.
        await Task { @MainActor in }.value
        importer.draftChangeTasks(of: key)
            .start(counting: nil) {
                // Several main-actor jobs pass before the change takes its
                // turn.
                for _ in 0..<5 { await Task { @MainActor in }.value }
                await writes.enqueue(counting: nil) {
                    sendSecond.finish()
                    for await _ in secondAnswer {}
                }
                .value
            }
        answerFirst.finish()
        for await _ in secondSent {}
        #expect(!ended)
        answerSecond.finish()
        await wait.value
    }
}
