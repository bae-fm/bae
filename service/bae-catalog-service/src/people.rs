//! What both catalogs' answers about people are made of: a page of a stored
//! list, and the search of artists by name.

use crate::catalog::{Keyed, Reader};
use crate::format::{self, decode_numbers, File, Kind, PagedList};
use crate::search::{search, Order, Search};
use crate::serve::{Failure, Host};
use crate::text;

/// The entries of a stored list from `offset`, at most `limit` of them.
pub(crate) async fn page<H: Host>(
    reader: &Reader<'_, H>,
    list: PagedList,
    offset: u32,
    limit: u32,
) -> Result<Vec<Vec<u8>>, Failure> {
    let to = offset.saturating_add(limit).min(list.entries);
    if offset >= to {
        return Ok(Vec::new());
    }
    let numbers: Vec<u32> = list.documents(offset, to).collect();
    let documents = reader.documents(File::Pages, &numbers).await?;
    Ok(documents
        .iter()
        .flat_map(|document| format::entries(document))
        .skip(offset as usize % format::PAGE)
        .take((to - offset) as usize)
        .map(<[u8]>::to_vec)
        .collect())
}

/// What the matches file has of the artists that `name` finds, at most
/// `limit`: those one of whose names is the typed one, and then those whose
/// names have each of its words. Artists of one rank come in the order of
/// their numbers, the one with the most releases first.
pub(crate) async fn search_artists<H: Host>(
    reader: &Reader<'_, H>,
    name: &str,
    limit: usize,
) -> Result<Vec<Vec<u8>>, Failure> {
    let words = text::name(name);
    if words.is_empty() {
        return Ok(Vec::new());
    }
    let key = Kind::Name.key(words.as_bytes());
    let value = reader.values(Keyed::People, &[key]).await?.pop().flatten();
    let named = value.map(|value| decode_numbers(&value)).transpose()?.unwrap_or_default();
    let mut numbers: Vec<u32> = named.iter().copied().take(limit).collect();
    if numbers.len() < limit {
        let mut asked = Search { keyed: Keyed::People, order: Order::Number, ..Search::default() };
        asked.add_words(name, &[Kind::NameWord]);
        // Those of the name are found again, and take no place twice.
        let found = search(reader, &asked, 0, limit + numbers.len()).await?;
        let more =
            found.documents.into_iter().filter(|number| named.binary_search(number).is_err());
        numbers.extend(more.take(limit - numbers.len()));
    }
    reader.documents(File::Matches, &numbers).await
}
