//! What is served against the plain walk, on made-up designs drawn by chance: the walk reads a claim by following
//! everything beneath it with what is being read held on a stack, keeps nothing and looks for no circle, and so is the
//! rule itself. Every reading is compared whole, every word of it.
//!
//! The designs are small and closely tied, so that circles of every make come up: through objections, replies,
//! concessions, rulings, delivery, and what a step rests on.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use graph::{Properties, Value, props};
use schema::names::{link, record};

use super::super::Reasoning;
use super::super::outside::TheDesign;
use super::super::rules::DEPTH;
use super::super::truth::Evaluation;
use super::delivery::built;
use super::{Design, list};
use crate::check::ChecksError;

/// Numbers drawn by chance, the same for the same seed.
pub(super) struct Chance(pub(super) u64);

impl Chance {
    /// One below `n`.
    pub(super) fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        usize::try_from(x % n.max(1) as u64).unwrap()
    }

    pub(super) fn percent(&mut self, of: usize) -> bool {
        self.below(100) < of
    }

    pub(super) fn one_of(&mut self, all: &[&'static str]) -> &'static str {
        all[self.below(all.len())]
    }
}

/// One thing written in a design, and what it is in words.
pub(super) type Part = (String, Box<dyn Fn(Design) -> Design + Send + Sync>);

/// A design under way: what is written in it, and every id a link can lead to.
#[derive(Default)]
pub(super) struct Draft {
    pub(super) parts: Vec<Part>,
    pub(super) claims: Vec<String>,
    pub(super) steps: Vec<String>,
}

impl Draft {
    pub(super) fn write(
        &mut self,
        said: String,
        how: impl Fn(Design) -> Design + Send + Sync + 'static,
    ) {
        self.parts.push((said, Box::new(how)));
    }

    pub(super) fn record(&mut self, of: &'static str, id: &str, says: Properties) {
        let id = id.to_string();
        self.write(format!("{of} {id} {says:?}"), move |d| {
            d.with(of, &id, says.clone())
        });
    }

    pub(super) fn link(&mut self, of: &'static str, from: &str, to: &str, says: Properties) {
        let (from, to) = (from.to_string(), to.to_string());
        self.write(format!("{from} {of} {to} {says:?}"), move |d| {
            d.link(of, &from, &to, says.clone())
        });
    }

    pub(super) fn documented(&mut self, id: &str, file: String) {
        let id = id.to_string();
        self.write(format!("{file} is the source of {id}"), move |d| {
            d.documented(&id, &file)
        });
    }
}

const KINDS: [&str; 5] = [
    "proposition",
    "theorem",
    "judgement",
    "axiom",
    "method_rule",
];

/// One claim of any kind the evaluator reads in its own way: each as often as the others when `alike`, and else the
/// plain ones more often.
fn claim(draft: &mut Draft, chance: &mut Chance, at: usize, alike: bool) {
    let requirement = |draft: &mut Draft, says| {
        let id = format!("req:{at}");
        draft.record(record::REQUIREMENT, &id, says);
        id
    };
    let of_kind = |kind: &str| props! { "statement_kind" => kind };
    let kind = chance.one_of(&KINDS);
    let among = if alike {
        [0, 9, 12, 14, 14, 15, 16, 18, 20, 22, 23][chance.below(11)]
    } else {
        chance.below(24)
    };
    let id = match among {
        0..=8 => {
            let mut says = of_kind(kind);
            says.insert("taken_as_given".to_string(), Value::from(true));
            requirement(draft, says)
        }
        9..=11 => requirement(draft, of_kind(kind)),
        12 | 13 => requirement(draft, of_kind("hypothesis")),
        14 => requirement(draft, of_kind("falsum")),
        15 => requirement(draft, of_kind("bridge")),
        16 | 17 => {
            let id = requirement(draft, of_kind("evidence"));
            if chance.percent(70) {
                draft.documented(&id, format!("art:{at}"));
            }
            id
        }
        18 | 19 => {
            let status = chance.one_of(&["accepted", "met", "dropped", "proposed"]);
            let id = requirement(draft, props! { "status" => status });
            if chance.percent(25) {
                let coverage = chance.one_of(&["full", "partial"]);
                let to = id.clone();
                draft.write(
                    format!("cap:{at} is built for {id}, {coverage}"),
                    move |d| built(d, &format!("cap:{at}"), &to, coverage),
                );
            }
            id
        }
        20 | 21 => {
            let id = format!("dec:{at}");
            let status = chance.one_of(&["accepted", "accepted", "proposed"]);
            draft.record(record::DECISION, &id, props! { "status" => status });
            if chance.percent(80) {
                let signs = props! { "role" => "approver" };
                draft.link(link::AUTHORED_BY, &id, "who:owner", signs);
            }
            id
        }
        22 => {
            let id = format!("ver:{at}");
            let status = chance.one_of(&["passing", "passing", "failing"]);
            draft.record(record::VERIFICATION, &id, props! { "status" => status });
            id
        }
        _ => {
            let id = format!("ver:{at}");
            let test = r#"{"test":"t_test","alpha":{"value":"0.05"},"p_value":{"value":"0.01"},
                "decision":"as computed","reject_h0":true,"n":["12"],"h0":"none"}"#;
            let says = props! { "status" => "passing", "hypothesis_test" => test };
            draft.record(record::VERIFICATION, &id, says);
            draft.documented(&id, format!("runs/{at}.calc.json"));
            id
        }
    };
    draft.claims.push(id);
}

