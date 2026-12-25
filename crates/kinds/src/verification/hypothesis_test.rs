//! A statistical test as a Verification holds it: the record flo2-calc keeps of it, checked and read, and the criteria
//! as they stood when its data were first attached.
//!
//! The write that records a test ([`super::add`]) and whoever reads one afterwards (`checks`) both read it here, so a
//! block that is taken is one that reads. Everything here is worked out from the values handed in: no design is read.
//!
//! Drawn from reflow2 0.105.0's `hypothesis.rs` (`HypothesisTest`, `EVIDENCE_NOT_PROOF`, `canonical`, `shown`,
//! `own_criteria`, `criteria_lock`, `locked_nodes`, `AlphaSpent`), with its words.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Properties, Value};
use serde::Serialize;
use serde_json::{Map, Value as Json, json};

/// Where a check keeps a test's record, as flo2-calc writes it.
pub(super) const HYPOTHESIS_TEST: &str = "hypothesis_test";
/// Where a check keeps the lock of its test's criteria.
pub(super) const CRITERIA_AT_DATA: &str = "criteria_at_data";

/// What every reading of a test says after it.
pub const EVIDENCE_NOT_PROOF: &str = "evidence, not proof: a statistical test supports a claim at its significance \
     level and never shows or proves it";

fn field<'a>(block: &'a Json, path: &str) -> Option<&'a Json> {
    let mut at = block;
    for part in path.split('.') {
        at = at.get(part)?;
    }
    Some(at)
}

