"""Made-up designs that each hold one or two rules of a line of reasoning, for the rules reflow2's own server tests do
not reach (its library tests reach them in Rust, which cannot be followed). `lines_of_reasoning.py` imports each into
reflow2 0.105.0 and keeps what it answers. Nothing here says what an answer should be.

The subject is a small orchard with a cold store. Every name, number and source in it is made up.
"""

import json

MADE = []


def made(*rules, stamps=False, seeds=None):
    """Keep what a function writes as a design named after it, with the `rules` it is there for. `stamps` says that
    the times a server recorded are part of it, and `seeds` names the premises a change is walked from when that is not
    every one."""

    def keep(write):
        design = Written(write.__name__, list(rules), stamps, seeds)
        write(design)
        MADE.append(design)
        return write

    return keep


class Written:
    """A design written down record by record. Each method gives back the id it wrote."""

    def __init__(self, name, rules, stamps, seeds):
        self.name, self.rules, self.stamps, self.seeds = name, rules, stamps, seeds
        self.nodes, self.edges = [], []

    def document(self):
        return {"nodes": self.nodes, "edges": self.edges}

    def node(self, kind, name, /, **fields):
        fields = {k: v for k, v in fields.items() if v is not None}
        self.nodes.append({"node_type": kind, "node_id": name, "properties": fields})
        return name

    def link(self, kind, start, end, **fields):
        self.edges.append({"edge_type": kind, "from_id": start, "to_id": end, "properties": fields})

    def _named(self, kind, name, words, fields):
        plain = name.split(":", 1)[1].replace("-", " ").capitalize()
        return self.node(kind, name, **{"name": plain, **words(plain), **fields})

    def req(self, name, **fields):
        return self._named("Requirement", name, lambda plain: {"statement": f"{plain}."}, fields)

    def con(self, name, **fields):
        return self._named("Constraint", name, lambda plain: {"statement": f"{plain}."}, fields)

    def dec(self, name, status="accepted", **fields):
        fields = {"status": status, **fields}
        return self._named("Decision", name, lambda plain: {"decision": f"{plain}."}, fields)

    def ver(self, name, status="passing", **fields):
        return self._named("Verification", name, lambda _: {}, {"status": status, **fields})

    def art(self, name, **fields):
        return self._named("Artifact", name, lambda _: {}, fields)

    def cap(self, name, **fields):
        return self._named("Capability", name, lambda plain: {"description": f"{plain}."}, fields)

    def component(self, name, **fields):
        return self._named("Component", name, lambda plain: {"purpose": f"{plain}."}, fields)

    def fact(self, name, about, **fields):
        fields = {"subject_id": about, **fields}
        written = self._named("TemporalFact", name, lambda p: {"statement": f"{p}."}, fields)
        self.link("HAS_TEMPORAL_FACT", about, name)
        return written

    def given(self, *names, **fields):
        for name in names:
            self.req(name, taken_as_given=True, **fields)

    def step(self, name, conclusion, *premises, assumed=(), reads=None, held=None, **fields):
        """A step from its premises to its conclusion. `reads` says what a premise is read as, `held` how an assumed
        one is held, each by the premise's id."""
        self.node("Inference", name, **{"rule": "all", **fields})
        for premise in premises:
            as_what = {"reads_as": reads[premise]} if reads and premise in reads else {}
            self.link("PREMISE_OF", premise, name, **as_what)
        for premise in assumed:
            how = {"held_as": held[premise]} if held and premise in held else {}
            self.link("PREMISE_OF", premise, name, role="assumed", **how)
        self.link("CONCLUDES", name, conclusion)
        return name

    def against(self, objection, target, how="opposing", **fields):
        said = {"evidence": "Said at the spring walk."} if how == "opposing" else {}
        self.link("CONTRADICTS", objection, target, alignment=how, **{**said, **fields})

    def person(self, name):
        plain = name.split(":", 1)[1].capitalize()
        return self.node("Contributor", name, name=plain, contributor_type="human")

    def signed(self, record, who, role="approver"):
        self.link("AUTHORED_BY", record, who, roles=[role])

    def built(self, name, checked="passing"):
        """A capability that is realized, with a check of the status given, or with none."""
        plain = name.split(":", 1)[1]
        self.cap(name, status="realized")
        self.art(f"art:{plain}", artifact_type="document", status="realized", location=f"docs/{plain}.md")
        self.link("REALIZES", f"art:{plain}", name)
        if checked:
            self.ver(f"ver:{plain}", checked)
            self.link("VERIFIES", f"ver:{plain}", name)
        return name


# --- how a step combines its premises ---------------------------------------------------------------------------------


@made("rule all", "rule any", "a premise that holds, that fails and that is unknown")
def all_and_any(d):
    d.given("req:the-store-is-dry", "req:the-store-is-cold")
    d.req("req:the-door-seals")
    d.ver("ver:the-fan-turns", "failing")
    for rule in ("all", "any"):
        for word, second in (
            ("held", "req:the-store-is-cold"),
            ("unknown", "req:the-door-seals"),
            ("failing", "ver:the-fan-turns"),
        ):
            claim = d.req(f"req:apples-keep-{rule}-{word}", status="met")
            d.step(f"inf:{rule}-{word}", claim, "req:the-store-is-dry", second, rule=rule)
    d.req("req:apples-keep-any-of-none")
    pair = ("req:the-door-seals", "ver:the-fan-turns")
    d.step("inf:any-of-none", "req:apples-keep-any-of-none", *pair, rule="any")


@made("rule k_of_n: reached, not reached, not settled, without its k, and with a k out of range")
def k_of_n(d):
    d.given("req:the-first-gauge-agrees", "req:the-second-gauge-agrees")
    d.req("req:the-third-gauge-agrees")
    d.ver("ver:the-fourth-gauge", "failing")
    d.ver("ver:the-fifth-gauge", "failing")
    gauges = ("req:the-first-gauge-agrees", "req:the-second-gauge-agrees", "req:the-third-gauge-agrees")
    for word, k, premises in (
        ("reached", 2, gauges),
        ("not-settled", 3, gauges),
        ("not-reached", 2, (gauges[0], "ver:the-fourth-gauge", "ver:the-fifth-gauge")),
        ("without-its-k", None, gauges),
        ("k-too-large", 5, gauges),
        ("k-of-zero", 0, gauges),
    ):
        claim = d.req(f"req:the-reading-is-sound-{word}")
        d.step(f"inf:vote-{word}", claim, *premises, rule="k_of_n", k=k)


@made("rule immediate, with a premise and with none", "a step with no premise", "an objection to an immediate step")
def immediate(d):
    d.given("req:the-apple-is-in-my-hand")
    d.step("inf:seen", d.req("req:there-is-an-apple"), "req:the-apple-is-in-my-hand", rule="immediate")
    d.step("inf:plain", d.req("req:something-is-here"), rule="immediate")
    d.step("inf:from-nothing", d.req("req:the-crop-is-good"))
    d.step("inf:doubted", d.req("req:the-apple-is-ripe"), rule="immediate")
    d.given("req:colour-misleads", statement_kind="objection")
    d.against("req:colour-misleads", "inf:doubted")


@made("a chain of steps confirmed by a person, by a checker, by one of them only, and by nobody")
def proven_and_shown(d):
    d.given("req:a-tree-has-roots", statement_kind="axiom")
    d.given("req:roots-hold-water", statement_kind="definition")
    d.req("req:a-tree-holds-water", statement_kind="lemma")
    d.req("req:a-tree-outlives-a-dry-week", statement_kind="theorem")
    d.req("req:an-orchard-outlives-a-dry-week", statement_kind="corollary")
    person = {"confirmed_by": "who:ann", "confirmed_how": "person", "confirmed_at": "2026-05-01"}
    d.person("who:ann")
    premises = ("req:a-tree-has-roots", "req:roots-hold-water")
    d.step("inf:roots", "req:a-tree-holds-water", *premises, rule_name="modus ponens", **person)
    checker = {"confirmed_by": "a proof checker", "confirmed_how": "checker"}
    d.step("inf:week", "req:a-tree-outlives-a-dry-week", "req:a-tree-holds-water", **checker)
    d.step("inf:orchard", "req:an-orchard-outlives-a-dry-week", "req:a-tree-outlives-a-dry-week")


# --- what kind of statement -------------------------------------------------------------------------------------------

KINDS = (
    "theorem lemma corollary proposition definition axiom conjecture hypothesis falsum objection reply "
    "unstated_premise method_rule evidence judgement bridge"
).split()


@made("each statement_kind as a premise, not marked as given")
def kinds_as_premises(d):
    for kind in KINDS:
        name = kind.replace("_", "-")
        premise = d.req(f"req:one-{name}", statement_kind=kind)
        d.step(f"inf:from-{name}", d.req(f"req:what-rests-on-the-{name}"), premise)


@made("each statement_kind taken as given")
def kinds_taken_as_given(d):
    for kind in KINDS:
        name = kind.replace("_", "-")
        premise = d.req(f"req:given-{name}", statement_kind=kind, taken_as_given=True)
        d.step(f"inf:from-{name}", d.req(f"req:what-rests-on-the-{name}"), premise)


@made("each statement_kind as a conclusion, from a premise that holds and from one that is unknown")
def kinds_as_conclusions(d):
    d.given("req:the-ground-is-level")
    d.req("req:the-ground-drains")
    for kind in KINDS:
        name = kind.replace("_", "-")
        for word, premise in (("held", "req:the-ground-is-level"), ("open", "req:the-ground-drains")):
            claim = d.req(f"req:{word}-{name}", statement_kind=kind)
            d.step(f"inf:{word}-{name}", claim, premise)


@made("each statement_kind on a Constraint")
def kinds_on_constraints(d):
    for kind in KINDS:
        name = kind.replace("_", "-")
        given = {"taken_as_given": True} if kind in ("axiom", "theorem", "definition") else {}
        premise = d.con(f"con:one-{name}", statement_kind=kind, **given)
        d.step(f"inf:from-{name}", d.req(f"req:what-rests-on-the-{name}"), premise)


