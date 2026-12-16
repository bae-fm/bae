#if DEBUG
    import BaeKit
    import Foundation

    /// The editor answers a person-page test supplies for the person it edits.
    public struct FakePersonEditor: Sendable {
        let personId: String
        let text: @Sendable (String?) -> BridgePersonEditText
        let sourceMenus: BridgePersonSourceMenus
        let sourceImage: Data
        let catalog: [String: BridgeCatalogSearchState]
        let editedHead: BridgePersonHead
        let linkedHead: BridgePersonHead
        let mergedHead: BridgePersonHead

        public init(
            personId: String,
            text: @escaping @Sendable (String?) -> BridgePersonEditText,
            sourceMenus: BridgePersonSourceMenus,
            sourceImage: Data,
            catalog: [String: BridgeCatalogSearchState],
            editedHead: BridgePersonHead,
            linkedHead: BridgePersonHead,
            mergedHead: BridgePersonHead
        ) {
            self.personId = personId
            self.text = text
            self.sourceMenus = sourceMenus
            self.sourceImage = sourceImage
            self.catalog = catalog
            self.editedHead = editedHead
            self.linkedHead = linkedHead
            self.mergedHead = mergedHead
        }
    }
#endif