fn text_at(block: &Json, path: &str) -> Option<String> {
    field(block, path)
        .and_then(Json::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn needed(block: &Json, arg: &str, path: &str, what: &str) -> Result<String, String> {
    text_at(block, path).ok_or_else(|| {
        format!(
            "`{arg}.{path}` is missing or not a string: it is {what}, as flo2-calc's record writes it"
        )
    })
}

fn number(s: &str) -> Option<f64> {
    s.split_whitespace().next()?.parse::<f64>().ok()
}

/// A statistical test, read from the record flo2-calc keeps of it: the fields read here. The record itself is kept
/// whole on the check.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HypothesisTest {
    /// The named test.
    pub test: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h0: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h1: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternative: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variance: Option<String>,
    /// The significance level as the record writes it.
    pub alpha: String,
    /// The record the significance level is said to come from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alpha_node: Option<String>,
    pub p_value: String,
    /// Each sample's size.
    pub n: Vec<String>,
    /// The decision at that level, in the record's words.
    pub decision: String,
    /// Whether it rejected H0 at that level.
    pub reject_h0: bool,
    /// The premises the result stands on, in the record's words.
    pub assumptions: Vec<String>,
}

impl HypothesisTest {
    /// Whether the check holds the record of a statistical test.
    pub fn is_held(properties: &Properties) -> bool {
        properties.contains_key(HYPOTHESIS_TEST)
    }

    /// The test a check holds: none when it holds none, and why when it cannot be read.
    pub fn of(properties: &Properties) -> Option<Result<Self, String>> {
        let held = properties.get(HYPOTHESIS_TEST).and_then(Value::as_str)?;
        Some(
            serde_json::from_str::<Json>(held)
                .map_err(|e| format!("its `hypothesis_test` is not JSON ({e})"))
                .and_then(|block| Self::from_block(&block, HYPOTHESIS_TEST)),
        )
    }

    /// Read a record's block, handed in as `arg`. One that lacks what a reading needs is refused, naming where in it.
    pub(super) fn from_block(block: &Json, arg: &str) -> Result<Self, String> {
        if !block.is_object() {
            return Err(format!(
                "`{arg}` must be the object flo2-calc's record holds under a tested value's `hypothesis_test`"
            ));
        }
        let needed = |path: &str, what: &str| needed(block, arg, path, what);
        let test = needed("test", "the named test (`t_test_two_sample` ...)")?;
        let alpha = needed("alpha.value", "the significance level fixed in advance")?;
        let p_value = needed("p_value.value", "the test's p-value")?;
        let decision = needed("decision", "the decision at α, in the record's words")?;
        let reject_h0 = field(block, "reject_h0")
            .and_then(Json::as_bool)
            .ok_or_else(|| {
                format!(
                    "`{arg}.reject_h0` is missing or not a boolean: it is whether the test rejected H0 at α"
                )
            })?;
        let n = match field(block, "n") {
            Some(Json::Array(items)) if !items.is_empty() => items
                .iter()
                .enumerate()
                .map(|(i, v)| match v {
                    Json::String(s) if !s.trim().is_empty() => Ok(s.trim().to_string()),
                    Json::Number(x) => Ok(x.to_string()),
                    _ => Err(format!(
                        "`{arg}.n[{i}]` is not a sample size: each is a count, as the record writes it"
                    )),
                })
                .collect::<Result<_, _>>()?,
            _ => {
                return Err(format!(
                    "`{arg}.n` is missing or empty: it is each sample's size"
                ));
            }
        };
        let assumptions = match field(block, "assumptions") {
            None => Vec::new(),
            Some(Json::Array(items)) => items
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let sentence = v.as_str().map(str::trim).filter(|s| !s.is_empty());
                    sentence.map(str::to_string).ok_or_else(|| {
                        format!(
                            "`{arg}.assumptions[{i}]` is not a sentence: each is a premise the result stands on"
                        )
                    })
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err(format!("`{arg}.assumptions` must be a list of sentences")),
        };
        if number(&alpha).is_none_or(|a| !(a > 0.0 && a < 1.0)) {
            return Err(format!(
                "`{arg}.alpha.value` is `{alpha}`: a significance level is a number strictly between 0 and 1"
            ));
        }
        if number(&p_value).is_none_or(|p| !(0.0..=1.0).contains(&p)) {
            return Err(format!(
                "`{arg}.p_value.value` is `{p_value}`: a p-value is a number from 0 to 1"
            ));
        }
        Ok(Self {
            test,
            title: text_at(block, "title"),
            h0: text_at(block, "h0"),
            h1: text_at(block, "h1"),
            alternative: text_at(block, "alternative"),
            variance: text_at(block, "variance"),
            alpha,
            alpha_node: text_at(block, "alpha.source.design_node"),
            p_value,
            n,
            decision,
            reject_h0,
            assumptions,
        })
    }

    /// The significance level as a number.
    pub fn level(&self) -> Option<f64> {
        number(&self.alpha)
    }

    /// The p-value as a reader is shown it: three significant digits. The record keeps every digit.
    pub fn p_shown(&self) -> String {
        match number(&self.p_value) {
            Some(0.0) => "0".to_string(),
            Some(p) if p < 1e-4 => format!("{p:.2e}"),
            Some(p) => {
                let decimals = (2 - p.log10().floor() as i32).max(0) as usize;
                format!("{p:.decimals$}")
            }
            None => self.p_value.clone(),
        }
    }

    /// Its name and, when it has one, its title.
    pub fn named(&self) -> String {
        match &self.title {
            Some(t) => format!("{}: {t}", self.test),
            None => self.test.clone(),
        }
    }

    /// The size of each sample.
    pub fn n_shown(&self) -> String {
        format!("n = {}", self.n.join(", "))
    }

    /// What one that rejected H0 reads.
    pub fn supported(&self) -> String {
        format!(
            "supported at α = {} (p = {}, {}, {}): {EVIDENCE_NOT_PROOF}",
            self.alpha,
            self.p_shown(),
            self.named(),
            self.n_shown()
        )
    }

    /// What one that did not reads.
    pub fn not_rejected(&self) -> String {
        let h0 = self
            .h0
            .as_deref()
            .map(|h| format!(" ({h})"))
            .unwrap_or_default();
        format!(
            "not rejected at α = {} (p = {}, {}, {}): the data do not reject H0{h0}, which never shows H0 true, so \
             it supports nothing here",
            self.alpha,
            self.p_shown(),
            self.named(),
            self.n_shown()
        )
    }

    /// The criteria its own record holds, by name.
    pub fn own_criteria(&self) -> BTreeMap<&'static str, Option<String>> {
        BTreeMap::from([
            ("test", Some(self.test.clone())),
            ("alternative", self.alternative.clone()),
            ("alpha", Some(self.alpha.clone())),
            ("h0", self.h0.clone()),
            ("h1", self.h1.clone()),
            ("variance", self.variance.clone()),
        ])
    }
}

/// What a test spends of the budget its record names for its level.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AlphaSpent {
    pub constraint_id: String,
    /// The share the link gives it, when the link gives one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contribution: Option<f64>,
    /// `drawn` when the write that says so drew the link; `kept` when it was there.
    pub edge: &'static str,
}

/// One field of a record that is a criterion of a test, as the lock holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedField {
    pub record_type: String,
    pub id: String,
    pub field: String,
    /// What it said when the data were attached; none when it said nothing.
    pub said: Option<String>,
}