/// One step to one of the claims, by any rule, with what it takes up and discharges.
fn step(draft: &mut Draft, chance: &mut Chance, at: usize) {
    let id = format!("inf:{at}");
    let ids: Vec<String> = [draft.claims.clone(), draft.steps.clone()].concat();
    let one = |chance: &mut Chance| ids[chance.below(ids.len())].as_str();
    let concludes = draft.claims[chance.below(draft.claims.len())].clone();
    let rule = chance.one_of(&["all", "all", "any", "k_of_n", "immediate"]);
    let mut says = props! { "rule" => rule };
    let mut premises = BTreeSet::new();
    let most = if rule == "immediate" { 1 } else { 4 };
    for _ in 0..chance.below(most) {
        premises.insert(one(chance));
    }
    if rule == "k_of_n" {
        let k = 1 + chance.below(premises.len().max(1));
        says.insert("k".to_string(), Value::from(i64::try_from(k).unwrap()));
    }
    let mut assumed = BTreeSet::new();
    for _ in 0..[0, 0, 1, 1, 2][chance.below(5)] {
        assumed.insert(one(chance));
    }
    let taken: Vec<&str> = assumed.iter().copied().collect();
    if !taken.is_empty() && chance.percent(35) {
        says.insert("discharges".to_string(), list(&taken));
    } else if taken.len() == 2 && chance.percent(50) {
        says.insert("cases".to_string(), list(&taken));
        if chance.percent(80) {
            says.insert("cases_exhaustive".to_string(), Value::from(one(chance)));
        }
    }
    if chance.percent(10) {
        says.insert("rule_node".to_string(), Value::from(one(chance)));
    }
    if chance.percent(10) {
        says.insert("generalizes_over".to_string(), Value::from("n"));
    }
    draft.record(record::INFERENCE, &id, says);
    draft.link(link::CONCLUDES, &id, &concludes, Properties::new());
    for premise in &premises {
        let how = match chance.below(12) {
            0 => props! { "reads_as" => "intent" },
            1 => props! { "reads_as" => "delivery" },
            _ => Properties::new(),
        };
        draft.link(link::PREMISE_OF, premise, &id, how);
    }
    for premise in assumed.difference(&premises) {
        let mut how = props! { "role" => "assumed" };
        if chance.percent(20) {
            how.insert("held_as".to_string(), Value::from("model"));
        }
        draft.link(link::PREMISE_OF, premise, &id, how);
    }
    draft.steps.push(id);
}

