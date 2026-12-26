import BaeKit

#if DEBUG
    /// A saved restore code made from a fixture, for shots and tests: it
    /// answers `info()` itself instead of asking core. It has no core object
    /// behind it, so passing it to a bridge call crashes.
    public final class PreviewSavedRestoreCode: BridgeSavedRestoreCode,
        @unchecked Sendable
    {
        private let fixture: BridgeSavedRestoreCodeInfo

        public init(_ fixture: BridgeSavedRestoreCodeInfo) {
            self.fixture = fixture
            super.init(noHandle: NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a preview saved restore code is made from a fixture"
            )
        }

        public override func info() -> BridgeSavedRestoreCodeInfo {
            fixture
        }

        /// Saved codes the shots on every platform list: two libraries
        /// that share a name in different storage, and one in iCloud.
        public static let samples: [BridgeSavedRestoreCodeInfo] = [
            BridgeSavedRestoreCodeInfo(
                name: "Home Library",
                libraryId: "saved-01",
                location: .s3(
                    bucket: "music-library",
                    region: "us-east-1",
                    endpoint: "storage.example.com",
                    profile: nil
                ),
                oauthAccess: nil,
                hasS3Credentials: true
            ),
            BridgeSavedRestoreCodeInfo(
                name: "Home Library",
                libraryId: "saved-02",
                location: .dropbox(
                    location: .appFolder,
                    accountLabel: "ana@example.com",
                    folderLabel: nil
                ),
                oauthAccess: .dropbox(access: .appFolder),
                hasS3Credentials: false
            ),
            BridgeSavedRestoreCodeInfo(
                name: "Shared Library",
                libraryId: "saved-03",
                location: .cloudKit(
                    container: "iCloud.fm.bae.desktop",
                    owner: "owner",
                    zone: "zone"
                ),
                oauthAccess: nil,
                hasS3Credentials: false
            ),
        ]

        /// What the saved-code list reads in shots: the sample codes,
        /// then an entry saved in a format bae can't read.
        public static var entries: [BridgeSavedRestoreEntry] {
            samples.map { .readable(code: PreviewSavedRestoreCode($0)) }
                + [
                    .unreadable(
                        libraryId: "6f1c2a9e-4b7d-4e2a-9c3f-2d8e5b1a7c40",
                        reason: .format
                    )
                ]
        }
    }

    extension BridgeSavedRestoreListing {
        /// What core lists when the keychain has `entries`, for shots and
        /// tests.
        public static func preview(_ entries: [BridgeSavedRestoreEntry])
            -> BridgeSavedRestoreListing
        {
            BridgeSavedRestoreListing(
                entries: entries,
                hasEntries: !entries.isEmpty
            )
        }
    }
#endif
