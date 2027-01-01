//! The text, from what was gathered: one package with a package in it for each kind of thing, each element inside the one
//! that holds it, and the links behind them.

use std::collections::BTreeMap;

use crate::gather::{
    Becomes, CHECKS, Element, FUNCTIONS, Gathered, INTERFACES, LINKS, Line, NOTES, OUTSIDE_RULES,
    PEOPLE, PLACES, REQUIREMENTS, STRUCTURE, text,
};
use crate::names::{Taken, doc, quoted, short, string};
use crate::report::Counting;
use schema::names::record;

const WHAT_THIS_IS: &str = "Written by flo2-core from a design, in SysML version 2. What SysML has no place for was \
                            left out; the export's report says what.";

struct Out {
    text: String,
    deep: usize,
}

impl Out {
    fn line(&mut self, line: &str) {
        self.text.extend(std::iter::repeat_n('\t', self.deep));
        self.text.push_str(line);
        self.text.push('\n');
    }

    fn open(&mut self, line: &str) {
        self.line(&format!("{line} {{"));
        self.deep += 1;
    }

    fn close(&mut self) {
        self.deep -= 1;
        self.line("}");
    }
}

fn name_of(e: &Element) -> &str {
    text(&e.record.properties, "name").unwrap_or_default()
}

pub(crate) fn write(design: Gathered, named: &str, report: &mut Counting) -> String {
    let mut inside: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut outermost: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (id, e) in &design.elements {
        match &e.parent {
            Some(parent) => inside.entry(parent).or_default().push(id),
            None => outermost.entry(e.section).or_default().push(id),
        }
    }
    let whole = design
        .whole
        .as_deref()
        .and_then(|id| design.elements.get(id));
    let mut out = Out {
        text: String::new(),
        deep: 0,
    };
    let mut top = Taken::default();
    out.open(&match whole {
        Some(e) => {
            let (name, _) =
                Taken::ids([e.record.id.as_str()].into_iter()).name(name_of(e), &e.record.id);
            format!(
                "package <{}> {}",
                quoted(&short(&e.record.id)),
                quoted(&name)
            )
        }
        None => format!("package {}", quoted(&top.name(named, "design").0)),
    });
    let mut words: Vec<String> = whole.map(|e| e.doc.clone()).unwrap_or_default();
    words.push(WHAT_THIS_IS.into());
    out.line(&doc(&words.join("\n\n")));
    let mut writing = Writing {
        design: &design,
        inside: &inside,
        report,
    };
    for section in [
        REQUIREMENTS,
        OUTSIDE_RULES,
        INTERFACES,
        FUNCTIONS,
        STRUCTURE,
        PLACES,
        PEOPLE,
        CHECKS,
    ] {
        if let Some(ids) = outermost.get(section) {
            out.open(&format!("package {}", quoted(section)));
            writing.elements(&mut out, ids);
            out.close();
        }
    }
    // A second Project is a package of its own, with its words.
    let other: Vec<&str> = outermost
        .get("")
        .into_iter()
        .flatten()
        .copied()
        .filter(|id| design.whole.as_deref() != Some(*id))
        .collect();
    if !other.is_empty() {
        writing.elements(&mut out, &other);
    }
    if !design.links.is_empty() {
        out.open(&format!("package {}", quoted(LINKS)));
        for l in &design.links {
            out.line(&match &l.name {
                Some(name) => format!("{} {} {}", l.keyword, quoted(name), l.rest),
                None => format!("{} {}", l.keyword, l.rest),
            });
        }
        out.close();
    }
    if let Some(ids) = outermost.get(NOTES) {
        out.open(&format!("package {}", quoted(NOTES)));
        writing.notes(&mut out, ids);
        out.close();
    }
    out.close();
    out.text
}

struct Writing<'a> {
    design: &'a Gathered,
    inside: &'a BTreeMap<&'a str, Vec<&'a str>>,
    report: &'a mut Counting,
}

/// What is still to be written: an element with its name, or the end of one.
enum Next<'a> {
    Write(&'a str, String),
    Close,
}

