//! The country that each area is in.

use super::super::database::Database;
use super::super::rows::{rows, ById};
use crate::BuildError;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// The type of an area that is a country.
const COUNTRY: u32 = 1;

/// The code that musicbrainz.org states as the country of an artist in each
/// area: the area's own code, or the code of the nearest country that contains
/// the area. Of two countries as near, the code that sorts first.
pub(super) fn countries(tables: &Path, database: &Database) -> Result<ById<String>, BuildError> {
    // The relationship runs from the area that contains the other.
    let mut containing: HashMap<u32, Vec<u32>> = HashMap::new();
    rows(tables, "l_area_area", |row| {
        if database.link_type_name(row.number(0)?)? == "part of" {
            containing.entry(row.number(2)?).or_default().push(row.number(1)?);
        }
        Ok(())
    })?;
    let mut nations = HashSet::new();
    rows(tables, "area", |row| {
        if row.optional(2)? == Some(COUNTRY) {
            nations.insert(row.number(0)?);
        }
        Ok(())
    })?;

    let mut countries = ById::default();
    for (area, code) in database.countries.iter() {
        countries.put(area, code.clone());
    }
    for &area in containing.keys() {
        if database.countries.get(area).is_some() {
            continue;
        }
        let mut seen = HashSet::from([area]);
        let mut nearest = vec![area];
        while !nearest.is_empty() {
            let next = nearest.iter().filter_map(|area| containing.get(area)).flatten().copied();
            nearest = next.filter(|area| seen.insert(*area)).collect();
            let codes = nearest.iter().filter(|area| nations.contains(area));
            if let Some(code) = codes.filter_map(|area| database.countries.get(*area)).min() {
                countries.put(area, code.clone());
                break;
            }
        }
    }
    Ok(countries)
}
