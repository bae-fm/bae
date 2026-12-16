#if DEBUG
    import BaeKit
    import Foundation

    /// The editor answers a person-page test supplies for the person it edits.
    public struct FakePersonEditor: Sendable {
        let text: @Sendable (String?) -> BridgePersonEditText
        let pictures: BridgePersonPictures
        let sourceMenus: BridgePersonSourceMenus
        let sourcePictures: BridgePersonSourcePictures
        let sourceImage: Data?
        let catalog: [String: BridgeCatalogSearchState]
        let mergePreview: BridgeMergePreview?
        let editedHead: BridgePersonHead?
        let linkedHead: BridgePersonHead?
        let mergedHead: BridgePersonHead?

        public init(
            text: @escaping @Sendable (String?) -> BridgePersonEditText,
            pictures: BridgePersonPictures,
            sourceMenus: BridgePersonSourceMenus,
            sourcePictures: BridgePersonSourcePictures,
            sourceImage: Data? = nil,
            catalog: [String: BridgeCatalogSearchState] = [:],
            mergePreview: BridgeMergePreview? = nil,
            editedHead: BridgePersonHead? = nil,
            linkedHead: BridgePersonHead? = nil,
            mergedHead: BridgePersonHead? = nil
        ) {
            self.text = text
            self.pictures = pictures
            self.sourceMenus = sourceMenus
            self.sourcePictures = sourcePictures
            self.sourceImage = sourceImage
            self.catalog = catalog
            self.mergePreview = mergePreview
            self.editedHead = editedHead
            self.linkedHead = linkedHead
            self.mergedHead = mergedHead
        }
    }
#endif
