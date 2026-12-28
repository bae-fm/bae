#if DEBUG
    import BaeKit

    final class FakeAlbumSectionsRead: AlbumSectionsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<[BridgeLibraryBrowseSection]>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            result: Result<[BridgeLibraryBrowseSection], any Error>
        ) {
            values = PullQueue(
                line: line,
                name: "AlbumSectionsSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: AlbumSectionsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake sections read is made by init(line:result:)"
            )
        }

        func owe(_ sections: Result<[BridgeLibraryBrowseSection], any Error>) {
            values.owe(sections)
        }

        override func next() async throws -> [BridgeLibraryBrowseSection] {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
