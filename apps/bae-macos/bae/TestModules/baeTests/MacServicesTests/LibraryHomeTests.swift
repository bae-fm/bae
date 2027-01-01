import BaeKit
import BaeKitServices
import Testing

@testable import Fixtures
@testable import MacServices

/// Where a library is kept, and what the Mac says of a release there.
@Suite("The library's home")
struct LibraryHomeTests {
    @Test("a library stored with a provider, or not synced, is in the cloud")
    func aProviderIsTheCloud() {
        #expect(LibraryHome(PreviewData.previewDropboxStorage) == .cloud)
        #expect(LibraryHome(nil) == .cloud)
    }

    @Test("a library kept by a computer is on this one or another by name")
    func aComputerIsThisOneOrAnother() {
        #expect(LibraryHome(.ownComputer(computer: nil)) == .thisComputer)
        #expect(
            LibraryHome(.ownComputer(computer: "Studio Mac"))
                == .computer("Studio Mac")
        )
    }

    @Test("a release there is named by the cloud, this Mac or the computer")
    func aHomeNamesWhereTheLibraryIsKept() {
        let homes: [LibraryHome] = [
            .cloud, .thisComputer, .computer("Studio Mac"),
        ]
        #expect(homes.map(\.name) == ["Cloud", "This Mac", "Studio Mac"])
        #expect(
            homes.map(\.restingLine)
                == ["In cloud", "On this Mac", "On Studio Mac"]
        )
        // The Mac that keeps the library moves nothing.
        let moving: [LibraryHome] = [.cloud, .computer("Studio Mac")]
        #expect(
            moving.map(\.moveLabel) == ["Move to cloud", "Move to Studio Mac"]
        )
        #expect(
            moving.map(\.moveFailedLabel) == [
                "Could not move to the cloud", "Could not move to Studio Mac",
            ]
        )
    }

    @MainActor
    @Test("an import goes to one place in a library this Mac keeps")
    func anImportStaysOnTheKeepingComputer() {
        func chooses(_ storage: BridgeStorageLocation) -> Bool {
            PreviewData.connectedConfigStore(storage: storage)
                .choosesImportDestination
        }
        #expect(chooses(PreviewData.previewStorage))
        #expect(chooses(.ownComputer(computer: "Studio Mac")))
        #expect(!chooses(.ownComputer(computer: nil)))
        #expect(!PreviewData.configStore().choosesImportDestination)
    }
}
