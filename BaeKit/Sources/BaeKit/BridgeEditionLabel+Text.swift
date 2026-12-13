extension BridgeEditionLabel {
    /// The label's name, then its catalog numbers after a space, the numbers
    /// joined with the catalog's list separator; a number with no label
    /// stands alone.
    var text: String {
        [
            name,
            catalogNumbers.joined(
                separator: localizedCoreString("core.label.list_separator")
            ),
        ]
        .compactMap { $0 }
        .filter { !$0.isEmpty }
        .joined(separator: " ")
    }
}