@made("a failed route: named whole, named in part, disputed, withdrawn, and toward a step")
def failed_routes(d):
    d.req("req:apples-keep-till-spring", statement_kind="conjecture")
    d.given("req:the-cellar-is-damp")
    d.step("inf:keeping", "req:apples-keep-till-spring", "req:the-cellar-is-damp")
    route = {"statement_kind": "failed_route"}
    d.req("req:by-waxing-each-apple", route_to="req:apples-keep-till-spring", fails_at="the third wash",
          fails_because="the wax lifts in water", would_hold_if="the wax held in water",
          route_rests_on=["req:the-cellar-is-damp", "req:nowhere"], **route)
    d.req("req:by-turning-them-weekly", route_to="inf:keeping", fails_at_step="inf:keeping", **route)
    d.req("req:by-hope", **route)
    d.req("req:by-packing-in-straw", route_to="req:apples-keep-till-spring", fails_because="straw rots", **route)
    d.given("req:straw-does-not-rot", statement_kind="objection")
    d.req("req:perhaps-dry-straw", statement_kind="objection")
    d.link("CONTRADICTS", "req:straw-does-not-rot", "req:by-packing-in-straw", alignment="opposing")
    d.against("req:perhaps-dry-straw", "req:by-waxing-each-apple")
    d.req("req:by-freezing", route_to="req:apples-keep-till-spring", **route)
    d.dec("dec:the-freezing-route-is-withdrawn")
    d.link("OBSOLETES", "dec:the-freezing-route-is-withdrawn", "req:by-freezing")


# --- what a premise is read as ----------------------------------------------------------------------------------------


@made("a requirement read as intent and as delivery, by status", "a premise of a Decision is read as intent")
def intent_and_delivery(d):
    needs = []
    for status in ("proposed", "accepted", "deferred", "dropped", "met"):
        needs.append(d.req(f"req:need-{status}", status=status))
    d.req("req:need-shown", taken_as_given=True)
    d.built("cap:keep-cold")
    d.req("req:need-delivered", status="accepted")
    d.link("SATISFIES", "cap:keep-cold", "req:need-delivered")
    needs += ["req:need-delivered", "req:need-shown"]
    for need in needs:
        word = need.split("need-")[1]
        d.step(f"inf:plain-{word}", d.dec(f"dec:buy-for-{word}"), need)
        reads = {"reads": {need: "delivery"}}
        d.step(f"inf:delivered-{word}", d.dec(f"dec:pay-for-{word}", "proposed"), need, **reads)
        reads = {"reads": {need: "intent"}}
        d.step(f"inf:wanted-{word}", d.req(f"req:there-is-a-reason-for-{word}"), need, **reads)
    d.step("inf:wanted-check", d.dec("dec:trust-the-check"), "ver:keep-cold", reads={"ver:keep-cold": "intent"})


@made("a capability read as intent by the needs it serves", "an interface read as intent by what governs it")
def capabilities_and_interfaces_as_intent(d):
    for status in ("proposed", "accepted", "dropped"):
        d.req(f"req:need-{status}", status=status)
    served = {"none": (), "accepted": ("accepted", "dropped"), "dropped": ("dropped",),
              "unsettled": ("proposed", "dropped")}
    for word, needs in served.items():
        d.cap(f"cap:serves-{word}", status="planned")
        for need in needs:
            d.link("SATISFIES", f"cap:serves-{word}", f"req:need-{need}")
        d.step(f"inf:cap-{word}", d.dec(f"dec:build-{word}"), f"cap:serves-{word}")
    d.built("cap:keep-cold")
    d.step("inf:cap-delivered", d.req("req:the-store-is-cold"), "cap:keep-cold")
    d.cap("cap:keep-dry", status="planned")
    d.step("inf:cap-not-delivered", d.req("req:the-store-is-dry"), "cap:keep-dry")
    d.dec("dec:one-plug")
    d.dec("dec:two-plugs", "rejected")
    d.dec("dec:three-plugs", "proposed")
    for word, by in (("nothing", ()), ("accepted", ("one-plug", "two-plugs")), ("rejected", ("two-plugs",)),
                     ("unsettled", ("three-plugs", "two-plugs"))):
        face = d.node("Interface", f"if:governed-by-{word}", name=f"The plug governed by {word}")
        for decision in by:
            d.link("GOVERNED_BY", face, f"dec:{decision}")
        d.step(f"inf:if-{word}", d.dec(f"dec:wire-for-{word}"), face)
    d.node("Interface", "if:its-own", name="The plug governed by what it supports")
    d.dec("dec:wire-its-own")
    d.link("GOVERNED_BY", "if:its-own", "dec:wire-its-own")
    d.step("inf:if-its-own", "dec:wire-its-own", "if:its-own")


@made("a requirement whose only ground is the decision it supports: circular")
def a_circle_of_intent(d):
    d.dec("dec:plant-pears")
    d.dec("dec:keep-the-hedge")
    d.req("req:pears-are-wanted", status="accepted")
    d.link("GOVERNED_BY", "req:pears-are-wanted", "dec:plant-pears")
    d.step("inf:pears", "dec:plant-pears", "req:pears-are-wanted")
    d.req("req:shelter-is-wanted", status="accepted")
    d.link("GOVERNED_BY", "req:shelter-is-wanted", "dec:keep-the-hedge")
    d.link("GOVERNED_BY", "req:shelter-is-wanted", "dec:plant-pears")
    d.step("inf:hedge", "dec:keep-the-hedge", "req:shelter-is-wanted")
    d.cap("cap:shelter-the-pears")
    d.link("SATISFIES", "cap:shelter-the-pears", "req:pears-are-wanted")
    d.step("inf:pears-by-shelter", "dec:plant-pears", "cap:shelter-the-pears")


@made("the premise types whose truth is not computed",
      "a premise that is a step: one that holds, is unknown, is grasped at once and is defeated")
def other_types_as_premises(d):
    d.component("cmp:the-shed")
    d.node("Resource", "res:water", name="Water", resource_type="other")
    d.node("Project", "prj:orchard", name="The orchard", objective="Apples kept till spring.")
    d.art("art:a-map", artifact_type="diagram")
    for name in ("cmp:the-shed", "res:water", "prj:orchard", "art:a-map"):
        d.step(f"inf:from-{name.split(':')[0]}", d.req(f"req:it-follows-from-{name.split(':')[1]}"), name)
    d.given("req:the-slope-faces-south")
    d.step("inf:warm", d.req("req:the-slope-is-warm"), "req:the-slope-faces-south")
    d.step("inf:about-a-step", d.req("req:the-argument-is-sound"), "inf:warm")
    d.req("req:the-slope-is-drained")
    d.step("inf:drained", d.req("req:the-slope-is-dry"), "req:the-slope-is-drained")
    d.step("inf:felt", d.req("req:the-slope-is-steep"), rule="immediate")
    d.step("inf:shaded", d.req("req:the-slope-is-shaded"), "req:the-slope-faces-south")
    d.ver("ver:the-sun-was-seen")
    d.against("ver:the-sun-was-seen", "inf:shaded")
    for word in ("drained", "felt", "shaded"):
        d.step(f"inf:about-{word}", d.req(f"req:the-argument-is-sound-{word}"), f"inf:{word}")
    d.node("ChangeEvent", "ce:the-hedge-was-cut", name="The hedge was cut", change_type="environment_change",
           rationale="It shaded the slope.")
    d.step("inf:from-a-change", d.req("req:the-slope-is-open"), "ce:the-hedge-was-cut")
    d.against("ver:the-sun-was-seen", "ce:the-hedge-was-cut")
    for status in ("passing", "failing", "planned", "skipped", "superseded"):
        d.ver(f"ver:walked-{status}", status)
        d.step(f"inf:by-a-check-{status}", d.req(f"req:the-fence-stands-{status}"), f"ver:walked-{status}")
    for status in ("accepted", "proposed", "rejected", "superseded", "deferred", "contested"):
        d.dec(f"dec:fence-{status}", status)
        d.step(f"inf:by-a-decision-{status}", d.req(f"req:deer-stay-out-{status}"), f"dec:fence-{status}")


# --- assumptions ------------------------------------------------------------------------------------------------------


@made("an assumed premise held as a supposition, a principle, a model, two ways at once, and unmarked")
def assumptions_and_how_they_are_held(d):
    d.given("req:the-roof-is-sound")
    for word in ("supposition", "principle", "model"):
        premise = d.req(f"req:taken-as-a-{word}")
        claim = d.req(f"req:what-holds-under-the-{word}")
        d.step(f"inf:under-a-{word}", claim, "req:the-roof-is-sound", assumed=[premise], held={premise: word})
        d.step(f"inf:above-a-{word}", d.req(f"req:further-under-the-{word}"), claim)
    d.req("req:taken-unmarked")
    d.step("inf:under-unmarked", d.req("req:what-holds-under-it"), "req:the-roof-is-sound",
           assumed=["req:taken-unmarked"])
    d.req("req:taken-both-ways")
    for word in ("supposition", "model"):
        d.step(f"inf:both-{word}", d.req(f"req:both-ways-{word}"), assumed=["req:taken-both-ways"],
               held={"req:taken-both-ways": word})
    d.req("req:taken-by-nobody", statement_kind="hypothesis")
    d.dec("dec:build-on-a-model")
    d.step("inf:decide-on-a-model", "dec:build-on-a-model", "req:what-holds-under-the-model")


@made("a reductio", "a supposition discharged by one line and open on another", "falsum under a supposition")
def discharged_suppositions(d):
    d.given("req:every-store-has-a-door")
    d.req("req:suppose-no-door", statement_kind="hypothesis")
    d.req("req:a-contradiction", statement_kind="falsum")
    d.step("inf:absurd", "req:a-contradiction", "req:every-store-has-a-door", assumed=["req:suppose-no-door"])
    d.step("inf:reductio", d.req("req:the-store-has-a-door", statement_kind="theorem"), "req:a-contradiction",
           discharges=["req:suppose-no-door"], rule_name="reductio")
    d.req("req:suppose-frost", statement_kind="hypothesis")
    d.step("inf:frost", d.req("req:the-pipes-freeze"), assumed=["req:suppose-frost"])
    d.step("inf:if-frost", d.req("req:frost-would-freeze-the-pipes"), "req:the-pipes-freeze",
           discharges=["req:suppose-frost"])
    d.step("inf:still-open", d.req("req:the-pipes-burst"), "req:the-pipes-freeze")
    d.step("inf:discharges-nothing-beneath", d.req("req:the-door-is-wide"), "req:every-store-has-a-door",
           discharges=["req:suppose-frost"])


