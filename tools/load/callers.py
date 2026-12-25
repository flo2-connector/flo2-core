"""One of the 100 callers: it makes the calls of its share on one design, as an agent at work does. It reads and changes
what the design holds and what it wrote itself, and links only from what is new to what was there, so that a design
stays sound. It keeps what it wrote (`Ledger`), so that the end of a run can say whether every write is there.
"""

import random

import designs

SKILLS = ("adopt", "brainstorm", "capture-intent", "capture-session", "detect-and-ask", "genesis", "hub", "jot",
          "link-artifacts", "optimize", "plan-increments", "revise-design", "root-cause", "where-am-i",
          "where-does-it-go")
JOBS = ("find a record by its words", "say what a change reaches", "write down why a design is as it is",
        "see what is not finished yet", "link a file to what it builds", "say who approved this", "plan the next step",
        "compare the files with the design", "close an increment", "ask somebody a question")
TYPES = ("Requirement", "Capability", "Decision", "Artifact", "Verification", "ChangeEvent", "TemporalFact", "Component")
# What a gap is found by that no call here closes.
LASTING = ("unstated_rule_enforcement", "release_without_epoch", "unallocated_component", "unknown_level",
           "unlinked_intent", "encoding_undecided", "artifact_standard_undeclared", "change_axis_unstated")
# What one record's prose is in, by its type.
PROSE_IN = {"Requirement": "statement", "Capability": "description", "Decision": "decision"}


def pools_of(document):
    """What the callers of a design need to know of it: the ids of its records by type, a few of its own words, and each
    file's checksum."""
    pools, sums, statuses = {}, {}, {}
    for node in document["nodes"]:
        pools.setdefault(node["node_type"], []).append(node["node_id"])
        if node["node_type"] == "Artifact" and node["properties"].get("checksum"):
            sums[node["node_id"]] = node["properties"]["checksum"]
    for kind, ids in pools.items():
        if kind not in ("Contributor", "DesignEpoch", "Component"):
            pools[kind] = [i for i in ids if ":made-up" in i or len(ids) < 40][-3000:]
    return {"id": document["graph_id"], "records": len(document["nodes"]), "links": len(document["edges"]),
            "ids": pools, "checksums": {i: sums[i] for i in pools.get("Artifact", []) if i in sums}}


class Ledger:
    """What a caller wrote and was told was written: each record with the values it should hold, and each link."""

    def __init__(self):
        self.records, self.links = {}, {}

    def record(self, id, /, **values):
        self.records.setdefault(id, {}).update(values)

    def gone(self, id):
        self.records[id] = None

    def link(self, kind, start, end, there=True):
        self.links[f"{kind} {start} {end}"] = there


