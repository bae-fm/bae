import BaeKit
import Foundation

/// The storage, keys and restore code the Sync and device boards show: an
/// S3 library on a home server, and Dropbox and OneDrive folders in the
/// person's account, and a library on the person's Mac.
enum BoardSync {
    static let s3 = BridgeStorageLocation.s3(
        bucket: "my-bucket",
        region: "us-east-1",
        endpoint: "https://s3.home.lan",
        profile: nil
    )

    static let dropbox = BridgeStorageLocation.dropbox(
        location: .sharedFolder(namespaceId: "1234567890"),
        accountLabel: "name@example.com",
        folderLabel: BridgeFolderLabel(
            name: "Music",
            webUrl: "https://www.dropbox.com/home/Music"
        )
    )

    static let oneDrive = BridgeStorageLocation.oneDrive(
        driveId: "drive-1",
        folderId: "folder-1",
        accountLabel: "name@example.com",
        folderLabel: BridgeFolderLabel(
            name: "Music Library",
            webUrl: "https://onedrive.live.com/?id=folder-1"
        )
    )

    static let iCloud = BridgeStorageLocation.cloudKit(
        container: "iCloud.fm.bae",
        owner: "owner",
        zone: "zone"
    )

    /// The computer that keeps the boards' library, where no cloud does.
    static let computer = "Ana’s Mac"

    static let keptOn = BridgeStorageLocation.ownComputer(computer: computer)

    /// The home the sync status names for a library at `location`, connected
    /// by `route` when a computer keeps it.
    static func cloudHome(
        of location: BridgeStorageLocation,
        route: BridgeComputerRoute? = nil
    ) -> BridgeCloudHome {
        switch location {
        case .ownComputer(let computer?): .keptOn(computer: computer, route: route)
        case .ownComputer(nil): .keptHere
        case .s3, .dropbox, .oneDrive, .cloudKit, .storageService: .recorded(location: location)
        }
    }

    /// Ana's Mac has not answered since 2:14 PM, and the library last synced
    /// two hours ago.
    @MainActor
    static var noAnswer: BridgeSyncShown {
        let waiting = BridgeMessage(
            key: "core.sync.status.waiting_for_computer",
            args: [BridgeMessageArg(name: "computer", value: computer)]
        )
        return BridgeSyncShown(
            status: waiting,
            shortStatus: waiting,
            tone: .neutral,
            cause: .computerNotReached(
                computer: computer,
                since: Calendar.current.date(
                    bySettingHour: 14,
                    minute: 14,
                    second: 0,
                    of: BaeShotLook.clock
                ),
                unsentChanges: false
            ),
            fix: .retryNow,
            lastSynced: BaeShotLook.clock.addingTimeInterval(-2 * 3_600)
        )
    }

    /// An original that a pin of the boards' library waits for.
    static let missingOriginal = BridgeAwaitedOriginal(
        fileName: "01 Harbor Lights.flac",
        problem: .missing,
        computer: computer
    )

    /// The key the boards' S3 library records for the person, and the key
    /// that replaces it.
    static let oldKey = "AKIA4EXAMPLEOLD"
    static let newKey = "AKIA4EXAMPLENEW"

    /// The restore code the boards show, as core shares it: in groups of
    /// four, and masked to its first two groups and its last four letters.
    static let restoreCode = BridgeRestoreCodeShare(
        code:
            "CVR1 UJZD EGXD NCF3 2EPF 3DHO DZDO CIS2 JHTL GMXG EDN7 3U55 XTPL PFT7 V4SE H2KV J72C EUVW 75EF R6ED T4SY WB5W KH7D NSIP ZZ7F K4ZR I3R2 WYOJ FLJO OA7L QSAJ 2XUI D5ZZ ZZG6 ZDME N4KH VDGA JGXB ENYJ QWX6 HH75 66TF JGVQ 6KBN XJBT FQXK WOVO MPZO M7WB BR6Q MW4W XFOG O6MV N6A6 WFHY M6L3 VFZ5 ZFKK IBJ5 J6WJ IBAG I3MN B",
        maskedGroups: ["CVR1", "UJZD"] + Array(repeating: "••••", count: 11) + ["3MNB"],
        qrText:
            "CVR1UJZDEGXDNCF32EPF3DHODZDOCIS2JHTLGMXGEDN73U55XTPLPFT7V4SEH2KVJ72CEUVW75EFR6EDT4SYWB5WKH7DNSIPZZ7FK4ZRI3R2WYOJFLJOOA7LQSAJ2XUID5ZZZZG6ZDMEN4KHVDGAJGXBENYJQWX6HH7566TFJGVQ6KBNXJBTFQXKWOVOMPZOM7WBBR6QMW4WXFOGO6MVN6A6WFHYM6L3VFZ5ZFKKIBJ5J6WJIBAGI3MNB"
    )
}
