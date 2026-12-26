//! A web address as the library stores it: its text, in a column that is NULL
//! where there is none.

use crate::DbError;
use url::Url;

/// The address a column's text records, or none for NULL. Text that is no
/// address is a store nothing here wrote; `column` names it in that error.
pub fn decode(column: &'static str, stored: Option<&str>) -> Result<Option<Url>, DbError> {
    stored
        .map(|address| {
            Url::parse(address).map_err(|_unparsed| DbError::unreadable(column, address))
        })
        .transpose()
}
