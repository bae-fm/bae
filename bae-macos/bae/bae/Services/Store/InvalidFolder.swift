import BaeKit
import Foundation

/// A folder that failed validation, as the pane looking into it draws it:
/// the folder's head and, from a read of their own, its images and its other
/// files. A read that returned nothing for the folder holds `nil`.
struct InvalidFolder: Equatable {
    var head: BridgeInvalidCandidate
    var imageRead: BridgeCandidateImages?
    var fileRead: BridgeInvalidCandidateFiles?

    var candidate: BridgeInvalidCandidate { head }

    /// The folder's images, in the folder's order.
    var images: [BridgeMappingImage] { imageRead?.images ?? [] }

    /// Every other file, in the folder's order.
    var files: [BridgeMappingFile] { fileRead?.files ?? [] }
}