/// The criteria of a test as they stood at the write that first attached its data. A lock another program wrote is read
/// as far as it can be.
#[derive(Debug, Clone, PartialEq)]
pub struct CriteriaLock(Json);

impl CriteriaLock {
    /// The lock a write takes: the date it gives the data, the test's own criteria, and the fields that decide in each
    /// record that is a criterion.
    pub(super) fn taken(
        attached_at: Option<&str>,
        test: &HypothesisTest,
        fields: &[LockedField],
    ) -> Self {
        let nodes: Vec<Json> = fields
            .iter()
            .map(|f| json!({"id": f.id, "type": f.record_type, "field": f.field, "value": f.said}))
            .collect();
        Self(json!({
            "attached_at": attached_at,
            "record": test.own_criteria(),
            "nodes": nodes,
        }))
    }

    /// The lock a check holds: none when it holds none, or one that does not read as JSON.
    pub fn of(properties: &Properties) -> Option<Self> {
        let held = properties.get(CRITERIA_AT_DATA).and_then(Value::as_str)?;
        serde_json::from_str(held).ok().map(Self)
    }

    /// The date the attaching write gave, when it gave one.
    pub fn attached_at(&self) -> Option<&str> {
        self.0.get("attached_at").and_then(Json::as_str)
    }

    /// Whether the lock holds the test's own criteria.
    pub fn holds_its_own(&self) -> bool {
        self.0.get("record").is_some_and(Json::is_object)
    }

    /// What the test's own criterion of this name said.
    pub fn its_own(&self, criterion: &str) -> Option<String> {
        said(self.0.get("record")?.get(criterion))
    }

    fn nodes(&self) -> impl Iterator<Item = &Json> {
        let nodes = self.0.get("nodes").and_then(Json::as_array);
        nodes.into_iter().flatten()
    }

    /// Each field of each record it holds, in its order.
    pub fn fields(&self) -> Vec<LockedField> {
        let text = |n: &Json, part: &str| n.get(part).and_then(Json::as_str).map(str::to_string);
        self.nodes()
            .filter_map(|n| {
                Some(LockedField {
                    record_type: text(n, "type")?,
                    id: text(n, "id")?,
                    field: text(n, "field")?,
                    said: said(n.get("value")),
                })
            })
            .collect()
    }

    /// The records it names.
    pub fn records(&self) -> BTreeSet<String> {
        let id_of = |n: &Json| {
            n.get("type").and_then(Json::as_str)?;
            n.get("id").and_then(Json::as_str).map(str::to_string)
        };
        self.nodes().filter_map(id_of).collect()
    }

    /// The lock as a check keeps it.
    pub(super) fn as_kept(&self) -> String {
        canonical(&self.0)
    }

