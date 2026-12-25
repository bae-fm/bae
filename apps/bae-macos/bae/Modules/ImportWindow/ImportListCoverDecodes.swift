import AppKit
import BaeKit
import BaeKitServices

/// The decode of the cover of each release's row the import list's window
/// holds, drawn or not, so that a cover is decoded before its row comes into
/// view.
@MainActor
final class ImportListCoverDecodes {
    /// One row's decode of a cover at a scale, by the row's stable key. A row
    /// whose cover or scale changes asks for another decode.
    private struct Decode: Hashable {
        let row: String
        let cover: ImageContent
        let displayScale: CGFloat
    }

    private let decodes = TaskHolds<Decode>()

    /// Decode each row's cover of `covers` at `displayScale`, in their order,
    /// and end the decodes of the rows `covers` lacks. A decode of the same
    /// cover at the same scale keeps running.
    func decode(
        _ covers: [(key: String, cover: ImageContent)],
        at displayScale: CGFloat,
        from imageStore: ImageStore
    ) {
        let slot = ImageSlot(
            pointSize: MacImportRow.coverPointSize,
            fit: .cover,
            displayScale: displayScale
        )
        let wanted = covers.map {
            Decode(row: $0.key, cover: $0.cover, displayScale: displayScale)
        }
        decodes.hold(wanted) { decode in
            Task { await imageStore.warm([decode.cover], slot: slot) }
        }
    }

    /// End every decode.
    func cancel() {
        decodes.releaseAll()
    }
}
