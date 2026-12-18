#if DEBUG
    import BaeKit

    extension FakeAppHandle {
        /// The history a new read of `list` asks, and whose plays it asks. A
        /// test that gave none gave no list to read, so the read stops it.
        func historyRead(of list: BridgeList, _ read: String)
            -> (FakeHistory, String?)
        {
            guard let history else {
                preconditionFailure(
                    "a fake core's \(read) read asked \(list), which its test gave no history"
                )
            }
            line.nextRead(of: "\(list)")
            switch list {
            case .history(let member):
                line.record("\(read).history", member ?? "everyone")
                return (history, member)
            }
        }
    }
#endif