/// A design drawn by chance, and the ids to ask about.
pub(super) fn drawn(seed: u64) -> (Draft, Vec<String>) {
    let mut chance = Chance(seed);
    let mut draft = Draft::default();
    draft.record(record::CONTRIBUTOR, "who:owner", Properties::new());
    let claims = 2 + chance.below(6);
    let alike = chance.percent(30);
    for at in 0..claims {
        claim(&mut draft, &mut chance, at, alike);
    }
    for at in 0..chance.below(6) {
        step(&mut draft, &mut chance, at);
    }
    let ids: Vec<String> = [draft.claims.clone(), draft.steps.clone()].concat();
    let one = |chance: &mut Chance| ids[chance.below(ids.len())].clone();
    let mut attacks: BTreeSet<(String, String)> = BTreeSet::new();
    for _ in 0..=chance.below(claims + 4) {
        let (from, to) = (one(&mut chance), one(&mut chance));
        if from != to && attacks.insert((from.clone(), to.clone())) && chance.percent(50) {
            attacks.insert((to, from));
        }
    }
    // In one of four some of the claims are rivals, each against every other.
    let rivals = if chance.percent(25) {
        2 + chance.below(4)
    } else {
        0
    };
    let rivals = &draft.claims[..rivals.min(claims)];
    for from in rivals {
        let others = rivals.iter().filter(|to| *to != from);
        attacks.extend(others.map(|to| (from.clone(), to.clone())));
    }
    for (from, to) in &attacks {
        let says = props! { "alignment" => "opposing", "evidence" => "an objection" };
        draft.link(link::CONTRADICTS, from, to, says);
    }
    for _ in 0..chance.below(4) {
        let (by, to) = (one(&mut chance), one(&mut chance));
        let mut says = props! { "alignment" => "conceding" };
        if chance.percent(30) {
            says.insert("moves_to".to_string(), one(&mut chance).into());
        }
        if by != to && attacks.insert((by.clone(), to.clone())) {
            draft.link(link::CONTRADICTS, &by, &to, says);
        }
    }
    let claims = draft.claims.clone();
    let check = claims.iter().find(|c| c.starts_with("ver:"));
    for of in [link::DECOMPOSES, link::CONSTRAINS, link::DEPENDS_ON] {
        for _ in 0..2 {
            let one = &claims[chance.below(claims.len())];
            let other = &claims[chance.below(claims.len())];
            // What a check was run against points at it, and it points at what its test assumes.
            let (from, to) = match (of, check) {
                (link::DECOMPOSES, _) => (one, other),
                (link::CONSTRAINS, Some(check)) => (one, check),
                (_, Some(check)) => (check, one),
                _ => continue,
            };
            if from != to && chance.percent(30) {
                draft.link(of, from, to, Properties::new());
            }
        }
    }
    if chance.percent(8) {
        let id = one(&mut chance);
        draft.write(format!("{id} is withdrawn"), move |d| d.withdrawn(&id));
    }
    (draft, ids)
}

/// One thing asked of a design.
#[derive(Debug, Clone)]
enum Ask {
    /// The claim with this many levels, and with this lost.
    Claim(String, usize, BTreeSet<String>),
    Step(String),
    Against(String),
    Chain(String),
    Delivery(String, usize),
    Record(String),
}

/// The answer, every word of it; an error when the walk grew too long.
fn answer(r: &Reasoning<'_>, ask: &Ask) -> Result<String, ChecksError> {
    Ok(match ask {
        Ask::Claim(id, depth, lost) => {
            format!("{:?}", Evaluation::losing(r, lost).truth(id, *depth)?)
        }
        Ask::Step(id) => format!("{:?}", r.step(id)?),
        Ask::Against(id) => format!("{:?}", r.objections_to(id)?),
        Ask::Chain(id) => format!("{:?}", r.chain(id)?),
        Ask::Delivery(id, depth) => format!("{:?}", Evaluation::new(r).delivery(id, *depth)?),
        Ask::Record(id) => match r.held(id)? {
            Some(record) => serde_json::to_string(&r.record_reading(&record)?).unwrap(),
            None => String::new(),
        },
    })
}

