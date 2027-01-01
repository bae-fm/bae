import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

/// What the welcome boards draw: this iPhone's libraries, the restore codes
/// saved in iCloud Keychain, the invite a join reads, and the steps of the
/// calls the welcome runs.
enum BoardWelcome {
    /// Home music, kept in the Music folder of the person's Dropbox.
    static let homeMusic = BridgeLibrary(
        id: "home",
        name: "Home music",
        path: "/libraries/home",
        state: .openable(
            storage: .dropbox(
                location: .sharedFolder(namespaceId: "8812345"),
                accountLabel: "mara.quill@example.com",
                folderLabel: BridgeFolderLabel(
                    name: "Music",
                    webUrl: "https://www.dropbox.com/home/Music"
                )
            )
        ),
        isActive: false,
        offersOpen: true
    )

    /// Home music, kept on Ana's Mac.
    static let keptHomeMusic = BridgeLibrary(
        id: homeMusic.id,
        name: homeMusic.name,
        path: homeMusic.path,
        state: .openable(storage: BoardSync.keptOn),
        isActive: false,
        offersOpen: true
    )

    /// Odile’s records, which never synced.
    static let odilesRecords = BridgeLibrary(
        id: "records",
        name: "Odile’s records",
        path: "/libraries/records",
        state: .openable(storage: nil),
        isActive: false,
        offersOpen: true
    )

    /// The libraries the welcome boards list.
    static let libraries = [homeMusic, odilesRecords]

    /// A library whose name this iPhone can't read, which its row names by
    /// its id.
    static let nameUnreadable = BridgeLibrary(
        id: "6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14",
        name: nil,
        path: "/libraries/6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14",
        state: .nameUnreadable,
        isActive: false,
        offersOpen: false
    )

    /// How Home music stands in its details: in sync, or holding changes
    /// this iPhone hasn't uploaded, and last synced two hours before the
    /// shots' clock.
    @MainActor
    static func standing(unsent: Bool) -> BridgeLibraryStanding {
        BridgeLibraryStanding(
            state: unsent
                ? .unsentChanges
                : .sync(
                    shown: BridgeSyncShown(
                        status: BridgeMessage(key: "core.sync.synced", args: []),
                        shortStatus: BridgeMessage(key: "core.sync.synced", args: []),
                        tone: .success,
                        cause: nil,
                        fix: nil,
                        lastSynced: nil
                    )
                ),
            lastSynced: BaeShotLook.clock.addingTimeInterval(-2 * 60 * 60)
        )
    }

    /// Where a library is stored that the boards' computer keeps.
    static let keptOn = BridgeStoredAt.computer(name: "Ana’s Mac")

    /// The library whose reset a board asks to confirm: preparing
    /// a reset reads its id as a store id, which is a UUID.
    static let resetLibraryId = "5d0c7a2e-3f41-4b8e-9a6d-2c1e8f7b4a90"

    /// The library whose unfinished join this iPhone can't read.
    static let unreadableInstallationId = "3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81"

    /// The restore codes the saved-codes board lists: a Dropbox library's,
    /// and one saved for a different library, which can't be used.
    static var savedCodes: [BridgeSavedRestoreEntry] {
        [
            .readable(
                code: PreviewSavedRestoreCode(
                    BridgeSavedRestoreCodeInfo(
                        name: "Garden",
                        libraryId: "saved-garden",
                        location: .dropbox(
                            location: .appFolder,
                            accountLabel: "ana@example.com",
                            folderLabel: nil
                        ),
                        oauthAccess: .dropbox(access: .appFolder),
                        s3Key: .unused
                    )
                )
            ),
            .unreadable(libraryId: "7f3c9a1e", reason: .otherLibrary),
        ]
    }

    /// Ana's invite to Home music, kept in her Dropbox.
    static let invite = BridgeInviteInfo(
        metadata: BridgeCodeMetadata(
            libraryId: "home",
            memberId: "ana",
            provider: .dropbox,
            location: .dropbox(
                location: .appFolder,
                accountLabel: "name@example.com",
                folderLabel: nil
            ),
            oauthAccess: nil,
            s3Key: .unused
        ),
        libraryName: "Home music",
        inviter: "Ana"
    )

    /// Ana's invite to Home music, kept on Ana's Mac.
    static let keptInvite = BridgeInviteInfo(
        metadata: keptMetadata,
        libraryName: "Home music",
        inviter: "Ana"
    )

    /// What a code of the library on Ana's Mac says: a code names no computer.
    static let keptMetadata = BridgeCodeMetadata(
        libraryId: "home",
        memberId: "ana",
        provider: .ownComputer,
        location: .ownComputer(computer: nil),
        oauthAccess: nil,
        s3Key: .unused
    )

    /// The code a join or a pairing shows both devices.
    static let confirmation = "412 778"

    /// A restore code for an S3 library whose key the code doesn't hold.
    static let s3RestoreCode = BridgeCodeInfo.restore(
        metadata: BridgeCodeMetadata(
            libraryId: "home",
            memberId: "ana",
            provider: .s3,
            location: .s3(
                bucket: "music-library",
                region: "us-east-1",
                endpoint: nil,
                profile: nil
            ),
            oauthAccess: nil,
            s3Key: .typed
        )
    )

    /// The restore code the Enter code board shows typed.
    static let restoreCode = "CVR1UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XT"

    /// A restore loading the library from its storage, `done` of ten parts
    /// in.
    static func loadingSteps(done: UInt64) -> LatestSource<BridgeBootstrapStep> {
        LatestStream.bootstrapSteps(
            holding: .loading(
                progress: BridgeLoadProgress(
                    step: .streamingLibrary,
                    key: "core.library.load_step.streaming_library",
                    done: done,
                    total: 10,
                    fraction: Double(done) / 10
                )
            )
        )
        .only
    }

    /// An open of a library at `step`.
    static func openSteps(_ step: BridgeOpenProgress) -> LatestSource<BridgeOpenProgress> {
        LatestStream.openProgress(holding: step).only
    }
}
