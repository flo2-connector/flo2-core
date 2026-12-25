"""The made-up designs of the load, as documents `flo2-core --import` reads (docs/checks.md, section 5).

There are 25. The first is the size of the largest design flo2.io stores, in records, links and bytes, and the others
run down from the second largest to a few dozen records, as the real ones do (docs/checks.md, sections 5 and 10). Every
name and every sentence is made of made-up words, drawn as often as words are in real text, so that the text index holds
what a real one does. Nothing here is taken from a design.

About a fifth of a large design is the blocks the made-up design of the timing run is made of
(`crates/tools/tests/shared/scaled_design.rs`), which hold every type the checks read and something for each check to
find. The rest is records linked as a design in use is: a requirement, what satisfies it, what realizes and verifies
that, the decisions, findings and changes about them, and who wrote each.

`lines_of_reasoning` makes one more, apart from the 25, so that a run on those compares with the runs before it: about
ten times the steps of the largest real design that holds an argument, circles of objections, and one chain of 2,000
steps, which is past every depth a reading goes to.
"""

import json
import os
import random

HERE = os.path.dirname(os.path.abspath(__file__))
CAPTURED = os.path.join(HERE, "..", "..", "crates", "tools", "tests", "captured")
BLOCKS = (
    "findings_phase_coverage",
    "findings_unsatisfied_to_unit_sweep",
    "findings_quantity_provenance_to_interface_pairing",
    "findings_undeclared_seams_to_incomplete_published_contracts",
    "defects",
)
# The records of each design, the largest first: 9,498 and 3,486 are the two largest stored on flo2.io on 2026-12-15, and
# the middle one is near the middle one there.
SIZES = (
    9498, 3486, 2600, 2000, 1600, 1300, 1100, 900, 750, 620, 520, 450, 380,
    320, 270, 230, 190, 160, 140, 120, 108, 90, 75, 60, 50,
)
# The links of the two largest, counted there; the others have about three to a record.
LINKS = {9498: 83086, 3486: 10507}
PEOPLE = 10
# The agent every call is made through.
AGENT = "who:made-up-agent"
# The bytes of made-up prose a record carries, in the middle: with these the largest design, written as reflow2 writes an
# export, is about the 51 MB of the real one, four are over 4 MiB, and the middle one is about 183 KB, as there.
PROSE = {9498: 3750, 3486: 2000, 2600: 1500, 2000: 1500}
PROSE_OF_THE_REST = 700