@made("cases declared exhaustive by a record that holds, is unknown, fails, is assumed, and not declared")
def cases(d):
    d.given("req:the-year-is-a-year")
    d.given("req:wet-or-dry-held")
    d.req("req:wet-or-dry-unknown")
    d.ver("ver:wet-or-dry-failing", "failing")
    d.req("req:wet-or-dry-assumed")
    for word, record in (("held", "req:wet-or-dry-held"), ("unknown", "req:wet-or-dry-unknown"),
                         ("failing", "ver:wet-or-dry-failing"), ("assumed", "req:wet-or-dry-assumed"),
                         ("undeclared", None), ("missing", "req:nowhere")):
        both = []
        for case in ("wet", "dry"):
            d.req(f"req:{case}-{word}", statement_kind="hypothesis")
            both.append(d.req(f"req:fruit-if-{case}-{word}"))
            d.step(f"inf:{case}-{word}", both[-1], "req:the-year-is-a-year", assumed=[f"req:{case}-{word}"])
        named = [record] if record and word not in ("missing", "assumed") else []
        d.step(f"inf:split-{word}", d.req(f"req:fruit-{word}"), *both, *named,
               assumed=[record] if word == "assumed" else [], rule_name="proof by cases",
               cases=[f"req:wet-{word}", f"req:dry-{word}"], cases_exhaustive=record)


@made("a rule node that holds, is unknown, fails, is an assumption and is not there")
def rule_nodes(d):
    d.given("req:the-ladder-is-long")
    d.given("req:a-rule-that-holds", statement_kind="method_rule")
    d.req("req:a-rule-nobody-settled", statement_kind="method_rule")
    d.dec("dec:a-rule-rejected", "rejected")
    d.req("req:a-rule-refuted", statement_kind="method_rule", taken_as_given=True)
    d.ver("ver:a-counterexample")
    d.against("ver:a-counterexample", "req:a-rule-refuted")
    d.req("req:a-rule-supposed", statement_kind="hypothesis")
    for rule in ("req:a-rule-that-holds", "req:a-rule-nobody-settled", "dec:a-rule-rejected",
                 "req:a-rule-refuted", "req:a-rule-supposed", "req:nowhere"):
        word = rule.split(":")[1]
        d.step(f"inf:by-{word}", d.req(f"req:reach-by-{word}"), "req:the-ladder-is-long", rule_node=rule)


@made("a generalization that holds, over a fixed variable, under an open assumption that names it or says nothing")
def generalizations(d):
    d.given("req:trees-differ", variables=["tree"])
    d.given("req:this-tree-is-the-old-one", fixes=["tree"])
    d.step("inf:any-tree", d.req("req:every-tree-differs"), "req:trees-differ", generalizes_over=["tree"])
    d.step("inf:one-tree", d.req("req:the-old-one-bends"), "req:this-tree-is-the-old-one")
    d.step("inf:all-from-one", d.req("req:every-tree-bends"), "req:the-old-one-bends", generalizes_over=["tree"])
    d.req("req:suppose-the-tree-is-tall", statement_kind="hypothesis", variables=["tree"])
    d.req("req:suppose-it-rains", statement_kind="hypothesis")
    d.req("req:suppose-wind", statement_kind="hypothesis", variables=[])
    for word, supposed in (("tall", "req:suppose-the-tree-is-tall"), ("rain", "req:suppose-it-rains"),
                           ("wind", "req:suppose-wind")):
        claim = d.req(f"req:it-sways-in-{word}")
        d.step(f"inf:sways-{word}", claim, "req:trees-differ", assumed=[supposed])
        d.step(f"inf:every-{word}", d.req(f"req:every-tree-sways-in-{word}"), claim, generalizes_over=["tree"])
    d.step("inf:every-tall-discharged", d.req("req:every-tall-tree-sways"), "req:it-sways-in-tall",
           generalizes_over=["tree"], discharges=["req:suppose-the-tree-is-tall"])
    d.ver("ver:one-tree-measured", fixes=["tree"])
    d.step("inf:every-measured", d.req("req:every-tree-is-measured"), "ver:one-tree-measured",
           generalizes_over=["tree", "season"])


@made("two lines stated independent that are, that share a step, a premise, a citation and an exception",
      "every line of a claim resting on one lemma")
def independence(d):
    d.given("req:snow-lies-long", "req:the-stream-freezes")
    d.given("req:a-known-frost-law", statement_kind="theorem")
    lemma = d.req("req:winters-are-hard", statement_kind="lemma")
    d.step("inf:winters", lemma, "req:snow-lies-long")
    claim = d.req("req:the-roots-need-cover")
    d.step("inf:by-snow", claim, "req:snow-lies-long")
    d.step("inf:by-stream", claim, "req:the-stream-freezes", independent_of=["inf:by-snow"])
    d.step("inf:by-snow-again", claim, "req:snow-lies-long", "req:the-stream-freezes", independent_of=["inf:by-snow"])
    cover = d.req("req:straw-is-needed")
    d.step("inf:straw-one", cover, lemma)
    d.step("inf:straw-two", cover, lemma, "req:the-stream-freezes", independent_of=["inf:straw-one"])
    d.step("inf:straw-three", cover, lemma, "req:the-stream-freezes", independent_of=["inf:straw-one"],
           independent_except=[lemma])
    by_law = d.req("req:the-pipes-need-cover")
    d.step("inf:law-one", by_law, "req:a-known-frost-law")
    d.step("inf:law-two", by_law, "req:a-known-frost-law", "req:the-stream-freezes", independent_of=["inf:law-one"])
    d.step("inf:not-a-step", d.req("req:hats-are-needed"), "req:snow-lies-long",
           independent_of=["req:straw-is-needed", "inf:nowhere"])


@made("two lines under one supposition stated independent", "two lines that share what they are named after")
def independence_under_one_setting(d):
    d.req("req:suppose-a-hard-winter", statement_kind="hypothesis")
    d.given("req:the-wall-is-thin", statement_kind="definition")
    d.given("req:the-floor-is-stone")
    claim = d.req("req:the-store-freezes")
    d.step("inf:through-the-wall", claim, "req:the-wall-is-thin", assumed=["req:suppose-a-hard-winter"])
    d.step("inf:through-the-floor", claim, "req:the-floor-is-stone", "req:the-wall-is-thin",
           assumed=["req:suppose-a-hard-winter"], independent_of=["inf:through-the-wall"])


# --- what comes from outside the design -------------------------------------------------------------------------------


@made("a bridge as a premise, a bridge a step concludes, and a bridge that is refuted")
def bridges(d):
    d.given("req:the-sum-is-forty", statement_kind="theorem")
    d.req("req:the-sum-models-the-crop", statement_kind="bridge")
    d.step("inf:crop", d.req("req:the-crop-is-forty-crates"), "req:the-sum-is-forty", "req:the-sum-models-the-crop")
    d.step("inf:cart", d.req("req:two-carts-will-do"), "req:the-crop-is-forty-crates")
    d.given("req:crates-are-alike")
    d.req("req:crates-model-weight", statement_kind="bridge")
    d.step("inf:argued-bridge", "req:crates-model-weight", "req:crates-are-alike")
    d.step("inf:weight", d.req("req:the-load-is-a-tonne"), "req:crates-model-weight")
    d.req("req:sums-model-taste", statement_kind="bridge")
    d.given("req:taste-is-not-a-sum")
    d.against("req:taste-is-not-a-sum", "req:sums-model-taste")
    d.step("inf:taste", d.req("req:the-apples-are-sweet"), "req:sums-model-taste")
    d.dec("dec:hire-two-carts")
    d.step("inf:hire", "dec:hire-two-carts", "req:two-carts-will-do")


@made("a cited result with a pinned source, an unpinned one, one named and not read, a weak one, and none")
def cited_results(d):
    sources = {
        "pinned": {"checksum": "sha256:" + "a" * 64},
        "unpinned": {},
        "not-read": {"checksum": "sha256:" + "b" * 64, "not_read": True},
        "weak": {"checksum": "sha256:" + "c" * 64, "source_reliability": "E", "information_credibility": "5"},
        "strong": {"checksum": "sha256:" + "d" * 64, "source_reliability": "A", "information_credibility": "1"},
        "half-graded": {"checksum": "sha256:" + "e" * 64, "source_reliability": "B"},
        "none": None,
    }
    for word, fields in sources.items():
        cited = d.req(f"req:cited-{word}", statement_kind="theorem", taken_as_given=True)
        if fields is not None:
            d.art(f"art:book-{word}", artifact_type="document", location=f"books/{word}.pdf", **fields)
            d.link("DOCUMENTS", f"art:book-{word}", cited)
        d.step(f"inf:from-{word}", d.req(f"req:it-follows-{word}"), cited)
    cited = d.con("con:cited-limit", statement_kind="lemma", taken_as_given=True)
    d.step("inf:from-a-limit", d.req("req:it-follows-from-a-limit"), cited)
    broken = d.con("con:cited-and-broken", statement_kind="lemma", taken_as_given=True)
    d.ver("ver:it-breaks")
    d.link("VIOLATES", "ver:it-breaks", broken)
    d.step("inf:from-a-broken-limit", d.req("req:it-follows-from-a-broken-limit"), broken)
    d.req("req:cited-definition", statement_kind="definition", taken_as_given=True)
    d.link("DOCUMENTS", "art:book-pinned", "req:cited-definition")
    d.req("req:cited-but-not-given", statement_kind="proposition")
    d.link("DOCUMENTS", "art:book-pinned", "req:cited-but-not-given")
    d.step("inf:from-both", d.req("req:it-follows-from-both"), "req:cited-definition", "req:cited-but-not-given")


