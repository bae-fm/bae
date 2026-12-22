use std::fmt;

use bae_bridge_albums::BridgeNameLink;
use bae_bridge_shared::{
    bridge_credit_join_key, BridgeCreditJoin, BridgeCreditLine, BridgeCreditRole, BridgePersonLink,
    BridgeTermLabel,
};
use icu_list::parts::ELEMENT;
use writeable::{Part, PartsWrite, Writeable};

use super::BridgeText;
use crate::strings::{CreditJoinPart, Strings};

#[derive(Debug, PartialEq, Eq)]
pub struct NameRun {
    pub text: String,
    pub page: Option<BridgePersonLink>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct NameSentence {
    pub runs: Vec<NameRun>,
}

impl NameSentence {
    pub fn people(people: &[BridgeNameLink], lead: Option<&str>, strings: &Strings) -> Self {
        let mut runs = Vec::new();
        if let Some(lead) = lead {
            runs.push(NameRun { text: format!("{lead} "), page: None });
        }
        runs.extend(list_runs(
            strings,
            people.iter().map(|person| (person.name.as_str(), Some(&person.link))),
        ));
        Self { runs }
    }

    pub fn text(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }
}

pub trait CreditLineText {
    fn name_sentence(&self, strings: &Strings) -> NameSentence;
}

impl CreditLineText for BridgeCreditLine {
    fn name_sentence(&self, strings: &Strings) -> NameSentence {
        let mut runs = Vec::new();
        let mut start = 0;
        let mut preceding_join = None;
        for (index, name) in self.names.iter().enumerate() {
            if name.join.is_none() && index + 1 < self.names.len() {
                continue;
            }
            let after = list_runs(
                strings,
                self.names[start..=index]
                    .iter()
                    .map(|name| (name.name.as_str(), name.link.as_ref())),
            );
            runs = match preceding_join {
                None => after,
                Some(join) => join_runs(strings, join, runs, after),
            };
            start = index + 1;
            preceding_join = name.join.as_ref();
        }
        NameSentence { runs }
    }
}

impl BridgeText for BridgeCreditLine {
    fn text(&self, strings: &Strings) -> String {
        self.name_sentence(strings).text()
    }
}

fn list_runs<'a>(
    strings: &Strings,
    names: impl Iterator<Item = (&'a str, Option<&'a BridgePersonLink>)> + Clone,
) -> Vec<NameRun> {
    let mut sink = ListRuns {
        runs: Vec::new(),
        text: String::new(),
        pages: names.clone().map(|(_, page)| page),
    };
    strings
        .list()
        .format(names.map(|(name, _)| name))
        .write_to_parts(&mut sink)
        .expect("writing name runs cannot fail");
    sink.runs
}

struct ListRuns<Pages> {
    runs: Vec<NameRun>,
    text: String,
    pages: Pages,
}

impl<Pages> fmt::Write for ListRuns<Pages> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.text.push_str(text);
        Ok(())
    }
}

impl<'a, Pages: Iterator<Item = Option<&'a BridgePersonLink>>> PartsWrite for ListRuns<Pages> {
    type SubPartsWrite = Self;

    fn with_part(
        &mut self,
        part: Part,
        mut write: impl FnMut(&mut Self) -> fmt::Result,
    ) -> fmt::Result {
        write(self)?;
        let text = std::mem::take(&mut self.text);
        if part == ELEMENT {
            let page = self.pages.next().expect("the formatter writes one part per name");
            self.runs.push(NameRun { text, page: page.cloned() });
        } else if !text.is_empty() {
            self.runs.push(NameRun { text, page: None });
        }
        Ok(())
    }
}

fn join_runs(
    strings: &Strings,
    join: &BridgeCreditJoin,
    mut before: Vec<NameRun>,
    mut after: Vec<NameRun>,
) -> Vec<NameRun> {
    let parts = match bridge_credit_join_key(join.clone()) {
        Some(key) => strings.credit_join(&key),
        None => None,
    };
    let Some(parts) = parts else {
        let text = match join {
            BridgeCreditJoin::Unrecognized { text } => text.clone(),
            _ => " ".into(),
        };
        before.push(NameRun { text, page: None });
        before.append(&mut after);
        return before;
    };
    assemble_join(before, after, parts)
}

pub(super) fn assemble_join(
    mut before: Vec<NameRun>,
    mut after: Vec<NameRun>,
    parts: Vec<CreditJoinPart>,
) -> Vec<NameRun> {
    let mut runs = Vec::new();
    for part in parts {
        match part {
            CreditJoinPart::Before if runs.is_empty() => runs = std::mem::take(&mut before),
            CreditJoinPart::Before => runs.append(&mut before),
            CreditJoinPart::After => runs.append(&mut after),
            CreditJoinPart::Literal(text) => runs.push(NameRun { text: text.into(), page: None }),
        }
    }
    runs
}

impl BridgeText for BridgeCreditRole {
    fn text(&self, strings: &Strings) -> String {
        let role = self.role.text(strings);
        if self.qualifiers.is_empty() {
            return role;
        }
        let qualifiers: Vec<_> = self.qualifiers.iter().map(|label| label.text(strings)).collect();
        let qualifiers = strings.list().format_to_string(qualifiers.iter().map(String::as_str));
        text!(strings, Core, "core.credit.qualified", role, qualifiers).into_owned()
    }
}

impl BridgeText for BridgeTermLabel {
    fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Localized { key } => strings.core(key, &[]).into_owned(),
            Self::Verbatim { text } => text.clone(),
        }
    }
}
