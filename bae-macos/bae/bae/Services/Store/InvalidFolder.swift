import BaeKit
import Foundation

/// A folder that failed validation, as the pane looking into it draws it:
/// the folder's head and, from a read of their own, its images and its other
/// files. A read that returned nothing for the folder holds `nil`.
public struct InvalidFolder: Equatable {
    public var head: BridgeInvalidCandidate
    var imageRead: BridgeCandidateImages?
    var fileRead: BridgeInvalidCandidateFiles?

    /// The folder's images, in the folder's order.
    public var images: [BridgeMappingImage] { imageRead?.images ?? [] }

    /// Every other file, in the folder's order.
    public var files: [BridgeMappingFile] { fileRead?.files ?? [] }
}