@made("evidence with each grade, with no source, a pinned one and an unpinned one", "evidence on a Constraint")
def graded_evidence(d):
    pinned = {"checksum": "sha256:" + "f" * 64}
    d.art("art:the-log", artifact_type="data", location="logs/store.csv", **pinned)
    d.art("art:a-letter", artifact_type="document", location="letters/one.txt")
    grades = {
        "sure": {"source_reliability": "A", "information_credibility": "1", "confidence": "high"},
        "fair": {"source_reliability": "C", "information_credibility": "3", "confidence": "moderate"},
        "poor": {"source_reliability": "E", "information_credibility": "5", "confidence": "low"},
        "unknown": {"source_reliability": "F", "information_credibility": "6"},
        "none": {},
    }
    for word, grade in grades.items():
        seen = d.req(f"req:seen-{word}", statement_kind="evidence", reported_at="2026-03-01", **grade)
        d.link("DOCUMENTS", "art:the-log", seen)
        d.step(f"inf:from-{word}", d.req(f"req:the-store-kept-cold-{word}"), seen)
    d.req("req:seen-by-letter", statement_kind="evidence")
    d.link("DOCUMENTS", "art:a-letter", "req:seen-by-letter")
    d.step("inf:from-a-letter", d.req("req:the-store-kept-dry"), "req:seen-by-letter")
    d.con("con:seen-as-a-limit", statement_kind="evidence", source_reliability="B", information_credibility="2")
    d.step("inf:from-a-limit", d.req("req:the-store-kept-still"), "con:seen-as-a-limit")
    d.given("req:cold-stores-keep-apples")
    d.step("inf:further", d.req("req:the-apples-kept"), "req:the-store-kept-cold-sure", "req:cold-stores-keep-apples")
    d.step("inf:decide", d.dec("dec:keep-this-store"), "req:the-apples-kept")


# --- checks and tests -------------------------------------------------------------------------------------------------


def block(reject, alpha="0.05", alpha_node=None, **fields):
    """A hypothesis test's record, as `hypothesis_test` holds one."""
    level = {"value": alpha, **({"source": {"design_node": alpha_node}} if alpha_node else {})}
    told = {
        "test": "sign_test",
        "title": "a sign test of two shelves",
        "h0": "the two shelves keep apples equally long",
        "h1": "the upper shelf keeps them longer",
        "alternative": "greater",
        "alpha": level,
        "p_value": {"value": "0.01" if reject else "0.4"},
        "n": ["20", "20"],
        "decision": f"{'reject' if reject else 'do not reject'} H0 at α = {alpha}",
        "reject_h0": reject,
        "assumptions": ["the shelves were filled by lot"],
    }
    return json.dumps({**told, **fields}, sort_keys=True, ensure_ascii=False)


def tested(d, word, record, outcome="pass", **fields):
    """A passing test with a kept record, and a claim a step rests on it."""
    d.ver(f"ver:shelves-{word}", computed=True, hypothesis_test=record, method="analysis",
          findings="The record states the decision.", **fields)
    d.art(f"art:record-{word}", artifact_type="test_result", location=f"calc/{word}.calc.json",
          checksum="sha256:" + "1" * 64)
    d.link("PRODUCES", f"ver:shelves-{word}", f"art:record-{word}", outcome=outcome)
    d.step(f"inf:from-{word}", d.req(f"req:the-upper-shelf-is-better-{word}"), f"ver:shelves-{word}")


@made("a hypothesis test that rejects and one that does not", "a test as an objection", "a test that cannot be read",
      "a test's assumption that is refuted and one that is open")
def hypothesis_tests(d):
    tested(d, "rejecting", block(True))
    tested(d, "not-rejecting", block(False))
    tested(d, "unreadable", '{"test": "sign_test"}')
    tested(d, "not-json", "no record")
    for word in ("settled", "open", "refuted"):
        assumption = d.con(f"con:filled-by-lot-{word}", taken_as_given=word != "open")
        tested(d, f"assuming-{word}", block(True))
        d.link("DEPENDS_ON", f"ver:shelves-assuming-{word}", assumption)
    d.given("req:the-lots-were-not-fair", statement_kind="objection")
    d.link("CONTRADICTS", "req:the-lots-were-not-fair", "con:filled-by-lot-refuted", alignment="opposing")
    d.req("req:perhaps-not-by-lot", statement_kind="objection")
    d.against("req:perhaps-not-by-lot", "con:filled-by-lot-open")
    d.given("req:both-shelves-are-alike")
    d.step("inf:alike", d.req("req:shelves-do-not-matter"), "req:both-shelves-are-alike")
    d.against("ver:shelves-rejecting", "req:shelves-do-not-matter")
    d.step("inf:above", d.req("req:build-more-upper-shelves"), "req:the-upper-shelf-is-better-rejecting")


@made("a significance level spent within its limit and past it", "criteria changed after the data",
      "a test whose criteria were locked when its data came")
def significance_levels(d):
    level = d.con("con:the-level", limit=0.05, direction="maximum", quantity="alpha", composition="each")
    family = d.con("con:the-family", limit=0.05, direction="maximum", quantity="alpha", composition="sum")
    tested(d, "within", block(True, alpha_node=level))
    d.link("CONSTRAINS", level, "ver:shelves-within", contribution=0.05, basis="evidence")
    tested(d, "past", block(True, alpha="0.1", alpha_node=level))
    d.link("CONSTRAINS", level, "ver:shelves-past", contribution=0.05, basis="evidence")
    for word in ("first", "second"):
        tested(d, word, block(True, alpha="0.04", alpha_node=family))
        d.link("CONSTRAINS", family, f"ver:shelves-{word}", contribution=0.04, basis="evidence")


@made("a test's criteria changed after its data: its own, a limit, a statement, one that is gone, one never locked",
      "a change of a criterion dated before the data, after them, at an epoch and not at all")
def criteria_after_the_data(d):
    level = d.con("con:the-level", limit=0.05, direction="maximum", quantity="alpha", composition="each")
    question = d.req("req:which-shelf-is-better", statement="The upper shelf is better by a week.")
    d.dec("dec:one-side-only", decision="Look at one side only.")
    d.node("DesignEpoch", "epoch:autumn", name="Autumn", sequence=1)
    record = {"test": "sign_test", "alternative": "two_sided", "alpha": "0.05", "variance": None,
              "h0": "the two shelves keep apples equally long", "h1": "the upper shelf keeps them longer"}
    said = (
        (level, "Constraint", "limit", "0.01"),
        (question, "Requirement", "statement", "The upper shelf is better by a day."),
        ("req:a-question-dropped", "Requirement", "statement", "The lower shelf is dry."),
    )
    nodes = [dict(zip(("id", "type", "field", "value"), one)) for one in said]
    for word, day in (("dated", "2026-03-10"), ("undated", None)):
        lock = {"attached_at": day, "record": record, "nodes": nodes}
        tested(d, word, block(True, alpha_node=level), criteria_at_data=json.dumps(lock, sort_keys=True))
        d.link("CONSTRAINS", level, f"ver:shelves-{word}", contribution=0.05, basis="evidence")
        d.link("VERIFIES", f"ver:shelves-{word}", question)
        d.link("GOVERNED_BY", f"ver:shelves-{word}", "dec:one-side-only")
    kept = dict(record, alternative="greater")
    lock = {"attached_at": "2026-03-10", "record": kept, "nodes": []}
    tested(d, "unlocked", block(True, alpha_node=level), criteria_at_data=json.dumps(lock, sort_keys=True))
    for name, day in (("before", "2026-03-01"), ("after", "2026-04-01"), ("some-time", None)):
        d.node("ChangeEvent", f"ce:{name}", name=f"The level moved, {name}", change_type="constraint_change",
               detected_at=day)
        d.link("CHANGED", f"ce:{name}", level, action="modified")
    d.link("AT_EPOCH", "ce:after", "epoch:autumn")


@made("a computed check with a kept record that says pass, fail, partial or nothing, a drifted one, and none",
      "a check whose location names its record")
def computed_checks(d):
    pinned = {"checksum": "sha256:" + "2" * 64}
    for word, outcome, record in (("pass", "pass", pinned), ("fail", "fail", pinned), ("partial", "partial", pinned),
                                  ("silent", None, pinned), ("unpinned", "pass", {}), ("drifted", "pass", pinned),
                                  ("bare", None, None)):
        d.ver(f"ver:sum-{word}", computed=True)
        if record is not None:
            d.art(f"art:sum-{word}", artifact_type="test_result", location=f"calc/sum-{word}.calc.json", **record)
            said = {"outcome": outcome} if outcome else {}
            d.link("PRODUCES", f"ver:sum-{word}", f"art:sum-{word}", **said)
        d.step(f"inf:sum-{word}", d.req(f"req:the-count-is-right-{word}"), f"ver:sum-{word}")
    d.node("DriftEvent", "drift:sum", name="The sum's record changed", drift_type="checksum_change", resolved=False)
    d.link("DEPENDS_ON", "drift:sum", "art:sum-drifted")
    d.ver("ver:sum-found", computed=True, findings="Forty crates.")
    d.art("art:sum-found", artifact_type="test_result", location="calc/found.calc.json", **pinned)
    d.link("DOCUMENTS", "art:sum-found", "ver:sum-found")
    d.step("inf:sum-found", d.req("req:the-count-is-forty"), "ver:sum-found")
    d.ver("ver:sum-at-a-place", location="calc/found.calc.json")
    d.step("inf:sum-at-a-place", d.req("req:the-count-is-kept"), "ver:sum-at-a-place")
    d.ver("ver:sum-elsewhere", location="calc/elsewhere.calc.json")
    d.step("inf:sum-elsewhere", d.req("req:the-count-is-elsewhere"), "ver:sum-elsewhere")


@made("the conditions a check was run against: one that holds, conditional, refuted, contested and unsupported",
      "a stale check as a premise")
def conditions_of_a_check(d):
    d.given("req:the-heating-is-off")
    d.req("req:suppose-no-visitors", statement_kind="hypothesis")
    d.ver("ver:a-visitor-came")
    conditions = {"held": "req:the-heating-is-off", "conditional": None, "refuted": "req:the-heating-is-off",
                  "contested": "req:the-heating-is-off", "unsupported": "req:nobody-knows"}
    d.req("req:nobody-knows")
    for word, premise in conditions.items():
        condition = d.con(f"con:the-door-stays-shut-{word}")
        if premise:
            d.step(f"inf:shut-{word}", condition, premise)
        else:
            d.step(f"inf:shut-{word}", condition, "req:the-heating-is-off", assumed=["req:suppose-no-visitors"])
        d.ver(f"ver:cold-night-{word}", last_run_at="2026-02-01")
        d.link("CONSTRAINS", condition, f"ver:cold-night-{word}")
        d.step(f"inf:cold-{word}", d.req(f"req:the-store-stays-cold-{word}"), f"ver:cold-night-{word}")
    d.against("ver:a-visitor-came", "con:the-door-stays-shut-refuted")
    d.req("req:perhaps-it-blew-open", statement_kind="objection")
    d.against("req:perhaps-it-blew-open", "con:the-door-stays-shut-contested")
    d.ver("ver:two-conditions", "failing")
    d.link("CONSTRAINS", "con:the-door-stays-shut-held", "ver:two-conditions")
    d.link("CONSTRAINS", "con:the-door-stays-shut-refuted", "ver:two-conditions")


