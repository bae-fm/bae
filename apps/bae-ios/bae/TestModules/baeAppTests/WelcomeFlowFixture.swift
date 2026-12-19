import BaeKit
import FakeCore

/// The codes, saved codes and states the welcome's flows run on.
enum WelcomeFlowFixture {
    static let inviter = "Lena Torvell"
    static let libraryName = "Household"
    static let confirmation = "4821"

    static let inviteCode = "INVI-TE0001"
    static let pairingCode = "PAIR-0001"
    static let restoreCode = "REST-ORE0001"
    static let restoreCodeWithoutKey = "REST-ORE0002"

    static let location = BridgeStorageLocation.s3(
        bucket: "household-music",
        region: "eu-west-1",
        endpoint: nil,
        profile: nil
    )

    private static func metadata(carriesS3Key: Bool) -> BridgeCodeMetadata {
        BridgeCodeMetadata(
            libraryId: "library-1",
            memberId: "member-1",
            provider: .s3,
            location: location,
            oauthAccess: nil,
            carriesS3Key: carriesS3Key
        )
    }

    static let codes: [String: BridgeCodeInfo] = [
        inviteCode: .invite(
            invite: BridgeInviteInfo(
                metadata: metadata(carriesS3Key: true),
                libraryName: libraryName,
                inviter: inviter
            )
        ),
        pairingCode: .pairing(metadata: metadata(carriesS3Key: true)),
        restoreCode: .restore(metadata: metadata(carriesS3Key: true)),
        restoreCodeWithoutKey: .restore(metadata: metadata(carriesS3Key: false)),
    ]

    static let waiting = BridgeBootstrapState(
        status: .waitingForApproval(confirmation: confirmation),
        cancellable: false
    )

    /// A host that reads the fixture's codes and lists `libraries` and
    /// `savedCodes`.
    static func host(
        libraries: [BridgeLibrary] = [.fake(id: "welcome-library", name: "Practice")],
        savedCodes: [BridgeSavedRestoreEntry] = []
    ) -> FakeBridgeHost {
        let host = FakeBridgeHost(libraries: libraries)
        host.codes.change { $0 = codes }
        host.savedCodes.change { $0 = savedCodes }
        return host
    }
}

/// A saved restore code for the library Studio.
final class FakeSavedRestoreCode: BridgeSavedRestoreCode, @unchecked Sendable {
    init() {
        super.init(noHandle: BridgeSavedRestoreCode.NoHandle())
    }

    required init(unsafeFromHandle handle: UInt64) {
        preconditionFailure("a fake saved code is made by init()")
    }

    override func info() -> BridgeSavedRestoreCodeInfo {
        BridgeSavedRestoreCodeInfo(
            name: "Studio",
            libraryId: "library-9",
            location: WelcomeFlowFixture.location,
            oauthAccess: nil,
            hasS3Credentials: true
        )
    }
}
