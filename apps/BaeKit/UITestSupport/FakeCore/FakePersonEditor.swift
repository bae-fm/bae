#if DEBUG
    import BaeKit
    import Foundation

    /// The editor answers a person-page test supplies for the person it edits.
    public struct FakePersonEditor: Sendable {
        let text: @Sendable (String?) -> BridgePersonEditText
        let sourceMenus: @Sendable (String?) -> BridgePersonSourceMenus
        let sourceImage: Data
        let catalog: [String: BridgeCatalogSearchState]
        let editedHead: BridgePersonHead
        let linkedHead: BridgePersonHead
        let mergedHead: BridgePersonHead
        var personId: String { editedHead.personId }

        public init(
            text: @escaping @Sendable (String?) -> BridgePersonEditText,
            sourceMenus:
                @escaping @Sendable (String?) -> BridgePersonSourceMenus,
            sourceImage: Data,
            catalog: [String: BridgeCatalogSearchState],
            editedHead: BridgePersonHead,
            linkedHead: BridgePersonHead,
            mergedHead: BridgePersonHead
        ) {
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