# --- findings over time -----------------------------------------------------------------------------------------------


@made("a finding measured, forecast, unstated, ended by date, ended at an epoch and invalidated")
def findings(d):
    d.given("req:the-store-is-in-use")
    about = "req:the-store-is-in-use"
    d.node("DesignEpoch", "epoch:summer", name="Summer", sequence=1)
    d.fact("tf:cold-measured", about, basis="measured", valid_from="2026-01-10")
    d.fact("tf:cold-forecast", about, basis="forecast", valid_from="2027-01-10")
    d.fact("tf:cold-unstated", about)
    d.fact("tf:cold-ended", about, basis="measured", valid_from="2026-01-10", valid_to="2026-02-10")
    d.fact("tf:cold-ended-at-an-epoch", about, basis="measured")
    d.link("VALID_TO", "tf:cold-ended-at-an-epoch", "epoch:summer")
    d.fact("tf:cold-invalidated", about, basis="measured")
    d.fact("tf:the-gauge-was-broken", about, basis="measured")
    d.link("INVALIDATES", "tf:the-gauge-was-broken", "tf:cold-invalidated")
    for word in ("measured", "forecast", "unstated", "ended", "ended-at-an-epoch", "invalidated"):
        d.step(f"inf:from-{word}", d.req(f"req:the-apples-kept-{word}", status="met"), f"tf:cold-{word}")
    d.against("tf:cold-forecast", "req:the-apples-kept-measured")
    d.against("tf:the-gauge-was-broken", "req:the-apples-kept-unstated")


@made("a claim whose status changed over time", "a step whose status changed over time",
      "a claim and a step withdrawn: each held for a time that ended, and does not hold now")
def status_over_time(d):
    d.given("req:the-press-is-clean")
    claim = d.req("req:the-juice-is-good", statement_kind="theorem")
    d.step("inf:juice", claim, "req:the-press-is-clean")
    d.fact("tf:was-open", claim, fact_type="status", value="open", valid_from="2025-01-01", valid_to="2025-06-01")
    d.fact("tf:was-claimed", claim, fact_type="status", value="claimed", valid_from="2025-06-01",
           valid_to="2026-01-01", source="the parish letter")
    d.fact("tf:is-settled", claim, fact_type="status", value="settled", valid_from="2026-01-01")
    d.fact("tf:the-step-was-doubted", "inf:juice", fact_type="status", value="doubted", valid_from="2025-07-01",
           valid_to="2025-08-01")
    d.step("inf:cider", d.req("req:the-cider-is-good"), claim)
    d.given("req:the-casks-are-old")
    for word, against in (("disputed", "req:the-vinegar-is-good-disputed"), ("undercut", "inf:vinegar-undercut"),
                          ("fallen", None)):
        lapsed = d.req(f"req:the-vinegar-is-good-{word}", statement_kind="theorem")
        premise = "req:the-casks-are-old" if against else d.req("req:the-casks-were-sound")
        d.step(f"inf:vinegar-{word}", lapsed, premise)
        for about in (lapsed, f"inf:vinegar-{word}"):
            d.fact(f"tf:{about.split(':')[1]}-was-settled", about, fact_type="status", value="settled",
                   valid_from="2025-02-01", valid_to="2025-09-01")
        if against:
            d.req(f"req:it-tastes-of-wood-{word}", statement_kind="objection")
            d.against(f"req:it-tastes-of-wood-{word}", against)


# --- objections -------------------------------------------------------------------------------------------------------


@made("an objection that refutes, stands, is answered, and is conceded with and without what it moves to",
      "a step above a refuted claim")
def objections(d):
    d.given("req:the-field-is-ours")
    d.ver("ver:a-survey")
    for word in ("refuted", "standing", "answered", "conceded", "moved", "answered-in-doubt"):
        claim = d.req(f"req:the-hedge-is-ours-{word}")
        d.step(f"inf:ours-{word}", claim, "req:the-field-is-ours")
        d.step(f"inf:above-{word}", d.req(f"req:we-may-cut-the-hedge-{word}"), claim)
    d.against("ver:a-survey", "req:the-hedge-is-ours-refuted")
    for word in ("standing", "answered", "conceded", "moved", "answered-in-doubt"):
        d.req(f"req:the-neighbour-says-no-{word}", statement_kind="objection")
        d.against(f"req:the-neighbour-says-no-{word}", f"req:the-hedge-is-ours-{word}")
    d.given("req:the-deed-says-so", statement_kind="reply")
    d.against("req:the-deed-says-so", "req:the-neighbour-says-no-answered")
    d.req("req:the-deed-may-say-so", statement_kind="reply")
    d.against("req:the-deed-may-say-so", "req:the-neighbour-says-no-answered-in-doubt")
    d.given("req:we-grant-it", statement_kind="reply")
    d.against("req:we-grant-it", "req:the-neighbour-says-no-conceded", "conceding")
    d.req("req:half-the-hedge-is-ours", statement_kind="proposition")
    d.step("inf:half", "req:half-the-hedge-is-ours", "req:the-field-is-ours")
    d.against("req:we-grant-it", "req:the-neighbour-says-no-moved", "conceding",
              moves_to="req:half-the-hedge-is-ours")


@made("an objection taken as given with no source and with one", "an objection resting on evidence",
      "an objection a step establishes", "a supporting contradiction", "an objection aimed at nothing")
def grounds_of_objections(d):
    d.given("req:the-well-is-deep")
    for word in ("bare", "sourced", "by-evidence", "by-a-step", "supported", "by-a-plain-claim", "by-a-decision"):
        d.step(f"inf:water-{word}", d.req(f"req:there-is-water-{word}"), "req:the-well-is-deep")
    d.given("req:it-ran-dry-bare", "req:it-ran-dry-sourced", statement_kind="objection")
    d.art("art:the-well-book", artifact_type="document", location="books/well.pdf", checksum="sha256:" + "3" * 64)
    d.link("DOCUMENTS", "art:the-well-book", "req:it-ran-dry-sourced")
    d.req("req:the-bucket-came-up-empty", statement_kind="evidence", source_reliability="A",
          information_credibility="1")
    d.link("DOCUMENTS", "art:the-well-book", "req:the-bucket-came-up-empty")
    d.req("req:it-ran-dry-by-a-step", statement_kind="objection")
    d.given("req:the-stream-is-dry")
    d.step("inf:dry", "req:it-ran-dry-by-a-step", "req:the-stream-is-dry")
    d.against("req:it-ran-dry-bare", "req:there-is-water-bare")
    d.against("req:it-ran-dry-sourced", "req:there-is-water-sourced")
    d.against("req:the-bucket-came-up-empty", "req:there-is-water-by-evidence")
    d.against("req:it-ran-dry-by-a-step", "req:there-is-water-by-a-step")
    d.given("req:the-reeds-grow")
    d.link("CONTRADICTS", "req:the-reeds-grow", "req:there-is-water-supported", alignment="supporting")
    d.given("req:the-ground-is-chalk")
    d.against("req:the-ground-is-chalk", "req:there-is-water-by-a-plain-claim")
    d.dec("dec:the-well-is-closed")
    d.against("dec:the-well-is-closed", "req:there-is-water-by-a-decision")
    d.req("req:wells-are-old", statement_kind="objection")
    d.req("req:that-is-no-matter", statement_kind="reply")


@made("an objection that holds only under a supposition", "an objection resting on a refuted supposition")
def objections_under_a_supposition(d):
    d.given("req:the-barn-is-empty")
    d.req("req:suppose-mice", statement_kind="hypothesis")
    d.req("req:suppose-dragons", statement_kind="hypothesis")
    d.ver("ver:no-dragon-was-seen")
    d.against("ver:no-dragon-was-seen", "req:suppose-dragons")
    for word in ("mice", "dragons"):
        claim = d.req(f"req:grain-is-safe-from-{word}")
        d.step(f"inf:safe-from-{word}", claim, "req:the-barn-is-empty")
        d.req(f"req:the-grain-is-eaten-by-{word}", statement_kind="objection")
        d.step(f"inf:eaten-by-{word}", f"req:the-grain-is-eaten-by-{word}", "req:the-barn-is-empty",
               assumed=[f"req:suppose-{word}"])
        d.against(f"req:the-grain-is-eaten-by-{word}", claim)
        d.step(f"inf:above-{word}", d.req(f"req:store-the-grain-despite-{word}"), claim)
    d.req("req:the-barn-is-warm-if-mice")
    d.step("inf:warm-if-mice", "req:the-barn-is-warm-if-mice", "req:the-barn-is-empty", assumed=["req:suppose-mice"])
    d.against("req:the-grain-is-eaten-by-mice", "req:the-barn-is-warm-if-mice")


@made("an objection to a step that defeats it, contests it, is answered and is conceded",
      "a claim with a defeated step and another that holds")
def objections_to_a_step(d):
    d.given("req:bees-came")
    d.ver("ver:a-count-of-bees")
    for word in ("defeated", "contested", "answered", "conceded"):
        d.step(f"inf:fruit-{word}", d.req(f"req:there-will-be-fruit-{word}"), "req:bees-came")
        d.step(f"inf:above-{word}", d.req(f"req:order-crates-{word}"), f"req:there-will-be-fruit-{word}")
    d.against("ver:a-count-of-bees", "inf:fruit-defeated")
    for word in ("contested", "answered", "conceded"):
        d.req(f"req:bees-are-not-enough-{word}", statement_kind="objection")
        d.against(f"req:bees-are-not-enough-{word}", f"inf:fruit-{word}")
    d.given("req:there-was-no-frost", statement_kind="reply")
    d.against("req:there-was-no-frost", "req:bees-are-not-enough-answered")
    d.given("req:true-enough", statement_kind="reply")
    d.against("req:true-enough", "req:bees-are-not-enough-conceded", "conceding")
    d.step("inf:fruit-another-way", "req:there-will-be-fruit-defeated", "req:there-was-no-frost")


