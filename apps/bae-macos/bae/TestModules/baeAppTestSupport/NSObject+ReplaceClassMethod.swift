import ObjectiveC

extension NSObject {
    /// Replaces a class method of this class until the process ends, and stops
    /// the process when the class has no such method.
    static func replaceClassMethod(
        _ selector: Selector,
        with implementation: IMP
    ) {
        guard let method = class_getClassMethod(self, selector) else {
            preconditionFailure("\(self) has no class method \(selector)")
        }
        method_setImplementation(method, implementation)
    }
}
