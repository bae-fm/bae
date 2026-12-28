import BaeKit
import FakeCore

@testable import baeImportTestSupport
@testable import baeTestSupport

/// How the fake core refuses one kind of write, a pick or a cover, and takes
/// each other.
extension ImportPaneWriteTests {
    /// Core refuses the pick of the release `refused`, takes each other
    /// pick, and starts the import.
    static func refusePick(of refused: String, on fake: FakeImport) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                var after = candidate
                switch command {
                case .selectRelease(let link)
                where link.record.key == refused:
                    throw ImportPaneFixture.titleRefusal
                case .selectRelease:
                    break
                case .startImport:
                    after.head.importStatus = .importing(
                        step: ImportPaneFixture.importStep
                    )
                default:
                    throw ImportPaneFixture.unexpected(command)
                }
                return after
            }
        }
    }

    /// Core refuses each cover and takes each other write.
    static func refuseCovers(on fake: FakeImport) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                if case .setCover = command {
                    throw ImportPaneFixture.titleRefusal
                }
                return candidate
            }
        }
    }
}
