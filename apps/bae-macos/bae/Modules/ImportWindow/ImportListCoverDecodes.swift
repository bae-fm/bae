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
        // periphery:ignore - the synthesized Hashable tells two rows' decodes
        // apart by this field, which nothing reads.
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
        let wanted = covers.map {
            Decode(row: $0.key, cover: $0.cover, displayScale: displayScale)
        }
        decodes.hold(wanted) { decode in
            let slot = ImageSlot(
                pointSize: MacImportRow.coverPointSize,
                fit: .cover,
                displayScale: decode.displayScale
            )
            return Task {
                await imageStore.warm([decode.cover], slot: slot)
            }
        }
    }

    /// End every decode.
    func cancel() {
        decodes.releaseAll()
    }
}