class Caller:
    def __init__(self, number, design, others, seed, call):
        """Caller `number` on a design, whose pools `design` is; `others` are the other designs' ids. `call` makes one
        call and answers its data, or None when it was not answered as asked."""
        self.number, self.design, self.others = number, design, others
        self.random = random.Random(f"{seed}/{number}")
        self.words = designs.Words(f"{seed}/{number}/words")
        self.person = f"who:made-up-{number % designs.PEOPLE}"
        self.seat = f"load-{seed}-{number:03d}"
        self._call = call
        self.own, self.made, self.count = {}, [], 0
        self.text, self.asked, self.claimed, self.spare, self.sums = {}, [], [], [], {}
        self.gaps = []
        self.ledger = Ledger()
        self.prefix = f"load{seed}-{number:03d}"

    # What the trusted gateway sends with every call.
    def meta(self):
        return {
            "reflow2/writes_for": self.person,
            "reflow2/acting_agent": designs.AGENT,
            "reflow2/readable_graph_ids": [self.design["id"]] + self.others,
            "reflow2/seat": self.seat,
        }

    def make(self, tool):
        """Make one call of `tool`, with what it needs to have been called before it."""
        getattr(self, tool)()

    def call(self, tool, args):
        return self._call(tool, args)

    # ---- what it draws on

    def id(self, prefix):
        self.count += 1
        return f"{prefix}:{self.prefix}-{self.count}"

    def day(self):
        return f"2026-12-{self.random.randint(1, 23):02d}"

    def prose(self, middle=900):
        return self.words.prose(designs.size_of_prose(self.words, middle))

    def there(self, kind):
        """A record the design came with."""
        return self.random.choice(self.design["ids"][kind])

    def mine(self, kind, tool):
        """A record this caller made, made now when there is none."""
        if not self.own.get(kind):
            self.make(tool)
        held = self.own.get(kind)
        return self.random.choice(held[-8:]) if held else self.there(kind)

    def one(self, kind):
        """A record to read: one of its own half the time."""
        held = self.own.get(kind)
        if held and self.random.random() < 0.5:
            return self.random.choice(held)
        return self.there(kind)

    def wrote(self, type, id, /, **values):
        self.own.setdefault(type, []).append(id)
        self.ledger.record(id, **values)

    def new(self, tool, type, prefix, held, /, **more):
        """A record made by the tool that makes its type: `held` is what it should hold, and `more` what else is sent."""
        id = self.id(prefix)
        done = self.call(tool, {"id": id, **held, **more})
        if done is not None:
            self.wrote(type, id, **held)
            return id
        return None

    def drawn(self, kind, start, end, done, keep=False):
        if done is not None:
            self.ledger.link(kind, start, end)
            if not keep:
                self.made.append((kind, start, end))

    # ---- the tools that read

    def get_node(self):
        kind = self.random.choices(TYPES, weights=(6, 5, 6, 3, 2, 3, 3, 1))[0]
        args = {"id": self.one(kind)}
        if self.random.random() < 0.5:
            args["include_edges"] = True
        self.call("get_node", args)

    def search_design(self):
        words = self.words.some(self.random.randint(1, 3)) + self.words.rare(self.random.randint(1, 2))
        args = {"query": " ".join(words)}
        if self.random.random() < 0.5:
            args["limit"] = self.random.choice((5, 10, 20))
        self.call("search_design", args)

    def scan_nodes(self):
        args = {"node_type": self.random.choice(TYPES)}
        if self.random.random() < 0.6:
            args["limit"] = self.random.choice((10, 25, 50))
        if self.random.random() < 0.2:
            args["brief"] = True
        self.call("scan_nodes", args)

    def loop_status(self):
        self.call("loop_status", {})

    def get_skill(self):
        self.call("get_skill", {"name": self.random.choice(SKILLS)})

    def propagate_from(self):
        kind = self.random.choice(("Requirement", "Capability", "Decision", "Component", "Artifact"))
        self.call("propagate_from", {"seed_ids": [self.one(kind)]})

    def detect_gaps(self):
        found = self.call("detect_gaps", {}) or {}
        # A gap another caller closes meanwhile is refused, and rightly. Those of `LASTING` are found in what the design
        # came with and nobody here changes; a design with none of them has few callers.
        gaps = [g for g in found.get("items", []) if g.get("id")]
        self.gaps = [g for g in gaps if g.get("gap_source") in LASTING] or gaps

    def get_instructions(self):
        self.call("get_instructions", {})

    def describe_schema(self):
        self.call("describe_schema", {"node_type": self.random.choice(TYPES)} if self.random.random() < 0.8 else {})

    def find_tools(self):
        self.call("find_tools", {"query": self.random.choice(JOBS)})

    def arrival_delta(self):
        self.call("arrival_delta", {"target_id": self.one("DesignEpoch")})

    def open_questions(self):
        self.call("open_questions", {})

    def closure_report(self):
        self.call("closure_report", {})

    def reasoning_report(self):
        self.call("reasoning_report", {})

    def mint_seat(self):
        self.call("mint_seat", {})

    def graph_report(self):
        self.call("graph_report", {"format": self.random.choice(("json", "markdown"))})

    def export_graph(self):
        self.call("export_graph", {})

    def what_next(self):
        self.call("what_next", {})

    def unclaimed_findings(self):
        self.call("unclaimed_findings", {"change_event_ids": [self.one("ChangeEvent")]})

    def upstream_status(self):
        self.call("upstream_status", {})

    def choices_in_doubt(self):
        self.call("choices_in_doubt", {})

    def repair_report(self):
        self.call("repair_report", {})

    def coverage_report(self):
        paths = [{"path": f"src/{'/'.join(self.words.some(2))}.rs"} for _ in range(40)]
        self.call("coverage_report", {"observed": paths})

    # ---- the tools that make a record

    def add_requirement(self):
        id = self.new("add_requirement", "Requirement", "req",
                      {"name": self.words.name(), "statement": self.prose(500), "priority": "medium"})
        if id:
            self.text[id] = self.ledger.records[id]["statement"]
        return id

    def add_capability(self):
        need = self.mine("Requirement", "add_requirement")
        part = self.there("Component")
        id = self.new("add_capability", "Capability", "cap",
                      {"name": self.words.name(), "description": self.prose(), "status": "planned"},
                      satisfies=need, allocated_to=part)
        if id:
            self.text[id] = self.ledger.records[id]["description"]
            self.ledger.link("SATISFIES", id, need)
            self.ledger.link("ALLOCATED_TO", id, part)
        return id

    def add_decision(self):
        other = self.there("Decision")
        id = self.new("add_decision", "Decision", "dec",
                      {"name": self.words.name(), "decision": self.prose(), "rationale": self.prose(),
                       "kind": "choice", "status": "proposed"},
                      related_to=[{"relation": "DEPENDS_ON", "other_id": other, "evidence": self.words.prose(120)}])
        if id:
            self.text[id] = self.ledger.records[id]["decision"]
            self.ledger.link("DEPENDS_ON", id, other)
        return id

    def record_finding(self):
        about = self.one(self.random.choice(("Requirement", "Capability", "Decision")))
        self.new("record_finding", "TemporalFact", "fact",
                 {"name": self.words.name(), "statement": self.prose(1200), "subject_id": about, "fact_type": "finding",
                  "basis": "measured"}, valid_from=self.day())

    def add_change_event(self):
        kinds = ("Requirement", "Capability", "Decision")
        touched = sorted({self.one(self.random.choice(kinds)) for _ in range(self.random.randint(1, 3))})
        id = self.new("add_change_event", "ChangeEvent", "chg",
                      {"name": self.words.name(), "summary": self.prose(), "rationale": self.prose(),
                       "change_type": self.random.choice(("new_feature", "defect_fix", "refactor", "documentation"))},
                      subject="system", affected=[{"node_id": t} for t in touched])
        for t in touched if id else ():
            self.ledger.link("CHANGED", id, t)

    def add_artifact(self):
        sum = f"sha256:{self.random.getrandbits(256):064x}"
        id = self.new("add_artifact", "Artifact", "art",
                      {"name": self.words.name(), "artifact_type": "code", "checksum": sum, "status": "realized",
                       "location": f"src/{'/'.join(self.words.some(2))}_{self.prefix}_{self.count}.rs"})
        if id:
            self.sums[id] = sum
        return id

    def add_verification(self):
        does = self.mine("Capability", "add_capability")
        id = self.new("add_verification", "Verification", "ver",
                      {"name": self.words.name(), "description": self.prose(600), "method": "test",
                       "level": "integration", "status": "planned"}, verifies=[{"target_id": does}])
        if id:
            self.ledger.link("VERIFIES", id, does)

    def add_constraint(self):
        about = self.one("Requirement")
        id = self.new("add_constraint", "Constraint", "con",
                      {"name": self.words.name(), "statement": self.words.prose(200), "category": "technical"},
                      constrains=[{"target_id": about}])
        if id:
            self.ledger.link("CONSTRAINS", id, about)

    def add_component(self):
        # What it is sent as its description is kept as the part's purpose, as in reflow2.
        id = self.new("add_component", "Component", "comp",
                      {"name": self.words.name(), "level": "module", "kind": "module", "status": "planned"},
                      description=(purpose := self.prose(400)))
        if id:
            self.ledger.record(id, purpose=purpose)

    def add_interface(self):
        gives, takes = self.there("Component"), self.there("Component")
        self.new("add_interface", "Interface", "ifc",
                 {"name": self.words.name(), "description": self.words.prose(200)}, provided_by=[gives],
                 consumed_by=[] if gives == takes else [takes])

    def add_epoch(self):
        self.new("add_epoch", "DesignEpoch", "epoch",
                 {"name": self.words.name(), "epoch_type": "milestone", "description": self.words.prose(200)},
                 sequence=1000 + self.number * 1000 + self.count, status="arrived")

    def plan_epoch(self):
        step = self.mine("Capability", "add_capability")
        id = self.new("plan_epoch", "DesignEpoch", "epoch",
                      {"name": self.words.name(), "epoch_type": "milestone", "description": self.words.prose(300)},
                      sequence=1000 + self.number * 1000 + self.count, steps=[{"item_id": step}])
        if id:
            self.own.setdefault("planned", []).append((id, step))
            self.ledger.link("SCHEDULED_FOR", step, id)

    def add_release(self):
        self.new("add_release", "Release", "rel",
                 {"name": self.words.name(), "version": f"9.{self.number}.{self.count}", "status": "planned"})

    def external_dependency(self):
        self.new("external_dependency", "Resource", "dep",
                 {"name": self.words.name(), "version": "1.0.0"},
                 source=f"https://example.com/{self.words.some(1)[0]}")

    def add_inference(self):
        ground, claim = self.there("Requirement"), self.mine("Requirement", "add_requirement")
        id = self.new("add_inference", "Inference", "inf", {"rule": "all", "warrant": self.words.prose(200)},
                      premises=[ground], conclusion=claim)
        if id:
            self.ledger.link("PREMISE_OF", ground, id)
            self.ledger.link("CONCLUDES", id, claim)

    def create_node(self):
        id = self.id("rule")
        held = {"name": self.words.name(), "statement": self.words.prose(200)}
        if self.call("create_node", {"node_type": "DesignRule", "id": id, "props": held}) is not None:
            self.wrote("DesignRule", id, **held)
            self.spare.append(id)

    def create_nodes(self):
        nodes = [{"node_type": "Requirement", "id": self.id("req"),
                  "props": {"name": self.words.name(), "statement": self.prose(400)}} for _ in range(2)]
        nodes.append({"node_type": "Capability", "id": self.id("cap"),
                      "props": {"name": self.words.name(), "description": self.prose(400)}})
        if self.call("create_nodes", {"nodes": nodes}) is not None:
            for node in nodes:
                self.wrote(node["node_type"], node["id"], **node["props"])

    def import_graph(self):
        node = {"node_type": "Requirement", "node_id": self.id("req"),
                "properties": {"name": self.words.name(), "statement": self.prose(400)}}
        document = {"graph_id": self.design["id"], "nodes": [node], "edges": []}
        if self.call("import_graph", {"document": document, "merge": True}) is not None:
            self.wrote("Requirement", node["node_id"], **node["properties"])

    def receive_from_design(self):
        self.new("receive_from_design", "Requirement", "req",
                 {"name": self.words.name(), "statement": self.prose(400)}, from_design=self.others[0],
                 from_node_id="req:made-up-1", kind="piece", sender=self.person)

    # ---- the tools that change a record

    def replace_text(self):
        kind = self.random.choice(("Requirement", "Capability", "Decision"))
        id = self.one(kind)
        text = self.text.get(id)
        if text:
            first = text.split(". ")[0]
            new = self.words.prose(120).rstrip(".")
            if self.call("replace_text", {"node_id": id, "field": PROSE_IN[kind], "old": first, "new": new}) is not None:
                self.text[id] = text.replace(first, new, 1)
                self.ledger.record(id, **{PROSE_IN[kind]: self.text[id]})
            return
        # With nothing to replace, the new text is put after what is there, as a paragraph of its own.
        new, held = self.prose(), (self.ledger.records.get(id) or {}).get(PROSE_IN[kind])
        if self.call("replace_text", {"node_id": id, "field": PROSE_IN[kind], "new": new}) is not None and held:
            self.ledger.record(id, **{PROSE_IN[kind]: f"{held}\n\n{new}"})

    def set_decision_status(self):
        id = self.mine("Decision", "add_decision")
        args = {"decision_id": id, "status": "accepted", "approver": self.person, "acted_at": self.day()}
        if self.call("set_decision_status", args) is not None:
            self.ledger.record(id, status="accepted")

    def set_requirement_status(self):
        id = self.mine("Requirement", "add_requirement")
        args = {"requirement_id": id, "status": "accepted", "approver": self.person, "acted_at": self.day()}
        if self.call("set_requirement_status", args) is not None:
            self.ledger.record(id, status="accepted")

    def set_requirement_lineage(self):
        id = self.mine("Requirement", "add_requirement")
        if self.call("set_requirement_lineage", {"requirement_id": id, "lineage": "original"}) is not None:
            self.ledger.record(id, lineage="original")

    def set_capability_status(self):
        id = self.mine("Capability", "add_capability")
        status = self.random.choice(("in_progress", "realized"))
        if self.call("set_capability_status", {"capability_id": id, "status": status}) is not None:
            self.ledger.record(id, status=status)

    def set_verification_status(self):
        id = self.mine("Verification", "add_verification")
        args = {"verification_id": id, "status": "passing", "last_run_at": self.day()}
        if self.call("set_verification_status", args) is not None:
            self.ledger.record(id, status="passing")

    def set_quality_target(self):
        id = self.mine("Decision", "add_decision")
        if self.call("set_quality_target", {"decision_id": id, "quality_target": "reliability"}) is not None:
            self.ledger.record(id, quality_target="reliability")

    def set_interface_spec(self):
        if not self.own.get("Interface"):
            self.make("add_interface")
        id = self.own["Interface"][-1]
        if self.call("set_interface_spec", {"interface_id": id, "medium": "REST", "auth": "oauth2"}) is not None:
            self.ledger.record(id, medium="REST", auth="oauth2")

    def set_closure_criterion(self):
        self.call("set_closure_criterion", {"project_id": "proj:made-up", "legs": ["traceability"], "threshold": 80})

    def set_artifact_checksums(self):
        accepts = []
        for id in {self.mine("Artifact", "add_artifact") for _ in range(self.random.randint(1, 3))}:
            accepts.append({"artifact_id": id, "checksum": f"sha256:{self.random.getrandbits(256):064x}",
                            "disposition": "design_holds", "change_type": "refactor", "note": self.words.prose(60)})
        if self.call("set_artifact_checksums", {"accepts": accepts}) is not None:
            for one in accepts:
                self.sums[one["artifact_id"]] = one["checksum"]
                self.ledger.record(one["artifact_id"], checksum=one["checksum"])

    def design_identity(self):
        self.call("design_identity", {})

    def genesis(self):
        self.call("genesis", {"project_id": "proj:made-up", "name": "Made-up design", "objective": self.words.prose(120),
                              "rescan": True})

    # ---- the tools that link records

    def create_edge(self):
        start, end = self.mine("Capability", "add_capability"), self.there("Capability")
        self.drawn("DEPENDS_ON", start, end, self.call(
            "create_edge", {"edge_type": "DEPENDS_ON", "from_id": start, "to_id": end}))

    def create_edges(self):
        start = self.mine("Requirement", "add_requirement")
        ends = sorted({self.there("Requirement") for _ in range(3)})
        done = self.call("create_edges", {"edges": [
            {"edge_type": "DEPENDS_ON", "from_id": start, "to_id": end} for end in ends]})
        for end in ends:
            self.drawn("DEPENDS_ON", start, end, done)

    def draw_edges(self):
        does, part = self.mine("Capability", "add_capability"), self.there("Component")
        need = self.mine("Requirement", "add_requirement")
        done = self.call("draw_edges", {"edges": [
            {"tool": "allocate", "arguments": {"from_id": does, "to_id": part}},
            {"tool": "satisfies", "arguments": {"from_id": does, "to_id": need}}]})
        self.drawn("ALLOCATED_TO", does, part, done, keep=True)
        self.drawn("SATISFIES", does, need, done, keep=True)

    def delete_edge(self):
        if not self.made:
            self.make("create_edges")
        if not self.made:
            return
        kind, start, end = self.made.pop()
        if self.call("delete_edge", {"edge_type": kind, "from_id": start, "to_id": end}) is not None:
            self.made = [one for one in self.made if one != (kind, start, end)]
            self.ledger.link(kind, start, end, there=False)

    def delete_node(self):
        if not self.spare:
            self.make("create_node")
        if self.spare:
            id = self.spare.pop()
            if self.call("delete_node", {"id": id}) is not None:
                self.ledger.gone(id)

    def governed_by(self):
        start, end = self.mine("Capability", "add_capability"), self.there("Decision")
        done = self.call("governed_by", {"from_id": start, "to_id": end})
        self.drawn("GOVERNED_BY", start, end, done, keep=True)

    def authored_by(self):
        start = self.mine("Decision", "add_decision")
        done = self.call("authored_by", {"from_id": start, "contributor_id": self.person, "role": "author"})
        self.drawn("AUTHORED_BY", start, self.person, done, keep=True)

    def realizes(self):
        start, end = self.mine("Artifact", "add_artifact"), self.one("Capability")
        done = self.call("realizes", {"artifact_id": start, "target_id": end, "completeness": "complete"})
        self.drawn("REALIZES", start, end, done, keep=True)

    def link_artifact(self):
        end, id = self.mine("Capability", "add_capability"), self.id("art")
        sum = f"sha256:{self.random.getrandbits(256):064x}"
        held = {"name": self.words.name(), "artifact_type": "code", "checksum": sum,
                "location": f"src/{'/'.join(self.words.some(2))}_{self.prefix}_{self.count}.rs"}
        done = self.call("link_artifact", {"artifact_id": id, "target_id": end, **held})
        if done is not None:
            self.wrote("Artifact", id, **held)
            self.sums[id] = sum
        self.drawn("REALIZES", id, end, done, keep=True)

    def review_relations(self):
        start, end = self.mine("Decision", "add_decision"), self.there("Decision")
        done = self.call("review_relations", {"node_id": start, "links": [
            {"relation": "DEPENDS_ON", "other_id": end, "evidence": self.words.prose(120)}]})
        self.drawn("DEPENDS_ON", start, end, done, keep=True)

    def release_includes_all(self):
        if not self.own.get("Release"):
            self.make("add_release")
        self.call("release_includes_all", {"release_id": self.own["Release"][-1], "apply": True})

    def send_to_design(self):
        self.call("send_to_design", {"node_id": self.mine("Requirement", "add_requirement"), "kind": "piece",
                                     "to_design": self.others[0], "to_node_id": self.id("req")})

    # ---- the tools of the loop: questions, claims, changes, increments, comparisons

    def ask_question(self):
        id = self.id("question")
        held = {"question": self.words.prose(90)}
        done = self.call("ask_question", {"id": id, **held, "asked_of": self.person, "about": [self.one("Requirement")]})
        if done is not None:
            self.wrote("Question", id, **held)
            self.asked.append(id)

    def answer_question(self):
        if not self.asked:
            self.make("ask_question")
        if self.asked:
            id = self.asked.pop()
            # The answer is kept in a record of the caller's own that says it.
            record = self.mine("Decision", "add_decision")
            if self.call("answer_question", {"question_id": id, "answer": self.words.prose(150),
                                             "answered_by": self.person, "record": record}) is not None:
                self.ledger.record(id, status="answered")

    def claim_region(self):
        seed = self.mine("Capability", "add_capability")
        done = self.call("claim_region", {"contributor_id": self.person, "seed_id": seed, "depth": 2})
        if done is not None:
            self.claimed.append(seed)

    def release_claim(self):
        if not self.claimed:
            self.make("claim_region")
        if self.claimed:
            self.call("release_claim", {"contributor_id": self.person, "seed_id": self.claimed.pop()})

    def snapshot_before_change(self):
        id = self.id("chg")
        held = {"name": self.words.name(), "change_type": "new_feature"}
        done = self.call("snapshot_before_change", {
            "epoch_id": "epoch:made-up-0", "change_event_id": id, **held, "action": "modified",
            "target_id": self.mine("Requirement", "add_requirement")})
        if done is not None:
            self.wrote("ChangeEvent", id, **held)

    def gap(self):
        """One of the gaps the last reading of them found."""
        if not self.gaps:
            self.make("detect_gaps")
        return self.gaps.pop(self.random.randrange(len(self.gaps))) if self.gaps else None

    def gap_to_prompt(self):
        gap = self.gap()
        if gap:
            self.call("gap_to_prompt", {"gap": gap, "asked_of": self.person})

    def acknowledge_gaps(self):
        gap = self.gap()
        if gap:
            self.call("acknowledge_gaps", {"gaps": [{"gap_id": gap["id"], "reason": self.words.prose(80),
                                                     "affected_ids": gap.get("affected_ids", [])}]})

    def close_increment(self):
        if not self.own.get("planned"):
            self.make("plan_epoch")
        if self.own.get("planned"):
            id, step = self.own["planned"].pop()
            why = self.words.prose(80)
            done = self.call("close_increment", {
                "epoch_id": id, "how": "dropped", "reason": why, "approver": self.person,
                "recorded_in": "epoch:made-up-0",
                "leftovers": [{"item_id": step, "fate": "dropped", "reason": why}]})
            if done is not None:
                self.ledger.link("SCHEDULED_FOR", step, id, there=False)

    def reconcile_artifacts(self):
        known = {**dict(self.random.sample(sorted(self.design["checksums"].items()),
                                           min(40, len(self.design["checksums"])))), **self.sums}
        self.call("reconcile_artifacts", {"observed": [
            {"artifact_id": id, "checksum": sum, "present": True} for id, sum in known.items()]})

    def reconcile_verification(self):
        id = self.mine("Verification", "add_verification")
        self.call("reconcile_verification", {"observed": [{"verification_id": id, "outcome": "passed"}]})
