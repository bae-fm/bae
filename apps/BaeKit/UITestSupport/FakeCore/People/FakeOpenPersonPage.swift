#if DEBUG
    import BaeKit
    import Foundation

    /// A person's page that the app says is open, which the call log hears
    /// close once the app keeps it no more.
    final class FakeOpenPersonPage: BridgeOpenPersonPage, @unchecked Sendable {
        private let line: OwedAnswers
        private let personId: String

        init(line: OwedAnswers, personId: String) {
            self.line = line
            self.personId = personId
            super.init(noHandle: BridgeOpenPersonPage.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake page is made by init(line:personId:)")
        }

        deinit {
            line.record("closePersonPage", personId)
        }
    }
#endif