@made("two claims that object to each other", "a circle of three objections", "a chain of objections and answers",
      "an objection to itself held by its own reply")
def circles_of_objections(d):
    for one, other in (("a-round-plot", "a-square-plot"), ("a-square-plot", "a-round-plot"),
                       ("apples-first", "pears-first"), ("pears-first", "plums-first"),
                       ("plums-first", "apples-first")):
        d.against(f"req:{one}", f"req:{other}")
    for word in ("a-round-plot", "a-square-plot", "apples-first", "pears-first", "plums-first"):
        d.given(f"req:{word}")
        d.step(f"inf:from-{word}", d.req(f"req:dig-for-{word}"), f"req:{word}")
    d.given("req:the-gate-is-wide")
    d.step("inf:gate", d.req("req:the-cart-fits"), "req:the-gate-is-wide")
    last = "req:the-cart-fits"
    for word in ("req:the-cart-is-wider", "req:that-cart-is-sold", "req:it-was-bought-back"):
        d.req(word, statement_kind="objection")
        d.against(word, last)
        last = word
    d.ver("ver:the-bill-of-sale")
    d.against("ver:the-bill-of-sale", last)


@made("an unargued conflict between two claims in a line of reasoning", "several objections to one claim")
def several_objections(d):
    d.given("req:the-tower-is-tall")
    claim = d.req("req:the-tower-can-be-seen")
    d.step("inf:seen", claim, "req:the-tower-is-tall")
    for word in ("fog", "trees", "night"):
        d.req(f"req:there-is-{word}", statement_kind="objection")
        d.link("CONTRADICTS", f"req:there-is-{word}", claim, alignment="opposing")
    d.given("req:the-trees-were-cut", statement_kind="reply")
    d.against("req:the-trees-were-cut", "req:there-is-trees")
    d.link("CONTRADICTS", "req:there-is-fog", "req:there-is-night")


# --- rulings and contested decisions ----------------------------------------------------------------------------------


@made("an owner's ruling on a result: in force, proposed, unsigned, and after its model is taken away",
      "a hypothesis refuted by a ruling through its prediction")
def rulings(d):
    d.person("who:ann")
    d.given("req:the-gauge-is-true")
    for word, status, signed in (("in-force", "accepted", True), ("proposed", "proposed", True),
                                 ("unsigned", "accepted", False)):
        guess = d.req(f"req:suppose-the-stone-cools-{word}", statement_kind="hypothesis")
        claim = d.req(f"req:the-night-is-colder-{word}")
        d.step(f"inf:predict-{word}", claim, "req:the-gauge-is-true", assumed=[guess])
        d.step(f"inf:whole-{word}", d.req(f"req:if-stone-cools-the-night-is-colder-{word}"),
               f"req:the-night-is-colder-{word}", discharges=[guess])
        seen = d.req(f"req:the-night-was-warm-{word}", statement_kind="evidence", source_reliability="A",
                     information_credibility="1")
        d.against(seen, f"req:the-night-is-colder-{word}")
        ruling = d.dec(f"dec:the-warm-night-counts-{word}", status)
        d.link("CONTRADICTS", ruling, seen, alignment="conceding")
        if signed:
            d.signed(ruling, "who:ann")


@made("a ruling that holds on a model, and one whose model is refuted")
def rulings_given_a_model(d):
    d.person("who:ann")
    d.ver("ver:walls-do-leak")
    for word in ("kept", "taken-away"):
        model = d.req(f"req:no-heat-leaks-{word}")
        d.given(f"req:the-stove-was-lit-{word}")
        claim = d.req(f"req:the-room-warms-{word}")
        d.step(f"inf:warms-{word}", claim, f"req:the-stove-was-lit-{word}", assumed=[model], held={model: "model"})
        seen = d.req(f"req:the-room-stayed-cold-{word}", statement_kind="evidence")
        d.against(seen, claim)
        ruling = d.dec(f"dec:the-cold-room-counts-{word}")
        d.link("CONTRADICTS", ruling, seen, alignment="conceding")
        d.signed(ruling, "who:ann")
        d.step(f"inf:above-{word}", d.req(f"req:the-stove-is-enough-{word}"), claim)
    d.against("ver:walls-do-leak", "req:no-heat-leaks-taken-away")


@made("a contested decision with two readings, one held and one rival", "a claim resting on a contested decision",
      "two steps to one claim in dispute", "a claim that says what it is silent on")
def contested_decisions(d):
    d.dec("dec:who-owns-the-lane", "contested")
    d.given("req:we-mend-it", "req:they-walk-it")
    for word, premise, ruling in (("ours", "req:we-mend-it", "held"), ("theirs", "req:they-walk-it", None)):
        claim = d.req(f"req:the-lane-is-{word}")
        d.step(f"inf:lane-{word}", claim, premise)
        d.link("GOVERNED_BY", claim, "dec:who-owns-the-lane", **({"ruling": ruling} if ruling else {}))
    d.against("req:the-lane-is-ours", "req:the-lane-is-theirs")
    d.step("inf:gate-the-lane", d.dec("dec:gate-the-lane"), "dec:who-owns-the-lane")
    d.step("inf:toll", d.req("req:we-may-take-a-toll"), "req:the-lane-is-ours")
    d.dec("dec:which-tree-first", "contested")
    d.step("inf:which-tree", "dec:which-tree-first", "req:we-mend-it")
    d.dec("dec:how-it-is-shown", "contested")
    shown = d.req("req:the-lane-is-old", silent_on=["who first walked it", "how wide it was"])
    for word, premise, ruling in (("by-use", "req:they-walk-it", {"ruling": "held"}),
                                  ("by-care", "req:we-mend-it", {})):
        d.step(f"inf:old-{word}", shown, premise, warrant=f"It is shown {word.replace('-', ' ')}.")
        d.link("GOVERNED_BY", f"inf:old-{word}", "dec:how-it-is-shown", **ruling)


# --- contradiction, equivalence, and what was let go ------------------------------------------------------------------


@made("a contradiction derived from what is given: the foundations are inconsistent",
      "falsum stated and concluded by nothing", "falsum derived from an unknown premise")
def falsum(d):
    d.given("req:the-barrel-is-full", "req:the-barrel-is-empty")
    d.step("inf:both", d.req("req:absurd", statement_kind="falsum"), "req:the-barrel-is-full",
           "req:the-barrel-is-empty")
    d.step("inf:anything", d.req("req:the-moon-is-cheese"), "req:absurd")
    d.req("req:absurd-alone", statement_kind="falsum")
    d.step("inf:from-absurd-alone", d.req("req:the-sun-is-bread"), "req:absurd-alone")
    d.req("req:the-barrel-leaks")
    d.step("inf:perhaps", d.req("req:absurd-perhaps", statement_kind="falsum"), "req:the-barrel-leaks")
    d.con("con:absurd-limit", statement_kind="falsum")
    d.step("inf:limit", "con:absurd-limit", "req:the-barrel-is-full")


@made("statements proven equivalent: asserted, holding, conditional, refuted and unsupported",
      "a step from a premise equivalent to its conclusion", "two statements of one formula")
def equivalents(d):
    d.given("req:the-tank-is-level")
    d.req("req:suppose-calm-water", statement_kind="hypothesis")
    d.req("req:nobody-measured")
    d.ver("ver:a-counterexample")
    for word in ("asserted", "held", "conditional", "refuted", "unsupported"):
        one, other = d.req(f"req:the-tank-is-full-{word}"), d.req(f"req:the-float-is-up-{word}")
        by = {}
        if word != "asserted":
            proof = d.req(f"req:full-means-up-{word}", statement_kind="theorem")
            premise = "req:nobody-measured" if word == "unsupported" else "req:the-tank-is-level"
            supposed = ["req:suppose-calm-water"] if word == "conditional" else []
            d.step(f"inf:means-{word}", proof, premise, assumed=supposed)
            by = {"by": proof}
        d.link("EQUIVALENT_TO", one, other, **by)
        d.step(f"inf:full-{word}", one, "req:the-tank-is-level")
        d.step(f"inf:above-{word}", d.req(f"req:the-pump-may-stop-{word}"), other)
    d.against("ver:a-counterexample", "req:full-means-up-refuted")
    for word in ("held", "asserted"):
        d.step(f"inf:round-{word}", f"req:the-float-is-up-{word}", f"req:the-tank-is-full-{word}")
    d.req("req:x-is-over-two")
    d.req("req:two-is-under-x", same_formula_as="req:x-is-over-two")
    d.step("inf:same-formula", "req:two-is-under-x", "req:x-is-over-two")


@made("a statement claimed by a named party", "a step claimed by one", "a claim refuted, and one established")
def claims_by_a_named_party(d):
    d.req("req:the-old-method-works", statement_kind="theorem", claimed_by="the Fenwick guild")
    d.step("inf:use-it", d.req("req:we-may-use-the-old-method"), "req:the-old-method-works")
    d.given("req:the-guild-has-notes")
    d.req("req:the-guild-argues-well", claimed_by="the Fenwick guild")
    d.step("inf:guild", d.req("req:the-press-can-be-smaller", statement_kind="conjecture"), "req:the-guild-has-notes",
           "req:the-guild-argues-well", claimed_by="the Fenwick guild")
    d.req("req:the-press-can-be-silent", statement_kind="conjecture", claimed_by="the Fenwick guild")
    d.ver("ver:it-creaks")
    d.against("ver:it-creaks", "req:the-press-can-be-silent")
    d.req("req:the-press-can-be-clean", statement_kind="theorem", claimed_by="the Fenwick guild")
    d.step("inf:clean", "req:the-press-can-be-clean", "req:the-guild-has-notes")
    d.con("con:the-press-weighs-little", claimed_by="the Fenwick guild")
    d.step("inf:light", d.req("req:one-person-can-lift-it"), "con:the-press-weighs-little")


@made("a statement replaced by another", "a step withdrawn by an accepted decision and by a proposed one",
      "a claim resting on a withdrawn step", "a premise dropped or superseded")
