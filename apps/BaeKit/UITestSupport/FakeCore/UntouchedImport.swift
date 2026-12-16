#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    #if os(macOS)
        /// The import area, which the app service reads its import list and live
        /// queries from when it is built. The tests that build the service call
        /// nothing else on it.
        public final class UntouchedImport: BridgeImport, @unchecked Sendable {
            public init() {
                super.init(noHandle: BridgeImport.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                super.init(unsafeFromHandle: handle)
            }

            public override func importList() -> ImportList {
                UntouchedImportList()
            }
        }

        /// The import tab's list, which the app service hands to the import
        /// selection when it is built. The tests that build the service never act
        /// on the selection, so no call reaches it.
        public final class UntouchedImportList: ImportList, @unchecked Sendable
        {
            public init() {
                super.init(noHandle: ImportList.NoHandle())
            }

            public required init(unsafeFromHandle handle: UInt64) {
                super.init(unsafeFromHandle: handle)
            }
        }
    #endif
#endif