/// Everything that is asked of the design, in an order drawn by chance.
fn asked(ids: &[String], chance: &mut Chance) -> Vec<Ask> {
    let mut asks = Vec::new();
    let lost: BTreeSet<String> = [ids[chance.below(ids.len())].clone()].into();
    let few = 1 + chance.below(12);
    for id in ids {
        asks.push(Ask::Claim(id.clone(), DEPTH, BTreeSet::new()));
        asks.push(Ask::Claim(id.clone(), DEPTH, lost.clone()));
        asks.push(Ask::Claim(id.clone(), few, BTreeSet::new()));
        asks.push(Ask::Against(id.clone()));
        asks.push(Ask::Chain(id.clone()));
        asks.push(Ask::Record(id.clone()));
        if id.starts_with("inf:") {
            asks.push(Ask::Step(id.clone()));
        }
        if id.starts_with("req:") {
            asks.push(Ask::Delivery(id.clone(), DEPTH));
            asks.push(Ask::Delivery(id.clone(), few));
        }
    }
    for at in (1..asks.len()).rev() {
        asks.swap(at, chance.below(at + 1));
    }
    asks
}

/// How a design stands to the walk of it.
enum Seen {
    Same,
    /// What reads otherwise.
    Differs(String),
    /// The walk takes too long.
    TooLong,
}

/// Whether a design written in these parts reads as the walk reads it, asked in this order.
fn seen(parts: &[&Part], asks: &[Ask]) -> Seen {
    let empty = Design::new();
    let design = parts.iter().fold(empty, |design, (_, write)| write(design));
    let outside = TheDesign::of(&design.0, None);
    let mut walked = Reasoning::of(&design.0, None, &outside).unwrap();
    walked.walks_first = None;
    let answers = asks.iter().map(|ask| answer(&walked, ask));
    let Ok(answers) = answers.collect::<Result<Vec<String>, _>>() else {
        return Seen::TooLong;
    };
    // A circle is looked for at once, after one walk, and when it is served.
    for first in [Some(0), Some(1), walked_first()] {
        let mut served = Reasoning::of(&design.0, None, &outside).unwrap();
        served.walks_first = first;
        for (ask, walked) in asks.iter().zip(&answers) {
            let served = answer(&served, ask).unwrap();
            if served != *walked {
                return Seen::Differs(format!(
                    "first {first:?}, {ask:?}\n  walked {walked}\n  served {served}"
                ));
            }
        }
    }
    Seen::Same
}

/// The design of this seed against the walk of it, with as little of the design as shows a difference.
fn seen_at(seed: u64) -> Seen {
    let (draft, ids) = drawn(seed);
    let mut asks = asked(&ids, &mut Chance(!seed));
    let mut parts: Vec<&Part> = draft.parts.iter().collect();
    let mut said = match seen(&parts, &asks) {
        Seen::Differs(said) => said,
        other => return other,
    };
    for at in (0..asks.len()).rev() {
        let ask = asks.remove(at);
        match seen(&parts, &asks) {
            Seen::Differs(still) => said = still,
            _ => asks.insert(at, ask),
        }
    }
    for at in (0..parts.len()).rev() {
        let part = parts.remove(at);
        match seen(&parts, &asks) {
            Seen::Differs(still) => said = still,
            _ => parts.insert(at, part),
        }
    }
    let written: Vec<&str> = parts.iter().map(|(said, _)| said.as_str()).collect();
    let written = written.join("\n    ");
    Seen::Differs(format!("seed {seed}, of {asks:?}, {said}\n    {written}"))
}

fn walked_first() -> Option<usize> {
    Some(super::super::circles::WALKS_FIRST)
}

/// How many designs are drawn each time the tests are run.
const DESIGNS: u64 = 200;

/// `WALKED=<first seed>+<how many>` draws others: a million were gone through when this was written.
#[test]
fn every_reading_is_what_the_plain_walk_reads() {
    let (first, many) = match std::env::var("WALKED").ok() {
        Some(said) => {
            let (first, many) = said.split_once('+').unwrap();
            (first.parse().unwrap(), many.parse().unwrap())
        }
        None => (0, DESIGNS),
    };
    let (next, too_long) = (AtomicU64::new(first), AtomicU64::new(0));
    let wrong = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(|| {
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= first + many || wrong.lock().unwrap().len() >= 6 {
                        break;
                    }
                    match seen_at(seed) {
                        Seen::Same => {}
                        Seen::TooLong => {
                            too_long.fetch_add(1, Ordering::Relaxed);
                        }
                        Seen::Differs(said) => {
                            eprintln!("{said}");
                            wrong.lock().unwrap().push(seed);
                        }
                    }
                }
            });
        }
    });
    let too_long = too_long.into_inner();
    println!("WALKED {many} designs, {too_long} of them too long to walk");
    // Among rivals some walks are too long to wait for: about one design in twelve.
    assert!(too_long * 6 < many, "{too_long} of {many} were not walked");
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "these seeds read otherwise: {wrong:?}");
}

