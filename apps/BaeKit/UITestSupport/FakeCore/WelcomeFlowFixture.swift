#if DEBUG
    import BaeKit

    /// The codes, saved codes and states the welcome's flows run on.
    public enum WelcomeFlowFixture {
        public static let inviter = "Lena Torvell"
        public static let libraryName = "Household"
        public static let confirmation = "4821"

        public static let inviteCode = "INVI-TE0001"
        public static let pairingCode = "PAIR-0001"
        public static let restoreCode = "REST-ORE0001"
        public static let restoreCodeWithoutKey = "REST-ORE0002"

        public static let location = BridgeStorageLocation.s3(
            bucket: "household-music",
            region: "eu-west-1",
            endpoint: nil,
            profile: nil
        )

        /// The invite that `inviteCode` reads as.
        public static let invite = BridgeInviteInfo(
            metadata: metadata(carriesS3Key: true),
            libraryName: libraryName,
            inviter: inviter
        )

        static func metadata(carriesS3Key: Bool) -> BridgeCodeMetadata {
            BridgeCodeMetadata(
                libraryId: "library-1",
                memberId: "member-1",
                provider: .s3,
                location: location,
                oauthAccess: nil,
                carriesS3Key: carriesS3Key
            )
        }

        public static let codes: [String: BridgeCodeInfo] = [
            inviteCode: .invite(invite: invite),
            pairingCode: .pairing(metadata: metadata(carriesS3Key: true)),
            restoreCode: .restore(metadata: metadata(carriesS3Key: true)),
            restoreCodeWithoutKey: .restore(
                metadata: metadata(carriesS3Key: false)
            ),
        ]

        public static let waiting = BridgeBootstrapState(
            status: .waitingForApproval(confirmation: confirmation),
            cancellable: false
        )

        /// A host that reads the fixture's codes and lists `libraries` and
        /// `savedCodes`.
        public static func host(
            libraries: [BridgeLibrary] = [
                .fake(id: "welcome-library", name: "Practice")
            ],
            savedCodes: [BridgeSavedRestoreEntry] = []
        ) -> FakeBridgeHost {
            let host = FakeBridgeHost(libraries: libraries)
            host.codes.change { $0 = codes }
            host.savedCodes.change { $0 = savedCodes }
            return host
        }
    }

    /// A join under way from the fixture's invite.
    public final class FakeUnfinishedJoin: BridgeUnfinishedJoin,
        @unchecked Sendable
    {
        public init() {
            super.init(noHandle: BridgeUnfinishedJoin.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake unfinished join is made by init()")
        }

        public override func info() -> BridgeInviteInfo {
            WelcomeFlowFixture.invite
        }
    }

    /// A restore onto this device that stopped partway, of the library the
    /// fixture's restore codes name.
    public final class FakeUnfinishedRestore: BridgeUnfinishedRestore,
        @unchecked Sendable
    {
        public init() {
            super.init(noHandle: BridgeUnfinishedRestore.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake unfinished restore is made by init()")
        }

        public override func info() -> BridgeCodeMetadata {
            WelcomeFlowFixture.metadata(carriesS3Key: true)
        }
    }

    /// A saved restore code for the library Studio.
    public final class FakeSavedRestoreCode: BridgeSavedRestoreCode,
        @unchecked Sendable
    {
        public init() {
            super.init(noHandle: BridgeSavedRestoreCode.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake saved code is made by init()")
        }

        public override func info() -> BridgeSavedRestoreCodeInfo {
            BridgeSavedRestoreCodeInfo(
                name: "Studio",
                libraryId: "library-9",
                location: WelcomeFlowFixture.location,
                oauthAccess: nil,
                hasS3Credentials: true
            )
        }
    }
#endif
