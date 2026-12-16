#if DEBUG
    import BaeKit

    extension BridgeRestoreCodeShare {
        /// A restore code of two groups, masked to its first group and its
        /// last.
        public static let fake = BridgeRestoreCodeShare(
            code: "CVR1 UJZD EGXD 3MNB",
            maskedGroups: ["CVR1", "••••", "••••", "3MNB"],
            qrText: "CVR1UJZDEGXD3MNB"
        )
    }
#endif