/// The smallest circles that were read otherwise while the rounds were being made, each of a kind that seldom comes by
/// chance: a contradiction read as a premise beneath the claim it is, and the other way round; a claim that is
/// contested, and with a step above it held rests on a refuted supposition alone; one that is decided with more levels
/// than it was found open with; a step that is defeated and rests on a refuted supposition too; one that rests on a
/// claim which, with a step above it held, does; one defeated inside what an open claim beneath it holds under; and a
/// claim that holds by one step with few levels and by another with more.
#[test]
fn circles_once_read_otherwise_are_what_the_plain_walk_reads() {
    let beneath_itself = Design::new()
        .statement("req:0", "falsum")
        .given("req:1", "method_rule")
        .given("req:2", "axiom")
        .step("inf:1", "any", &["req:0"], "req:9")
        .step("inf:3", "immediate", &[], "req:0")
        .objects("req:1", "req:2")
        .objects("req:2", "req:0")
        .objects("req:2", "req:1")
        .concedes("inf:1", "req:2", None);
    let from_itself = Design::new()
        .given("req:0", "axiom")
        .statement("req:1", "falsum")
        .step("inf:0", "any", &["req:0"], "req:1")
        .step("inf:1", "immediate", &[], "req:0")
        .step("inf:2", "all", &["req:1"], "req:9")
        .step("inf:3", "immediate", &[], "req:0")
        .objects("inf:2", "inf:3")
        .objects("req:1", "inf:1");
    let undone_when_held = Design::new()
        .with(
            record::REQUIREMENT,
            "req:0",
            props! { "status" => "dropped" },
        )
        .statement("req:1", "proposition")
        .statement("req:2", "hypothesis")
        .with(
            record::INFERENCE,
            "inf:0",
            props! { "rule" => "immediate", "rule_node" => "req:1" },
        )
        .step("inf:1", "any", &[], "req:2")
        .assumes("inf:1", "req:0")
        .step("inf:2", "any", &["inf:0"], "req:2")
        .assumes("inf:2", "req:2")
        .objects("req:1", "req:2")
        .objects("req:2", "req:1");
    let decided_late = Design::new()
        .given("req:1", "proposition")
        .given("req:2", "judgement")
        .given("req:3", "method_rule")
        .statement("req:4", "judgement")
        .step("inf:1", "all", &[], "req:9")
        .assumes("inf:1", "req:4")
        .step("inf:2", "all", &["req:3"], "req:4")
        .step("inf:3", "any", &["req:1"], "req:3")
        .assumes("inf:3", "inf:1")
        .objects("inf:1", "req:2")
        .objects("req:1", "req:4");
    let defeated_and_undone = Design::new()
        .statement("req:1", "evidence")
        .given("req:2", "theorem")
        .given("req:4", "judgement")
        .with(
            record::REQUIREMENT,
            "req:0",
            props! { "status" => "dropped" },
        )
        .step("inf:0", "immediate", &[], "req:9")
        .assumes("inf:0", "req:1")
        .assumes("inf:0", "req:0")
        .step("inf:2", "all", &["inf:0"], "req:2")
        .objects("req:2", "req:1")
        .objects("req:4", "inf:0");
    let undone_beneath = Design::new()
        .statement("req:0", "method_rule")
        .statement("req:1", "evidence")
        .step_saying(
            "inf:0",
            props! { "rule" => "all", "rule_node" => "req:1" },
            &["req:0"],
            "req:9",
        )
        .step("inf:1", "all", &[], "req:9")
        .withdrawn("inf:1")
        .step("inf:2", "immediate", &[], "req:0")
        .assumes("inf:2", "inf:1")
        .step("inf:3", "any", &["req:1"], "req:0")
        .assumes("inf:3", "inf:0")
        .objects("inf:0", "req:1");
    let defeated_inside = Design::new()
        .statement("req:0", "hypothesis")
        .with(
            record::VERIFICATION,
            "ver:1",
            props! { "status" => "passing" },
        )
        .step_saying(
            "inf:0",
            props! { "rule" => "k_of_n", "k" => 2_i64 },
            &["ver:1"],
            "req:9",
        )
        .step("inf:1", "immediate", &[], "ver:1")
        .assumes("inf:1", "inf:0")
        .step("inf:2", "all", &["inf:0"], "req:9")
        .step("inf:3", "any", &[], "ver:1")
        .assumes("inf:3", "req:0")
        .objects("inf:1", "inf:2")
        .objects("inf:2", "inf:0")
        .objects("inf:2", "req:0");
    let held_by_another = Design::new()
        .with(
            record::VERIFICATION,
            "ver:1",
            props! { "status" => "passing" },
        )
        .statement("req:1", "falsum")
        .statement("req:2", "falsum")
        .step("inf:0", "immediate", &[], "ver:1")
        .assumes("inf:0", "req:2")
        .step("inf:1", "all", &["inf:0"], "ver:1")
        .objects("req:1", "inf:1")
        .concedes("ver:1", "req:1", None);
    for design in [
        beneath_itself,
        from_itself,
        undone_when_held,
        decided_late,
        defeated_and_undone,
        undone_beneath,
        defeated_inside,
        held_by_another,
    ] {
        let outside = TheDesign::of(&design.0, None);
        let mut walked = Reasoning::of(&design.0, None, &outside).unwrap();
        walked.walks_first = None;
        for id in [
            "req:0", "req:1", "req:2", "req:4", "inf:0", "inf:1", "inf:2", "inf:3",
        ] {
            for ask in [
                Ask::Claim(id.to_string(), DEPTH, BTreeSet::new()),
                Ask::Claim(id.to_string(), 5, BTreeSet::new()),
                Ask::Claim(id.to_string(), 3, BTreeSet::new()),
                Ask::Claim(id.to_string(), DEPTH, ["req:0".to_string()].into()),
                Ask::Against(id.to_string()),
                Ask::Step(id.to_string()),
                Ask::Record(id.to_string()),
            ] {
                let mut served = Reasoning::of(&design.0, None, &outside).unwrap();
                served.walks_first = Some(0);
                let (walked, served) = (answer(&walked, &ask), answer(&served, &ask));
                assert_eq!(served.unwrap(), walked.unwrap(), "{ask:?}");
            }
        }
    }
}