    /// A stored value as the lock writes it, and as it is compared with the lock.
    pub fn shown(value: Option<&Value>) -> Option<String> {
        match value? {
            Value::String(s) => Some(s.clone()),
            Value::Float(f) => Some(Json::from(*f).to_string()),
            Value::Int(i) => Some(i.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            other => serde_json::to_string(other).ok(),
        }
    }
}

/// A value of the lock as text: null is nothing.
fn said(value: Option<&Json>) -> Option<String> {
    match value? {
        Json::Null => None,
        Json::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    }
}

/// A value as one text, the names of every object in order whatever order they came in, so a block that is sent twice is
/// stored alike.
pub(super) fn canonical(value: &Json) -> String {
    fn in_order(value: &Json) -> Json {
        match value {
            Json::Object(o) => {
                let mut names: Vec<&String> = o.keys().collect();
                names.sort();
                let named = names.into_iter().map(|n| (n.clone(), in_order(&o[n])));
                Json::Object(named.collect::<Map<_, _>>())
            }
            Json::Array(items) => items.iter().map(in_order).collect(),
            other => other.clone(),
        }
    }
    in_order(value).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> Json {
        json!({
            "test": "t_test_two_sample", "title": "two means", "h0": "equal", "h1": "greater", "alternative": "less",
            "alpha": {"value": " 0.05 ", "source": {"design_node": "con:level"}},
            "n": ["10", 12], "p_value": {"value": "0.0397"}, "decision": "reject H0", "reject_h0": true,
            "assumptions": [" independent "],
        })
    }

    #[test]
    fn a_block_is_read_and_each_text_of_it_trimmed() {
        let test = HypothesisTest::from_block(&block(), "sent").unwrap();
        assert_eq!(test.alpha, "0.05");
        assert_eq!(test.alpha_node.as_deref(), Some("con:level"));
        assert_eq!(test.n, ["10", "12"]);
        assert_eq!(test.assumptions, ["independent"]);
        assert_eq!(test.variance, None);
        assert!(test.supported().starts_with(
            "supported at α = 0.05 (p = 0.0397, t_test_two_sample: two means, n = 10, 12): evidence, not proof"
        ));
        let why = HypothesisTest::from_block(&json!([1]), "sent").unwrap_err();
        assert!(why.starts_with("`sent` must be the object"), "{why}");
    }

    #[test]
    fn a_p_value_is_shown_to_three_significant_digits() {
        for (p, shown) in [
            ("0.0396970700936790691686242761159", "0.0397"),
            ("0.00141644509869213637016751343293", "0.00142"),
            ("0.5", "0.500"),
            ("0.0000123", "1.23e-5"),
            ("0", "0"),
        ] {
            let mut b = block();
            b["p_value"]["value"] = p.into();
            assert_eq!(
                HypothesisTest::from_block(&b, "sent").unwrap().p_shown(),
                shown
            );
        }
    }

    #[test]
    fn a_test_that_did_not_reject_says_so_and_never_that_h0_is_true() {
        let mut b = block();
        b["reject_h0"] = false.into();
        let kept =
            Properties::from_iter([(HYPOTHESIS_TEST.to_string(), Value::String(canonical(&b)))]);
        assert!(HypothesisTest::is_held(&kept));
        assert!(!HypothesisTest::is_held(&Properties::new()));
        let test = HypothesisTest::of(&kept).unwrap().unwrap();
        assert_eq!(test.level(), Some(0.05));
        assert_eq!(test.n_shown(), "n = 10, 12");
        assert_eq!(
            test.not_rejected(),
            "not rejected at α = 0.05 (p = 0.0397, t_test_two_sample: two means, n = 10, 12): the data do not reject \
             H0 (equal), which never shows H0 true, so it supports nothing here"
        );
        let own = test.own_criteria();
        assert_eq!(own["alternative"].as_deref(), Some("less"));
        assert_eq!(own["variance"], None);
    }

    #[test]
    fn a_criterion_is_compared_as_the_lock_writes_it() {
        let shown = |value: Value| CriteriaLock::shown(Some(&value));
        assert_eq!(shown(Value::Float(0.05)).as_deref(), Some("0.05"));
        assert_eq!(shown(Value::Float(1.0)).as_deref(), Some("1.0"));
        assert_eq!(shown(Value::Int(3)).as_deref(), Some("3"));
        assert_eq!(shown(Value::Bool(true)).as_deref(), Some("true"));
        assert_eq!(CriteriaLock::shown(None), None);
    }

    #[test]
    fn a_kept_block_has_its_names_in_order_at_every_depth() {
        let sent = json!({"b": 1, "a": {"d": 2, "c": [{"z": 1.0, "y": "é\n"}]}});
        assert_eq!(
            canonical(&sent),
            r#"{"a":{"c":[{"y":"é\n","z":1.0}],"d":2},"b":1}"#
        );
    }

    #[test]
    fn a_lock_reads_back_as_it_was_taken() {
        let test = HypothesisTest::from_block(&block(), "sent").unwrap();
        let field = |field: &str, said: Option<&str>| LockedField {
            record_type: "Constraint".into(),
            id: "con:level".into(),
            field: field.into(),
            said: said.map(str::to_string),
        };
        let fields = [field("limit", Some("0.05")), field("statement", None)];
        let taken = CriteriaLock::taken(Some("2026-06-01"), &test, &fields);
        let kept = |text: String| {
            Properties::from_iter([(CRITERIA_AT_DATA.to_string(), Value::String(text))])
        };
        let lock = CriteriaLock::of(&kept(taken.as_kept())).unwrap();
        assert_eq!(lock, taken);
        assert_eq!(lock.fields(), fields);
        assert_eq!(lock.records(), BTreeSet::from(["con:level".to_string()]));
        assert_eq!(lock.attached_at(), Some("2026-06-01"));
        assert!(lock.holds_its_own());
        assert_eq!(lock.its_own("h1").as_deref(), Some("greater"));
        assert_eq!(lock.its_own("variance"), None);
        assert_eq!(CriteriaLock::of(&kept("not JSON".into())), None);
        assert_eq!(CriteriaLock::of(&Properties::new()), None);
    }
}