def withdrawn_and_replaced(d):
    d.given("req:the-first-measure", "req:the-second-measure")
    d.link("OBSOLETES", "req:the-second-measure", "req:the-first-measure")
    d.step("inf:old", d.req("req:the-wall-is-ten-feet"), "req:the-first-measure")
    d.step("inf:new", d.req("req:the-wall-is-nine-feet"), "req:the-second-measure")
    d.req("req:the-first-claim", statement_kind="theorem")
    d.step("inf:first-claim", "req:the-first-claim", "req:the-second-measure")
    d.req("req:the-second-claim", statement_kind="theorem")
    d.link("OBSOLETES", "req:the-second-claim", "req:the-first-claim")
    for word, status in (("withdrawn", "accepted"), ("perhaps-withdrawn", "proposed")):
        d.step(f"inf:{word}", d.req(f"req:the-ladder-reaches-{word}"), "req:the-second-measure")
        d.dec(f"dec:let-go-{word}", status)
        d.link("OBSOLETES", f"dec:let-go-{word}", f"inf:{word}")
        d.step(f"inf:above-{word}", d.req(f"req:the-roof-can-be-mended-{word}"), f"req:the-ladder-reaches-{word}")
    d.given("req:the-old-ladder")
    d.dec("dec:the-old-ladder-is-gone")
    d.link("OBSOLETES", "dec:the-old-ladder-is-gone", "req:the-old-ladder")
    d.step("inf:old-ladder", d.req("req:the-loft-can-be-reached"), "req:the-old-ladder")
    d.req("req:a-dropped-wish", status="dropped")
    d.step("inf:dropped", d.req("req:the-loft-is-painted"), "req:a-dropped-wish")
    d.dec("dec:paint-it-red", "superseded")
    d.dec("dec:paint-it-blue")
    d.link("OBSOLETES", "dec:paint-it-blue", "dec:paint-it-red")
    d.step("inf:red", d.req("req:the-loft-is-red"), "dec:paint-it-red")
    d.step("inf:withdrawn-conclusion", "dec:paint-it-blue", "req:a-dropped-wish")


@made("a status held in the design's own changes, beside a step's reading", "a claim's status past its support")
def statuses_and_support(d):
    d.req("req:nobody-looked")
    d.ver("ver:it-is-broken", "failing")
    for status in ("proposed", "accepted", "deferred", "met", "dropped"):
        d.step(f"inf:unknown-{status}", d.req(f"req:it-stands-{status}", status=status), "req:nobody-looked")
        d.step(f"inf:failing-{status}", d.req(f"req:it-falls-{status}", status=status), "ver:it-is-broken")
    for status in ("proposed", "accepted", "rejected", "superseded", "deferred"):
        d.step(f"inf:choice-{status}", d.dec(f"dec:chosen-{status}", status), "ver:it-is-broken")
    d.step("inf:check", d.ver("ver:concluded-check"), "ver:it-is-broken")
    d.step("inf:limit", d.con("con:concluded-limit"), "ver:it-is-broken")
    d.step("inf:part", d.cap("cap:concluded-part", status="realized"), "ver:it-is-broken")


@made("a design that holds no line of reasoning")
def no_reasoning(d):
    d.req("req:a-warm-coat", status="accepted")
    d.built("cap:keep-warm")
    d.link("SATISFIES", "cap:keep-warm", "req:a-warm-coat")


# --- size and shape ---------------------------------------------------------------------------------------------------


@made("a chain longer than the 64 steps the evaluation goes down",
      seeds=["req:link-000", "req:link-006", "req:link-035", "req:link-069"])
def a_chain_past_the_depth(d):
    d.given("req:link-000", statement="The first link holds.")
    for place in range(1, 71):
        claim = d.req(f"req:link-{place:03}", statement=f"Link {place} holds.")
        d.step(f"inf:link-{place:03}", claim, f"req:link-{place - 1:03}")


@made("more lines under any and k_of_n than are listed")
def many_lines(d):
    names = []
    for place in range(12):
        supposed = d.req(f"req:suppose-day-{place:02}", statement_kind="hypothesis")
        names.append(d.req(f"req:good-on-day-{place:02}"))
        d.step(f"inf:day-{place:02}", names[-1], assumed=[supposed])
    d.step("inf:six-days", d.req("req:six-days-are-good"), *names, rule="k_of_n", k=6)
    d.step("inf:one-day", d.req("req:one-day-is-good"), *names, rule="any")
    d.step("inf:two-days", d.req("req:two-days-are-good"), *names, rule="k_of_n", k=2)
    d.step("inf:above", d.req("req:the-week-is-good"), "req:two-days-are-good", "req:one-day-is-good")


@made("more debts of each kind than a list names", seeds=["req:row-00", "req:book-00", "req:tree-00"])
def long_lists_of_debt(d):
    for place in range(22):
        d.req(f"req:row-{place:02}")
        d.step(f"inf:row-{place:02}", d.req(f"req:row-{place:02}-is-picked", status="met"), f"req:row-{place:02}")
    for place in range(21):
        cited = d.req(f"req:book-{place:02}", statement_kind="theorem", taken_as_given=True)
        d.given(f"req:tree-{place:02}")
        d.step(f"inf:tree-{place:02}", d.req(f"req:tree-{place:02}-bears"), f"req:tree-{place:02}")
        d.step(f"inf:book-{place:02}", d.req(f"req:book-{place:02}-applies"), cited)


@made("a conclusion made of its premises as parts: a conjunction and a biconditional", "a premise used twice",
      "what a step establishes")
def parts_of_a_conclusion(d):
    d.given("req:the-left-post-stands", "req:it-rises-when-warm", "req:it-is-warm-when-risen")
    d.req("req:the-right-post-stands")
    d.ver("ver:the-post-fell")
    d.step("inf:both-posts", d.req("req:both-posts-stand"), "req:the-left-post-stands", "req:the-right-post-stands",
           conclusion_form="conjunction", establishes="derivability")
    d.step("inf:exactly-when", d.req("req:it-rises-exactly-when-warm"), "req:it-rises-when-warm",
           "req:it-is-warm-when-risen", conclusion_form="biconditional", establishes="entailment")
    d.req("req:three-posts-stand")
    d.given("req:the-middle-post-stands")
    d.against("ver:the-post-fell", "req:the-middle-post-stands")
    d.step("inf:three-posts", "req:three-posts-stand", "req:the-left-post-stands", "req:the-middle-post-stands",
           conclusion_form="conjunction")
    d.req("req:it-twice")
    d.node("Inference", "inf:twice", rule="all")
    d.link("PREMISE_OF", "req:the-left-post-stands", "inf:twice", uses=2)
    d.link("CONCLUDES", "inf:twice", "req:it-twice")


# --- what the rest of a design lends to a step ------------------------------------------------------------------------


@made("a constraint as a premise: a budget within, exceeded and not complete, a setpoint, and one violated")
def budgets(d):
    d.component("cmp:cart")
    d.component("cmp:barrow")
    for word, limit, parts in (("within", 100, (40, 50)), ("exceeded", 100, (60, 70)),
                               ("incomplete", 100, (60, None)), ("empty", 100, ())):
        budget = d.con(f"con:weight-{word}", limit=limit, unit="kg", quantity=f"weight {word}", direction="maximum",
                       category="budget")
        for part, amount in zip(("cmp:cart", "cmp:barrow"), parts):
            d.link("CONSTRAINS", budget, part, **({"contribution": amount, "unit": "kg"} if amount else {}))
        d.step(f"inf:weight-{word}", d.req(f"req:the-bridge-bears-it-{word}"), budget)
    d.con("con:held-at-four", limit=4, unit="C", quantity="temperature", direction="setpoint")
    d.step("inf:held-at-four", d.req("req:it-is-four-degrees"), "con:held-at-four")
    d.con("con:no-smoking")
    d.link("VIOLATES", "cmp:cart", "con:no-smoking")
    d.step("inf:no-smoking", d.req("req:the-air-is-clean"), "con:no-smoking")
    d.con("con:no-shouting", taken_as_given=True)
    d.step("inf:no-shouting", d.req("req:the-bees-are-calm"), "con:no-shouting")


@made("a requirement delivered in full, in part, as planned, through a split and through a step",
      "a requirement whose check fails, and one never checked")
def delivery(d):
    d.built("cap:chill")
    d.built("cap:dry", "failing")
    d.built("cap:stack", None)
    for word, part, coverage in (("full", "cap:chill", "full"), ("unsaid", "cap:chill", None),
                                 ("part", "cap:chill", "partial"), ("planned", "cap:chill", "planned"),
                                 ("failing", "cap:dry", "full"), ("unchecked", "cap:stack", "full")):
        need = d.req(f"req:cold-{word}", status="accepted")
        d.link("SATISFIES", part, need, **({"coverage": coverage} if coverage else {}))
    needs = {"split-delivered": ("full", "unsaid"), "split-open": ("full", "failing")}
    for word, children in needs.items():
        d.req(f"req:cold-{word}", status="accepted")
        for child in children:
            d.link("DECOMPOSES", f"req:cold-{word}", f"req:cold-{child}")
    d.step("inf:cold-by-any", d.req("req:cold-by-any", status="accepted"), "req:cold-full", "req:cold-failing",
           rule="any")
    d.step("inf:cold-by-all", d.req("req:cold-by-all", status="accepted"), "req:cold-full", "req:cold-failing")
    d.step("inf:cold-twice", d.req("req:cold-twice", status="accepted"), "req:cold-failing")
    d.link("SATISFIES", "cap:chill", "req:cold-twice")
    d.req("req:cold-round", status="accepted")
    d.link("DECOMPOSES", "req:cold-round", "req:cold-by-any")
    for word in ("full", "unsaid", "part", "planned", "failing", "unchecked", "split-delivered", "split-open",
                 "by-any", "by-all", "twice", "round"):
        d.step(f"inf:rests-on-{word}", d.req(f"req:it-keeps-{word}"), f"req:cold-{word}")


@made("a circle of delivery: requirements split into each other")
def a_circle_of_delivery(d):
    d.req("req:the-whole", status="accepted")
    d.req("req:the-half", status="accepted")
    d.link("DECOMPOSES", "req:the-whole", "req:the-half")
    d.link("DECOMPOSES", "req:the-half", "req:the-whole")
    d.step("inf:whole", d.req("req:it-is-all-there"), "req:the-whole")
    d.built("cap:mend")
    d.req("req:mended", status="accepted")
    d.link("SATISFIES", "cap:mend", "req:mended")
    d.step("inf:by-a-part-of-itself", "req:the-half", "req:mended")


