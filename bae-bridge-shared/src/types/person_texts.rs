/// What the person editor's text read is asked: the person, and the library
/// language its fields show, or none for the library's first.
#[derive(Debug, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct BridgePersonEditTextRequest {
    pub person_id: String,
    pub language: Option<String>,
}
