//! What a write's reply says of how a record reads, held to what the next call says of it (the owner's word of 2026-12-25;
//! detailed design 7, section 3, "What a write says is what the next read says"). For `tools`' own test, which makes each
//! call as the call path does, and for `host`'s, which makes them on the program itself.

use serde_json::{Value, json};

/// How the design is asked: a tool and its arguments, and the reply's data.
pub type Ask<'a> = dyn FnMut(&str, Value) -> Value + 'a;

/// Whether a write's reply may say how a record reads: a captured design none of whose calls holds one of these has
/// nothing to hold.
pub fn says_a_reading(calls: &Value) -> bool {
    let calls = calls.to_string();
    let said = [
        "add_inference",
        "hypothesis_test_recorded",
        "now_refuted",
        "argued_by",
    ];
    said.iter().any(|name| calls.contains(name))
}

/// What was held, and what is wrong.
#[derive(Debug, Default)]
pub struct Held {
    pub steps: usize,
    pub tests: usize,
    pub refuted: usize,
    pub arguments: usize,
    pub wrong: Vec<String>,
}

impl Held {
    /// Hold what `reply` says, which `tool` gave to `args`, to what the design now answers.
    pub fn one(&mut self, tool: &str, args: &Value, reply: &Value, ask: &mut Ask<'_>) {
        let at = format!("{tool} {args}");
        if let Some(said) = reply.get("inference_reading") {
            self.steps += 1;
            let read = ask("get_node", json!({"id": reply["node_id"]}));
            self.same(&at, said, &read["node"]["inference_reading"]);
        }
        if let Some(said) = reply.get("hypothesis_test_recorded") {
            self.tests += 1;
            let read = ask("get_node", json!({"id": reply["node_id"]}));
            let read = &read["node"]["test_reading"];
            self.same(&at, &said["reads"], &read["why"]);
            // Whether the link was drawn by this call is the write's to say, and no read's.
            let spent = |of: &Value| {
                let mut spent = of["alpha_spent"].clone();
                spent.as_object_mut().map(|spent| spent.remove("edge"));
                spent
            };
            self.same(&at, &spent(said), &spent(read));
        }
        for said in reply["now_refuted"].as_array().into_iter().flatten() {
            self.refuted += 1;
            let step = ask("get_node", json!({"id": said["id"]}));
            let step = &step["node"]["inference_reading"];
            if step.is_object() {
                self.same(&at, &said["reads"], &step["objected"]);
                self.same(&at, &said["why"], &step["note"]);
                self.objects(&at, said, step);
                continue;
            }
            let all = json!({"claim": said["id"], "budget_chars": 20_000_000});
            let read = ask("reasoning_report", all);
            let claims = read["claims"].as_array().into_iter().flatten();
            let claim = claims.into_iter().find(|claim| claim["id"] == said["id"]);
            let claim = claim.unwrap_or(&Value::Null);
            // A claim that fails reads refuted.
            self.same(&at, &json!("fails"), &claim["truth"]);
            self.same(&at, &json!("refuted"), &said["reads"]);
            self.same(&at, &said["why"], &claim["why"]);
            self.objects(&at, said, claim);
        }
        for item in reply["written"].as_array().into_iter().flatten() {
            let link = &item["reply"];
            let Some(said) = link.get("argument") else {
                continue;
            };
            self.arguments += 1;
            let out = json!({"direction": "out", "edge_types": [link["edge_type"]]});
            let read = ask(
                "get_node",
                json!({"id": link["from_id"], "include_edges": out}),
            );
            let rows = read["edges"]["items"].as_array().into_iter().flatten();
            let same = ["edge_type", "from_id", "to_id"];
            let mut rows = rows.filter(|row| same.iter().all(|end| row[end] == link[end]));
            let read = rows.next().map_or(&Value::Null, |row| &row["argument"]);
            self.same(&at, said, read);
        }
    }

    /// Nothing is wrong, and as much was held as these say.
    pub fn end(&self, steps: usize, tests: usize, refuted: usize, arguments: usize) {
        println!(
            "TIME steps {}, tests {}, refuted {}, arguments {}",
            self.steps, self.tests, self.refuted, self.arguments
        );
        let some = &self.wrong[..self.wrong.len().min(12)];
        assert!(
            some.is_empty(),
            "{} differ\n{}",
            self.wrong.len(),
            some.join("\n")
        );
        let held = [self.steps, self.tests, self.refuted, self.arguments];
        assert_eq!(held, [steps, tests, refuted, arguments], "held");
    }

    /// Each objection the reply names is listed against the record, and holds. A result that an owner's ruling counts
    /// against what was derived under a hypothesis objects to that and not to the hypothesis, whose reason names it.
    fn objects(&mut self, at: &str, said: &Value, read: &Value) {
        let listed = read["objections"].as_array().into_iter().flatten();
        let listed: Vec<&Value> = listed.map(|objection| &objection["id"]).collect();
        for by in said["by"].as_array().into_iter().flatten() {
            let why = read["why"].as_str().unwrap_or_default();
            let id = by.as_str().unwrap_or_default();
            if !listed.contains(&by) && (id.is_empty() || !why.contains(id)) {
                self.wrong.push(format!(
                    "{at}\n  said {by}, and the next read lists {listed:?}"
                ));
            }
        }
    }

    fn same(&mut self, at: &str, said: &Value, read: &Value) {
        if said != read {
            self.wrong.push(format!(
                "{at}\n  said {said}\n  and the next read says {read}"
            ));
        }
    }
}