class Words:
    """Made-up words, the common ones drawn often and the rare ones seldom, as in real text."""

    STARTS = "b br c cl d dr f fl g gr h j k l m n p pl qu r s sh st t tr v w z".split()
    MIDDLES = "a e i o u ai ea ou ie".split()
    ENDS = "n r l st m nd t ck s p lt rn".split()

    def __init__(self, seed, known=6000):
        self.random = random.Random(seed)
        maker = random.Random(20261223)  # the same words in every design
        words, seen = [], set()
        while len(words) < known:
            word = self.word(maker, maker.choice((1, 2, 2, 3)))
            if word not in seen:
                seen.add(word)
                words.append(word)
        self.words = words
        total, self.weights = 0.0, []
        for rank in range(known):
            total += 1 / (rank + 8)
            self.weights.append(total)

    def word(self, maker, parts):
        return "".join(
            maker.choice(self.STARTS) + maker.choice(self.MIDDLES) + maker.choice(self.ENDS if part else ["", "n", "r", "l"])
            for part in range(parts))

    def some(self, count):
        return self.random.choices(self.words, cum_weights=self.weights, k=count)

    def rare(self, count):
        """Words few records hold."""
        return self.random.sample(self.words[len(self.words) // 4 :], count)

    def name(self):
        """A name of its own: three of its words are in no other, so that it does not read like a record already there."""
        return " ".join(self.some(2) + self.rare(2) + [self.word(self.random, 4) for _ in range(3)]).capitalize()

    def prose(self, size):
        """About `size` bytes of sentences."""
        text, held = [], 0
        while held < size:
            sentence = " ".join(self.some(self.random.randint(6, 18))).capitalize() + "."
            text.append(sentence)
            held += len(sentence) + 1
        return " ".join(text)


def size_of_prose(words, middle):
    """A length spread as lengths of prose are: most near the middle, a few many times as long."""
    return int(min(words.random.lognormvariate(0, 0.8), 8) * middle * 0.75) + 40


def blocks():
    stamp, held = None, []
    for name in BLOCKS:
        with open(os.path.join(CAPTURED, name + ".json"), encoding="utf-8") as file:
            captured = json.load(file)
        stamp = captured["stamp"]
        held += [d["export"] for d in captured["designs"] if d["export"]["nodes"]]
    return stamp, held


def renamed(value, ids):
    if isinstance(value, str):
        return ids.get(value, value)
    if isinstance(value, list):
        return [renamed(one, ids) for one in value]
    if isinstance(value, dict):
        return {key: renamed(one, ids) for key, one in value.items()}
    return value


class Making:
    def __init__(self, words, project):
        self.words, self.project = words, project
        self.nodes, self.edges, self.ids = [], [], {}
        self.drawn = set()

    def node(self, kind, id, properties):
        self.nodes.append({"node_type": kind, "node_id": id, "properties": properties})
        self.ids.setdefault(kind, []).append(id)
        return id

    def edge(self, kind, start, end, properties=None):
        if start != end and (kind, start, end) not in self.drawn:
            self.drawn.add((kind, start, end))
            self.edges.append({"edge_type": kind, "from_id": start, "to_id": end, "properties": properties or {}})

    def any(self, kind):
        """A record of this kind: more often a late one than an early one, as people go on with what is new."""
        held = self.ids[kind]
        return held[int(len(held) * self.words.random.betavariate(2, 1.2))]


def add_the_blocks(making, held, room):
    """The blocks in turn, copy after copy, each under ids of its own, while there is room for a whole one."""
    copy = 0
    while True:
        added = False
        for number, block in enumerate(held):
            if len(block["nodes"]) > room - len(making.nodes):
                continue
            added = True
            ids = {
                n["node_id"]: making.project if n["node_type"] == "Project" else f"{n['node_id']}-b{number}c{copy}"
                for n in block["nodes"]
            }
            for n in block["nodes"]:
                if n["node_type"] != "Project":
                    making.node(n["node_type"], ids[n["node_id"]], renamed(n["properties"], ids))
            for e in block["edges"]:
                making.edge(
                    e["edge_type"],
                    ids.get(e["from_id"], e["from_id"]),
                    ids.get(e["to_id"], e["to_id"]),
                    renamed(e.get("properties") or {}, ids),
                )
        copy += 1
        if not added:
            return


def design(number, size):
    """The document of design `number`, of `size` records."""
    words = Words(1000 + number)
    rand = words.random
    middle = PROSE.get(size, PROSE_OF_THE_REST)
    stamp, held = blocks()
    making = Making(words, "proj:made-up")
    prose = lambda share=1.0: words.prose(size_of_prose(words, middle * share))
    making.node("Project", making.project, {
        "name": f"Made-up design {number:02d}", "domain": "software", "mode": "flexible", "status": "active",
        "objective": words.prose(200)})
    people = [making.node("Contributor", f"who:made-up-{i}", {"name": f"Made-up person {i}", "kind": "person"})
              for i in range(PEOPLE)]
    making.node("Contributor", AGENT, {"name": "The made-up agent", "kind": "automated_agent"})
    for i in range(3):
        making.node("DesignEpoch", f"epoch:made-up-{i}", {
            "name": f"Increment {i}: {words.name()}", "epoch_type": "milestone", "sequence": i + 1,
            "status": ("arrived", "planned", "planned")[i], "description": prose(0.3)})
    for i in range(max(2, size // 300)):
        making.node("Component", f"comp:part-{i}", {
            "name": words.name(), "level": "module", "purpose": words.prose(120), "status": "realized",
            "description": prose(0.4)})
    releases = 120 if size == SIZES[0] else max(1, size // 400)
    for i in range(releases):
        making.node("Release", f"release:made-up-{i:03}", {
            "name": f"Made-up release {i}", "status": "deployed", "version": f"0.{i}.0"})
    add_the_blocks(making, held, size // 5)

    changes = ("new_feature", "defect_fix", "refactor", "documentation")
    n = 0
    while len(making.nodes) < size:
        n += 1
        day = f"2026-{1 + n * 11 // (size + 1):02d}-{1 + n % 28:02d}"
        by = {"role": "author", "acted_at": day}
        need = making.node("Requirement", f"req:made-up-{n}", {
            "name": words.name(), "statement": prose(0.6), "status": rand.choice(("accepted", "accepted", "proposed")),
            "priority": rand.choice(("high", "medium", "low"))})
        making.edge("AUTHORED_BY", need, rand.choice(people), by)
        does = making.node("Capability", f"cap:made-up-{n}", {
            "name": words.name(), "description": prose(), "status": rand.choice(("realized", "realized", "planned"))})
        making.edge("SATISFIES", does, need)
        making.edge("ALLOCATED_TO", does, making.any("Component"))
        if rand.random() < 0.3:
            making.edge("SCHEDULED_FOR", does, f"epoch:made-up-{rand.randrange(3)}")
        if n > 3 and rand.random() < 0.5:
            making.edge("DEPENDS_ON", does, making.any("Capability"))
        if n > 3 and rand.random() < 0.4:
            making.edge("DEPENDS_ON", need, making.any("Requirement"))
        for part in range(rand.choice((1, 1, 2))):
            built = making.node("Artifact", f"art:made-up-{n}-{part}", {
                "name": words.name(), "artifact_type": "code", "location": f"src/{'/'.join(words.some(2))}_{n}_{part}.rs",
                "checksum": f"sha256:{rand.getrandbits(256):064x}", "status": "realized"})
            making.edge("REALIZES", built, does, {"completeness": "complete"})
        check = making.node("Verification", f"ver:made-up-{n}", {
            "name": words.name(), "method": "test", "level": "integration", "status": rand.choice(("passing", "planned")),
            "description": prose(0.7)})
        making.edge("VERIFIES", check, rand.choice((need, does)))
        chosen = making.node("Decision", f"dec:made-up-{n}", {
            "name": words.name(), "decision": prose(), "rationale": prose(), "kind": "choice",
            "status": rand.choice(("accepted", "accepted", "proposed"))})
        making.edge("AUTHORED_BY", chosen, rand.choice(people), by)
        making.edge("GOVERNED_BY", rand.choice((need, does)), chosen)
        if n > 3 and rand.random() < 0.5:
            making.edge("DEPENDS_ON", chosen, making.any("Decision"))
        about = rand.choice((need, does, chosen))
        found = making.node("TemporalFact", f"fact:made-up-{n}", {
            "name": words.name(), "statement": prose(1.4), "fact_type": "finding", "basis": "measured",
            "subject_id": about, "valid_from": day})
        making.edge("HAS_TEMPORAL_FACT", about, found)
        for part in range(2):
            change = making.node("ChangeEvent", f"chg:made-up-{n}-{part}", {
                "name": words.name(), "summary": prose(), "rationale": prose(), "change_type": rand.choice(changes),
                "subject": "system", "detected_at": day})
            making.edge("AUTHORED_BY", change, rand.choice(people), by)
            for _ in range(rand.randint(1, 4)):
                making.edge("CHANGED", change, rand.choice((need, does, chosen, making.any("Capability"))),
                            {"action": "modified"})
    for i in range(6):
        making.node("Question", f"question:made-up-{i}", {
            "question": words.prose(90), "status": "asked", "asked_of": rand.choice(people)})
        making.edge("ASKS_ABOUT", f"question:made-up-{i}", making.any("Requirement"))

    ship(making, releases, LINKS.get(size, len(making.nodes) * 3))
    return {"graph_id": id_of(number), "stamp": stamp, "nodes": making.nodes, "edges": making.edges}


# The made-up lines of reasoning: the claims concluded from others, how many premises each step takes, the circles of
# objections and how many claims go round in each, the claims laid over the circles, the steps of the one chain, and the
# rivals, each of which goes against every other.
CLAIMS, PREMISES, CIRCLES, ROUND, OVER, CHAIN, RIVALS = 600, 3, 40, 3, 60, 2000, 30


def lines_of_reasoning():
    """One document of nothing but reasoning, numbered after the 25."""
    number = len(SIZES)
    words = Words(1000 + number)
    rand = words.random
    making = Making(words, "proj:made-up")
    stamp, _ = blocks()
    making.node("Project", making.project, {
        "name": f"Made-up design {number:02d}", "domain": "other", "mode": "flexible", "status": "active",
        "objective": words.prose(200)})
    making.node("Contributor", AGENT, {"name": "The made-up agent", "kind": "automated_agent"})

    def says(id, **more):
        return making.node("Requirement", id, {
            "name": words.name(), "statement": words.prose(300), "status": "accepted", "priority": "medium", **more})

    def step(id, premises, conclusion, **more):
        making.node("Inference", id, {"name": words.name(), "rule": "all", **more})
        for premise in premises:
            making.edge("PREMISE_OF", premise, id)
        making.edge("CONCLUDES", id, conclusion)

    def objects(one, other):
        making.edge("CONTRADICTS", one, other, {"alignment": "opposing", "evidence": words.prose(60)})

    # What the claims rest on: things taken as given, measured findings, and checks that pass or have not run.
    held = [says(f"req:given-{i}", statement_kind="axiom", taken_as_given=True) for i in range(CLAIMS // 4)]
    for i in range(CLAIMS // 4):
        held.append(making.node("TemporalFact", f"fact:seen-{i}", {
            "name": words.name(), "statement": words.prose(300), "fact_type": "finding", "basis": "measured",
            "subject_id": making.project, "valid_from": "2026-03-01"}))
        held.append(making.node("Verification", f"ver:tried-{i}", {
            "name": words.name(), "method": "test", "level": "unit",
            "status": rand.choice(("passing", "passing", "passing", "planned"))}))
    # Claims, each from others: more often from late ones, so that lines grow long and are shared.
    for i in range(CLAIMS):
        claim = says(f"req:claim-{i}", statement_kind="proposition")
        below = {held[int(len(held) * rand.betavariate(2, 1.2))] for _ in range(PREMISES)}
        step(f"inf:step-{i}", sorted(below), claim, rule=rand.choice(("all", "all", "all", "any")))
        if rand.random() < 0.1:
            objection = says(f"req:objection-{i}", statement_kind="objection")
            objects(objection, claim)
            if rand.random() < 0.7:
                reply = says(f"req:reply-{i}", statement_kind="reply", taken_as_given=True)
                objects(reply, objection)
        held.append(claim)
    # Circles: in each, every claim objects to the next. Claims over them take one from each of several, layer on layer,
    # which without what a circle came to being kept takes a time that doubles with every layer.
    over = []
    for i in range(CIRCLES):
        around = [says(f"req:round-{i}-{j}", statement_kind="proposition") for j in range(ROUND)]
        for one, other in zip(around, around[1:] + around[:1]):
            objects(one, other)
        over.append(around[0])
    for i in range(OVER):
        claim = says(f"req:over-{i}", statement_kind="proposition")
        step(f"inf:over-{i}", over[-PREMISES - 1 :], claim)
        over.append(claim)
    # One chain, each claim from the one before.
    last = says("req:link-0", statement_kind="axiom", taken_as_given=True)
    for i in range(1, CHAIN + 1):
        claim = says(f"req:link-{i}", statement_kind="proposition")
        step(f"inf:link-{i}", [last], claim)
        last = claim
    # Rivals, each held by a step of its own and going against every other: walked, as many ways round as orders of them.
    rivals = [says(f"req:rival-{i}", statement_kind="proposition") for i in range(RIVALS)]
    for i, rival in enumerate(rivals):
        step(f"inf:rival-{i}", [f"req:given-{i}"], rival)
        for other in rivals:
            if other != rival:
                objects(rival, other)
    return {"graph_id": id_of(number), "stamp": stamp, "nodes": making.nodes, "edges": making.edges}


def ship(making, releases, links):
    """Each release ships its share of the files and parts, until the design holds about `links` links."""
    shipped = making.ids.get("Artifact", []) + making.ids["Component"]
    each = min(max(links - len(making.edges), releases) // releases, len(shipped))
    for r in range(releases):
        start = r * len(shipped) // releases
        for j in range(each):
            making.edge("INCLUDES", f"release:made-up-{r:03}", shipped[(start + j) % len(shipped)])


def id_of(number):
    return f"{0x10AD_0000_0000_0000 + number:016x}"