@made("a circle of steps closed through a decision and what it governs",
      "a circle closed through conditions of a check")
def circles_through_other_links(d):
    for one, other in (("walls", "roof"), ("roof", "walls")):
        d.dec(f"dec:build-{one}")
        d.req(f"req:{one}-are-wanted", status="accepted")
        d.link("GOVERNED_BY", f"req:{one}-are-wanted", f"dec:build-{other}")
    d.step("inf:walls", "dec:build-walls", "req:walls-are-wanted")
    d.step("inf:roof", "dec:build-roof", "req:roof-are-wanted")
    d.con("con:the-kiln-is-hot")
    d.ver("ver:a-brick-was-fired")
    d.link("CONSTRAINS", "con:the-kiln-is-hot", "ver:a-brick-was-fired")
    d.step("inf:kiln", "con:the-kiln-is-hot", "ver:a-brick-was-fired")


@made("a requirement's reason to exist: standing, on acceptance alone, not settled, lost, parked",
      "the reasons to exist and the checks a change costs")
def reasons_to_exist(d):
    d.given("req:rain-is-coming")
    d.req("req:the-forecast-is-right")
    d.ver("ver:the-sky-is-clear")
    d.ver("ver:no-rain-fell", "failing")
    chains = {"chain": ("accepted", "req:rain-is-coming"), "no-chain": ("accepted", None),
              "broken-chain": ("accepted", "req:the-forecast-is-right"),
              "failing-chain": ("accepted", "ver:no-rain-fell"),
              "proposed": ("proposed", None), "rejected": ("rejected", None), "superseded": ("superseded", None),
              "contested": ("contested", "req:rain-is-coming"), "withdrawn": ("accepted", "req:rain-is-coming"),
              "refuted": ("accepted", "req:rain-is-coming"), "refuted-proposal": ("proposed", "req:rain-is-coming")}
    for word, (status, premise) in chains.items():
        decision = d.dec(f"dec:cover-the-hay-{word}", status)
        if premise:
            d.step(f"inf:cover-{word}", decision, premise)
        d.req(f"req:a-tarpaulin-{word}", status="accepted")
        d.link("GOVERNED_BY", f"req:a-tarpaulin-{word}", decision)
    d.against("ver:the-sky-is-clear", "dec:cover-the-hay-refuted")
    d.against("ver:the-sky-is-clear", "dec:cover-the-hay-refuted-proposal")
    d.dec("dec:leave-the-hay")
    d.link("OBSOLETES", "dec:leave-the-hay", "dec:cover-the-hay-withdrawn")
    d.req("req:a-tarpaulin-parked", status="deferred")
    d.link("GOVERNED_BY", "req:a-tarpaulin-parked", "dec:leave-the-hay", ruling="parks")
    d.req("req:a-tarpaulin-two-reasons", status="accepted")
    d.link("GOVERNED_BY", "req:a-tarpaulin-two-reasons", "dec:cover-the-hay-chain")
    d.link("GOVERNED_BY", "req:a-tarpaulin-two-reasons", "dec:cover-the-hay-rejected")
    d.req("req:a-tarpaulin-no-reason", status="accepted")


@made("an argument for a SATISFIES or DEPENDS_ON link: missing, circular, argued, argued conditionally or from "
      "evidence, refuted and unsupported")
def arguments_for_links(d):
    d.given("req:thick-walls-keep-cold")
    d.req("req:suppose-a-mild-year", statement_kind="hypothesis")
    d.req("req:nobody-tried")
    d.req("req:it-was-seen", statement_kind="evidence", source_reliability="A", information_credibility="1")
    d.art("art:the-log", artifact_type="data", location="logs/cold.csv", checksum="sha256:" + "4" * 64)
    d.link("DOCUMENTS", "art:the-log", "req:it-was-seen")
    d.ver("ver:the-ice-melted")
    d.component("cmp:the-store")
    d.component("cmp:the-wall")
    grounds = {"argued": "req:thick-walls-keep-cold", "unsupported": "req:nobody-tried",
               "from-evidence": "req:it-was-seen", "refuted": "req:thick-walls-keep-cold"}
    for word in ("argued", "conditional", "unsupported", "from-evidence", "refuted", "circular", "missing", "bare"):
        d.req(f"req:keep-cold-{word}", status="accepted")
        d.cap(f"cap:thick-walls-{word}")
        claim = f"req:walls-do-it-{word}"
        if word == "conditional":
            d.step(f"inf:do-{word}", d.req(claim), "req:thick-walls-keep-cold", assumed=["req:suppose-a-mild-year"])
        elif word == "circular":
            d.step(f"inf:do-{word}", d.req(claim), f"req:keep-cold-{word}")
            d.art("art:the-wall", artifact_type="document", status="realized", location="docs/wall.md")
            d.link("REALIZES", "art:the-wall", f"cap:thick-walls-{word}")
            d.link("VERIFIES", d.ver("ver:the-wall"), f"cap:thick-walls-{word}")
        elif word in grounds:
            d.step(f"inf:do-{word}", d.req(claim), grounds[word])
        by = {} if word == "bare" else {"argued_by": claim}
        d.link("SATISFIES", f"cap:thick-walls-{word}", f"req:keep-cold-{word}", coverage="full", **by)
    d.against("ver:the-ice-melted", "req:walls-do-it-refuted")
    d.link("DEPENDS_ON", "cmp:the-store", "cmp:the-wall", argued_by="req:walls-do-it-argued")


@made("a premise mirrored from another design, and one that design has since replaced",
      "a premise and an objection that are references to another design's records, which cannot be reached")
def premises_from_elsewhere(d):
    d.given("req:the-mill-is-open", mirrored_from="the-mill")
    d.step("inf:mill", d.req("req:the-grain-can-be-ground"), "req:the-mill-is-open")
    d.given("req:the-mill-is-free", mirrored_from="the-mill", superseded_by_surface="2026-04-01")
    d.step("inf:mill-free", d.req("req:the-grain-costs-nothing", status="accepted"), "req:the-mill-is-free")
    d.step("inf:mill-further", d.req("req:bread-costs-nothing"), "req:the-grain-costs-nothing")
    for word in ("open", "closed"):
        d.node("Resource", f"xref:the-mill:req:it-is-{word}", name=f"It is {word}",
               resource_type="design-node-reference", design_graph_id="the-mill", design_node_id=f"req:it-is-{word}",
               design_node_type="Requirement")
    d.step("inf:mill-open", d.req("req:flour-by-friday"), "xref:the-mill:req:it-is-open")
    d.against("xref:the-mill:req:it-is-closed", "req:the-grain-can-be-ground")


@made("what a change costs: conclusions weakened, broken and still supported, objections that return, a ruling lost")
def what_a_change_costs(d):
    d.person("who:ann")
    d.given("req:the-lock-works", "req:the-dog-barks", "req:the-key-is-kept", "req:the-wall-is-high")
    d.step("inf:safe-by-lock", d.req("req:the-store-is-safe"), "req:the-lock-works", "req:the-key-is-kept")
    d.step("inf:safe-by-dog", "req:the-store-is-safe", "req:the-dog-barks")
    d.step("inf:quorum", d.req("req:two-guards-of-three"), "req:the-lock-works", "req:the-dog-barks",
           "req:the-wall-is-high", rule="k_of_n", k=2)
    d.step("inf:any-guard", d.req("req:one-guard-at-least"), "req:the-lock-works", "req:the-dog-barks", rule="any")
    d.step("inf:only-lock", d.dec("dec:sell-the-dog"), "req:the-lock-works")
    d.req("req:the-lock-was-picked", statement_kind="objection")
    d.against("req:the-lock-was-picked", "req:the-store-is-safe")
    d.against("req:the-key-is-kept", "req:the-lock-was-picked")
    d.ver("ver:the-cat-got-in")
    d.against("ver:the-cat-got-in", "req:two-guards-of-three")
    d.against("req:the-wall-is-high", "ver:the-cat-got-in")
    d.ver("ver:a-night-watch")
    d.con("con:the-gate-is-shut")
    d.step("inf:gate", "con:the-gate-is-shut", "req:the-lock-works")
    d.link("CONSTRAINS", "con:the-gate-is-shut", "ver:a-night-watch")
    d.req("req:the-store-is-guarded", status="accepted")
    d.link("GOVERNED_BY", "req:the-store-is-guarded", "dec:sell-the-dog")
    d.step("inf:watch", d.req("req:the-night-was-quiet"), "ver:a-night-watch")
    d.link("EQUIVALENT_TO", "req:two-guards-of-three", "req:one-guard-may-sleep")
    d.req("req:one-guard-may-sleep")
    model = d.req("req:nobody-has-a-ladder")
    claim = d.req("req:nobody-came-in")
    d.step("inf:nobody", claim, "req:the-wall-is-high", assumed=[model], held={model: "model"})
    seen = d.req("req:an-apple-is-missing", statement_kind="evidence")
    d.against(seen, claim)
    d.dec("dec:the-missing-apple-counts")
    d.link("CONTRADICTS", "dec:the-missing-apple-counts", seen, alignment="conceding")
    d.signed("dec:the-missing-apple-counts", "who:ann")
    d.cap("cap:guard")
    d.link("SATISFIES", "cap:guard", "req:the-store-is-guarded", argued_by="req:two-guards-of-three")


@made("a prediction and its result whose times another store recorded", stamps=True)
def times_recorded_elsewhere(d):
    d.given("req:the-lamp-is-on")
    d.step("inf:warm-room", d.req("req:the-room-will-warm"), "req:the-lamp-is-on")
    d.req("req:the-room-warmed", statement_kind="evidence", source_reliability="A", information_credibility="1")
    d.link("CONTRADICTS", "req:the-room-warmed", "req:the-room-will-warm", alignment="supporting")
    for place, node in enumerate(d.nodes):
        for moment in ("server_created_at", "server_changed_at"):
            node["properties"][moment] = f"2026-02-0{place + 1}T09:00:00.000000Z"
        node["properties"]["server_seal"] = "hmac-sha256:" + "0" * 64