/// Circles near the bound of 64 levels and longer than it, one claim going against the next, with nothing decided in
/// them or a claim of them refuted or answered from outside: a walk has one way round, so it can be held to at any
/// length.
#[test]
fn a_long_circle_is_what_the_plain_walk_reads() {
    let id = |i: usize| format!("req:{i:03}");
    for long in [20, 62, 63, 64, 65, 130] {
        for made in ["alone", "refuted", "with a step", "granted"] {
            let mut design = Design::new().given("req:by", "proposition");
            for i in 0..long {
                design = design
                    .given(&id(i), "proposition")
                    .objects(&id(i), &id((i + 1) % long));
            }
            design = match made {
                "refuted" => design.objects("req:by", &id(0)),
                "granted" => design.concedes("req:by", &id(0), None),
                "with a step" => design
                    .statement("req:held", "hypothesis")
                    .step("inf:a", "any", &["req:by", &id(5)], &id(0))
                    .assumes("inf:a", "req:held")
                    .objects(&id(9), "req:held"),
                _ => design,
            };
            let outside = TheDesign::of(&design.0, None);
            let mut walked = Reasoning::of(&design.0, None, &outside).unwrap();
            walked.walks_first = None;
            let mut served = Reasoning::of(&design.0, None, &outside).unwrap();
            for first in [Some(0), walked_first()] {
                served.walks_first = first;
                for i in (0..long).step_by(7) {
                    walked.worked_out.set(0);
                    for ask in [
                        Ask::Claim(id(i), DEPTH, BTreeSet::new()),
                        Ask::Claim(id(i), 1 + i % DEPTH, BTreeSet::new()),
                        Ask::Against(id(i)),
                    ] {
                        let (walked, served) = (answer(&walked, &ask), answer(&served, &ask));
                        assert_eq!(served.unwrap(), walked.unwrap(), "{long} {made} {ask:?}");
                    }
                }
            }
        }
    }
}
