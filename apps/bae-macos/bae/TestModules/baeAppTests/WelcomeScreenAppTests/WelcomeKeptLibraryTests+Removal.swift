import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWelcomeTestSupport

/// Spec, §6.5: removing or deleting, from the welcome window, a library that a
/// computer keeps, or the saved code of one.
extension WelcomeKeptLibraryTests {
    private nonisolated static let computer = "Ana’s Mac"
    private static let library = BridgeLibrary.fake(
        name: "Home library",
        state: .openable(storage: .ownComputer(computer: computer))
    )

    @Test(
        "Delete on the Mac that keeps the library says that sync ends, and deletes it",
        arguments: [
            (
                .openable(storage: .ownComputer(computer: nil)),
                "removeClosedLibrary"
            ),
            (
                .unreadable(
                    error: .Diagnostic(
                        category: .databaseDamaged,
                        detail: "damaged"
                    )
                ),
                "removeUnopenableLibrary"
            ),
        ] as [(BridgeLibraryState, String)]
    )
    func deletingTheKeptLibrarySaysThatSyncEnds(
        state: BridgeLibraryState,
        call: String
    ) async throws {
        var library = BridgeLibrary.fake(
            name: "Home library",
            state: state,
            offersOpen: call == "removeClosedLibrary"
        )
        library.keptHere = true
        try await WelcomeWindow.with(libraries: [library]) { welcome in
            try await welcome.withKeyFocus {
                try await welcome.askToRemove("Delete…")
                let words = try welcome.words()
                #expect(
                    words.contains {
                        $0.hasPrefix("Sync will end for your other devices")
                    },
                    "\(words)"
                )
                #expect(welcome.calls(call).isEmpty)
                try welcome.press("Delete")
                try await welcome.settle {
                    try welcome.control("Create new library…") != nil
                }
            }
            #expect(welcome.calls(call) == [library.id])
        }
    }

    @Test(
        "Remove says that the computer does not answer, and beside it what would be lost",
        arguments: [false, true]
    )
    func removeSaysThatTheComputerDoesNotAnswer(holdsUnsent: Bool)
        async throws
    {
        try await WelcomeWindow.with(
            libraries: [Self.library],
            prepare: { host in
                host.removals.before.change {
                    $0 = BridgeBeforeRemoval(
                        holdsUnsent: holdsUnsent,
                        computerAway: Self.computer
                    )
                }
            },
            { welcome in
                try await welcome.withKeyFocus {
                    try await welcome.askToRemove()
                    let words = try welcome.words()
                    #expect(
                        words.contains {
                            $0.contains("\(Self.computer) does not answer.")
                        },
                        "\(words)"
                    )
                    #expect(
                        words.contains { $0.contains("will be lost") }
                            == holdsUnsent,
                        "\(words)"
                    )
                    #expect(try welcome.control("Remove")?.enabled == true)
                }
                #expect(welcome.calls("removeClosedLibrary").isEmpty)
            }
        )
    }

    @Test(
        "Deleting a saved code says that nothing goes from the computer that keeps the library",
        arguments: [
            (.ownComputer(computer: computer), computer),
            // A code from before the computer first served the library.
            (nil, "Kept on a computer"),
        ] as [(BridgeStorageLocation?, String)]
    )
    func deletingASavedCodeNamesTheComputer(
        location: BridgeStorageLocation?,
        place: String
    ) async throws {
        let code = BridgeSavedRestoreCodeInfo(
            name: "Studio",
            libraryId: "library-9",
            location: location,
            oauthAccess: nil,
            s3Key: .unused
        )
        try await WelcomeWindow.with(
            prepare: { host in
                host.savedCodes.change {
                    $0 = [.readable(code: PreviewSavedRestoreCode(code))]
                }
            },
            { welcome in
                #expect(try welcome.shows(place))
                try await welcome.withKeyFocus {
                    try await welcome.askToRemove("Delete…")
                    let words = try welcome.words()
                    #expect(
                        words.contains {
                            $0.hasSuffix(
                                "or anything on this Mac or on the computer that keeps the library."
                            )
                        },
                        "\(words)"
                    )
                }
            }
        )
    }
}