impl Writing<'_> {
    /// The head of an element: what it is, its id and its name.
    fn named(&mut self, e: &Element, taken: &mut Taken) -> String {
        let id = &e.record.id;
        let name = match self.design.port_types.get(id) {
            Some(name) => name.clone(),
            None => {
                let (name, as_it_was) = taken.name(name_of(e), id);
                if !as_it_was {
                    self.report.otherwise(
                        &e.record.record_type,
                        "Its name goes with its id behind it: another beside it has the same name, or the standard uses it.",
                        id.clone(),
                    );
                }
                name
            }
        };
        format!("{} <{}> {}", e.keyword, quoted(&short(id)), quoted(&name))
    }

    /// The elements `ids`, which stand beside each other, each with everything inside it. What is inside what may go as
    /// deep as the design does, so nothing here calls itself.
    fn elements(&mut self, out: &mut Out, ids: &[&str]) {
        let mut taken = Taken::ids(ids.iter().copied());
        let mut next: Vec<Next<'_>> = Vec::new();
        self.queue(ids, &mut taken, &mut next);
        while let Some(step) = next.pop() {
            let (id, head) = match step {
                Next::Close => {
                    out.close();
                    continue;
                }
                Next::Write(id, head) => (id, head),
            };
            let Some(e) = self.design.elements.get(id) else {
                continue;
            };
            let within = self.inside.get(id).map_or(&[][..], Vec::as_slice);
            if e.doc.is_empty() && e.body.is_empty() && within.is_empty() {
                out.line(&format!("{head};"));
                continue;
            }
            out.open(&head);
            if !e.doc.is_empty() {
                out.line(&doc(&e.doc.join("\n\n")));
            }
            let members = e.body.iter().filter_map(|l| match l {
                Line::Named { id, .. } => Some(id.as_str()),
                Line::Plain(_) => None,
            });
            let mut taken = Taken::ids(within.iter().copied().chain(members));
            for line in &e.body {
                match line {
                    Line::Plain(line) => out.line(line),
                    Line::Named {
                        keyword,
                        id,
                        name,
                        rest,
                    } => {
                        let (name, _) = taken.name(name, id);
                        out.line(&format!(
                            "{keyword} <{}> {}{rest}",
                            quoted(&short(id)),
                            quoted(&name)
                        ));
                    }
                }
            }
            next.push(Next::Close);
            self.queue(within, &mut taken, &mut next);
        }
    }

    /// Put `ids` on `next`, the first on top, each with its head.
    fn queue<'b>(&mut self, ids: &[&'b str], taken: &mut Taken, next: &mut Vec<Next<'b>>) {
        let from = next.len();
        for id in ids {
            if let Some(e) = self.design.elements.get(*id) {
                let head = self.named(e, taken);
                next.push(Next::Write(id, head));
            }
        }
        next[from..].reverse();
    }

    fn notes(&mut self, out: &mut Out, ids: &[&str]) {
        let mut taken = Taken::ids(ids.iter().copied());
        for id in ids {
            let Some(e) = self.design.elements.get(*id) else {
                continue;
            };
            let head = self.named(e, &mut taken);
            let kind = match e.record.record_type.as_str() {
                record::DECISION => "ModelingMetadata::Rationale",
                record::QUESTION => "ModelingMetadata::Issue",
                _ => "RiskMetadata::Risk",
            };
            let about: Vec<String> = e.about.iter().map(|a| self.design.named(a)).collect();
            out.open(&format!("{head} : {kind} about {}", about.join(", ")));
            let words = e.doc.join("\n\n");
            if kind == "RiskMetadata::Risk" {
                // The standard's risk has no words of its own.
                if !words.is_empty() {
                    out.line(&doc(&words));
                }
            } else {
                out.line(&format!("text = {};", string(&words)));
            }
            for line in &e.body {
                if let Line::Plain(line) = line {
                    out.line(line);
                }
            }
            out.close();
        }
        debug_assert!(
            ids.iter()
                .all(|id| self.design.becomes(id) == Some(Becomes::Note))
        );
    }
}
