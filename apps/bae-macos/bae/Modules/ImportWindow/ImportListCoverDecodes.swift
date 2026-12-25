import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore

/// The decode of the cover of each release's row the import list's window
/// holds, drawn or not, so that a cover is decoded before its row comes into
/// view.
@MainActor
final class ImportListCoverDecodes {
    private struct Decode {
        let cover: ImageContent
        let displayScale: CGFloat
        let task: Task<Void, Never>
    }

    /// Each row's decode, by the row's stable key.
    private var decodes: [String: Decode] = [:]

    /// Decode each row's cover of `covers` at `displayScale`, in their order,
    /// and end the decodes of the rows `covers` lacks. A decode of the same
    /// cover at the same scale keeps running.
    func decode(
        _ covers: [(key: String, cover: ImageContent)],
        at displayScale: CGFloat,
        from imageStore: ImageStore
    ) {
        var ended = decodes
        decodes = [:]
        let slot = ImageSlot(
            pointSize: MacImportRow.coverPointSize,
            fit: .cover,
            displayScale: displayScale
        )
        for (key, cover) in covers {
            if let kept = ended[key], kept.cover == cover,
                kept.displayScale == displayScale
            {
                ended[key] = nil
                decodes[key] = kept
                continue
            }
            // The decode runs until its row leaves the window, so it is no
            // part of a command that brought the row into it.
            let task = UnansweredCommand.apart {
                Task { await imageStore.warm([cover], slot: slot) }
            }
            decodes[key] = Decode(
                cover: cover,
                displayScale: displayScale,
                task: task
            )
        }
        for decode in ended.values {
            decode.task.cancel()
        }
    }

    /// End every decode.
    func cancel() {
        for decode in decodes.values {
            decode.task.cancel()
        }
        decodes = [:]
    }
}
