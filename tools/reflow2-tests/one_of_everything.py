"""A made-up design with one of everything a design can hold: a record of each of reflow2 0.105.0's 28 record types and a
link of each of its 71 link types. It is the design of a harbour light, and nobody in it is a person there is.

Each record carries the two times a file made with `stamps` carries, so an answer that shows a time is the same on both
programs, and a time lost on the way is seen.
"""

_RECORDS = {
    "Project": {
        "proj:light": {
            "name": "The harbour light",
            "description": "A made-up light on a made-up pier.",
            "objective": "Boats find the harbour mouth at night.",
            "domain": "harbour",
            "mode": "flexible",
            "status": "active",
            "closure_threshold": 0.5,
            "closure_legs": ["thread", "budgets"],
        }
    },
    "Contributor": {
        "who:mira": {"name": "Mira", "kind": "person", "description": "Keeps the light."},
        "who:helper": {"name": "The helper", "kind": "automated_agent"},
    },
    "Actor": {
        "act:pilot": {"name": "A pilot", "actor_type": "user", "description": "Steers in at night."}
    },
    "Requirement": {
        "req:seen": {
            "name": "The light is seen from the bar",
            "statement": "A pilot on the bar sees the light on a clear night.",
            "status": "accepted",
            "priority": "high",
            "kind": "functional",
            "lineage": "original",
            "aliases": ["visible light"],
        },
        "req:far": {
            "name": "The light carries nine miles",
            "statement": "The beam reaches nine sea miles.",
            "status": "accepted",
            "lineage": "decomposed",
            "taken_as_given": True,
        },
        "req:cheap": {
            "name": "The light burns little oil",
            "statement": "One barrel lasts a winter.",
            "status": "proposed",
            "lineage": "derived",
        },
        "req:colour": {
            "name": "The light is told from the town",
            "statement": "Nobody takes the light for a lamp in the town.",
            "status": "accepted",
        },
    },
    "Capability": {
        "cap:shine": {
            "name": "Shine a beam",
            "description": "Turns a flame into a beam.",
            "status": "realized",
            "inputs": "oil",
            "outputs": "a beam",
        },
        "cap:turn": {
            "name": "Turn the lens",
            "description": "Turns the lens once a minute.",
            "status": "planned",
        },
    },
    "Component": {
        "cmp:lamp": {"name": "The lamp room", "purpose": "Holds the flame and the lens."},
        "cmp:tower": {"name": "The tower", "purpose": "Lifts the lamp room.", "kind": "assembly"},
    },
    "Interface": {
        "ifc:oil": {
            "name": "The oil feed",
            "description": "Where the oil comes in.",
            "designation": "internal",
            "medium": "mechanical",
            "spec": "A pipe of two fingers, with a tap.",
        }
    },
    "Flow": {
        "flow:night": {
            "name": "A night's watch",
            "description": "From dusk to dawn.",
            "flow_type": "process",
        }
    },
    "Artifact": {
        "art:drawing": {
            "name": "The drawing of the lens",
            "artifact_type": "drawing",
            "location": "drawings/lens.svg",
            "checksum": "sha256:" + "a" * 64,
            "status": "realized",
            "waiting": False,
            "promise_rank": 2,
        },
        "art:check": {
            "name": "The sheet of the night trial",
            "artifact_type": "test",
            "location": "trials/night.md",
        },
        "art:log": {
            "name": "The log of the night trial",
            "artifact_type": "test_result",
            "location": "trials/night.log",
        },
    },
    "Verification": {
        "ver:night": {
            "name": "The night trial",
            "method": "test",
            "level": "system",
            "status": "passing",
            "description": "A boat goes out to the bar and looks.",
            "findings": "Seen at nine miles by both watchers.",
            "last_run_at": "2026-03-02T21:00:00Z",
        },
        "ver:day": {
            "name": "The day trial",
            "method": "inspection",
            "status": "superseded",
            "description": "The lens is looked at by day.",
        },
        "ver:turning": {
            "name": "The lens keeps time",
            "method": "measurement",
            "status": "failing",
            "description": "Ten turns are timed.",
        },
    },
    "Decision": {
        "dec:oil": {
            "name": "The light burns oil",
            "decision": "The flame is an oil flame.",
            "chose": "Oil.",
            "alternatives": "Coal, which smokes; gas, which the pier does not have.",
            "rationale": "Oil is on the pier already and its flame is steady.",
            "status": "accepted",
        },
        "dec:colour": {
            "name": "White or green",
            "decision": "Which colour the beam is.",
            "status": "proposed",
        },
    },
    "Question": {
        "qst:colour": {
            "question": "Should the beam be green, so nobody takes it for the town?",
            "status": "asked",
            "asked_of": "who:mira",
            "asked_at": "2026-03-01T09:00:00Z",
            "batch": "spring",
            "batch_position": 1,
        },
        "qst:oil": {
            "question": "Is there oil on the pier all winter?",
            "status": "answered",
            "answer": "Yes, forty barrels.",
            "answered_by": "who:mira",
            "answered_at": "2026-03-01T10:00:00Z",
        },
    },
    "Constraint": {
        "con:oil": {
            "name": "Oil in a night",
            "statement": "No more than four litres a night.",
            "category": "technical",
            "quantity": "oil",
            "unit": "L",
            "limit": 4.0,
            "objective": 3.5,
            "direction": "maximum",
            "composition": "sum",
            "limit_basis": "asserted",
        }
    },
    "DesignRule": {
        "rule:brass": {
            "name": "Fittings are brass",
            "statement": "Every fitting near the sea is brass.",
            "enforced": True,
        },
        "rule:paint": {
            "name": "Iron is painted",
            "statement": "Iron is painted every spring.",
            "units": ["coat"],
        },
    },
    "Environment": {
        "env:pier": {
            "name": "The end of the pier",
            "description": "Wet, salt and wind.",
            "env_type": "physical_site",
        }
    },
    "EnvironmentRule": {
        "erule:chart": {
            "name": "A light is on the chart",
            "statement": "A light a boat steers by is on the chart.",
            "rule_type": "regulatory",
            "mandatory": True,
            "priority": 1,
        }
    },
    "Resource": {
        "res:oil": {
            "name": "Lamp oil",
            "resource_type": "material",
            "description": "Forty barrels in the shed.",
        },
        "res:barrel": {"name": "A barrel", "resource_type": "material"},
    },
    "Release": {
        "rel:first": {
            "name": "The light as first lit",
            "version": "1",
            "status": "deployed",
            "unit_type": "physical_build",
        }
    },
    "DesignEpoch": {
        "epoch:years": {
            "name": "The first year",
            "epoch_type": "milestone",
            "sequence": 1,
            "status": "planned",
        },
        "epoch:lit": {
            "name": "The light is lit",
            "epoch_type": "milestone",
            "sequence": 2,
            "status": "arrived",
        },
        "epoch:turns": {
            "name": "The light turns",
            "epoch_type": "milestone",
            "sequence": 3,
            "status": "planned",
        },
    },
    "ChangeEvent": {
        "chg:lens": {
            "name": "The lens is ground again",
            "change_type": "defect_fix",
            "summary": "The lens was ground flatter.",
            "rationale": "The beam fell short of the bar.",
            "rationale_basis": "contemporaneous",
            "repair": "contained_symptom",
            "stands_in_for": "a lens cast to the right curve",
            "detected_at": "2026-03-02T22:00:00Z",
        }
    },
    "DriftEvent": {
        "drift:lens": {
            "name": "The lens is not as drawn",
            "drift_type": "checksum_change",
            "severity": "medium",
            "resolved": False,
            "summary": "The drawing changed after the lens was cut.",
            "detected_at": "2026-03-03T08:00:00Z",
        }
    },
    "Snapshot": {
        "snap:far": {
            "target_id": "req:far",
            "target_type": "Requirement",
            "captured_at": "2026-02-20T08:00:00Z",
            "state": '{"name":"The light carries six miles","statement":"The beam reaches six sea miles."}',
        }
    },
    "TemporalFact": {
        "fact:fog": {
            "subject_id": "cap:shine",
            "name": "Fog hides the light",
            "statement": "In fog the light is lost at one mile.",
            "fact_type": "observation",
            "basis": "measured",
            "confidence": 0.8,
            "valid_from": "2026-03-02",
        }
    },
    "Fragment": {
        "frag:note": {
            "title": "A note on the lens",
            "summary": "It should be cast and not ground.",
            "fragment_type": "note",
            "status": "ingested",
        },
        "frag:older": {
            "title": "An older note on the lens",
            "summary": "It could be ground by hand.",
            "fragment_type": "note",
            "status": "superseded",
        },
    },
    "DimensionAssessment": {
        "assess:reliable": {
            "dimension": "reliability",
            "target_id": "cmp:lamp",
            "target_type": "Component",
            "score": 0.7,
            "confidence": 0.5,
            "evidence_count": 1,
        }
    },
    "DimensionObservation": {
        "observe:flicker": {
            "dimension": "reliability",
            "target_id": "cmp:lamp",
            "target_type": "Component",
            "score": 0.6,
            "observed_at": "2026-03-02T23:00:00Z",
            "source_fragment_id": "frag:note",
        }
    },
    "ReadinessAssessment": {
        "ready:lens": {
            "kind": "TRL",
            "level": 4,
            "target_id": "cmp:lamp",
            "target_type": "Component",
            "evidence": "The night trial.",
        }
    },
    "Inference": {
        "inf:seen": {
            "name": "Nine miles is past the bar",
            "rule": "all",
            "warrant": "The bar is six miles out, so a beam of nine miles is seen there.",
            "confirmed_how": "person",
            "confirmed_by": "who:mira",
            "confirmed_at": "2026-02-21",
        }
    },
}

_LINKS = [
    ("ABOUT_ENTITY", "fact:fog", "cap:shine", {}),
    ("ACTS_FOR", "who:helper", "who:mira", {"route": "named"}),
    ("ALLOCATED_TO", "cap:shine", "cmp:lamp", {"weight": 0.5, "weight_basis": "estimated"}),
    ("ALLOCATED_TO", "cap:turn", "cmp:lamp", {}),
    ("ANNOTATES", "frag:note", "cmp:lamp", {"note_kind": "reviewer", "resolved": False}),
    ("ANSWERS", "dec:oil", "qst:oil", {"note": "What was chosen on it."}),
    ("ANTICIPATES", "dec:colour", "req:colour", {"confidence": 0.5}),
    ("ASKS_ABOUT", "qst:colour", "dec:colour", {}),
    ("ASSESSED_ON", "assess:reliable", "cmp:lamp", {}),
    ("AT_EPOCH", "snap:far", "epoch:lit", {}),
    (
        "AUTHORED_BY",
        "dec:oil",
        "who:mira",
        {
            "roles": ["author", "approver"],
            "authored_via": ["who:helper"],
            "authored_at": "2026-02-20",
            "approved_at": "2026-02-21",
        },
    ),
    ("AUTHORED_BY", "dec:colour", "who:mira", {"roles": ["approver"]}),
    ("AUTHORED_BY", "req:seen", "who:mira", {"roles": ["author"]}),
    ("BLOCKS", "dec:colour", "cap:turn", {"evidence": "The lens is cut for one colour."}),
    ("CALIBRATED_AGAINST", "assess:reliable", "ver:night", {"note": "One night."}),
    ("CAUSES", "drift:lens", "req:cheap", {"basis": "observed", "evidence": "A flatter lens."}),
    (
        "CHANGED",
        "chg:lens",
        "art:drawing",
        {"action": "modified", "field": "checksum", "checksum_after": "sha256:" + "a" * 64},
    ),
    ("CHANGED", "chg:lens", "cap:shine", {"action": "modified"}),
    ("CLAIMS", "who:mira", "cmp:lamp", {"note": "Grinding the lens.", "depth": 1}),
    ("CLOSES", "cap:shine", "ifc:oil", {}),
    ("COMPLEMENTS", "rule:brass", "rule:paint", {"evidence": "What is not brass is painted."}),
    ("COMPLIES_WITH", "cmp:tower", "erule:chart", {"verified": True, "evidence": "The new chart."}),
    ("CONCLUDES", "inf:seen", "req:seen", {}),
    (
        "CONSTRAINS",
        "con:oil",
        "cmp:lamp",
        {"contribution": 3.2, "unit": "L", "basis": "measured", "source": "ver:night"},
    ),
    ("CONSTRAINS", "rule:brass", "ifc:oil", {}),
    ("CONSUMES", "cmp:tower", "ifc:oil", {}),
    ("CONTAINS", "proj:light", "cmp:tower", {}),
    ("CONTAINS", "cmp:tower", "cmp:lamp", {"note": "At its top."}),
    ("CONTAINS_EPOCH", "epoch:years", "epoch:lit", {}),
    (
        "CONTRADICTS",
        "req:cheap",
        "req:far",
        {"alignment": "opposing", "evidence": "A longer beam burns more oil."},
    ),
    ("DECOMPOSES", "req:far", "req:seen", {"note": "How far, in miles."}),
    (
        "DEPENDS_ON",
        "cap:turn",
        "cap:shine",
        {"dependency_type": "physical", "optional": False, "weight": 0.25},
    ),
    ("DEPLOYED_TO", "rel:first", "env:pier", {"status": "active"}),
    ("DOCUMENTS", "art:drawing", "cmp:lamp", {"doc_kind": "drawing"}),
    ("DUPLICATES", "res:barrel", "res:oil", {"basis": "suspected", "confidence": 0.3}),
    ("EQUIVALENT_TO", "cap:turn", "flow:night", {"by": "inf:seen", "evidence": "A turn a minute is the watch."}),
    ("EVOLVES_INTO", "frag:older", "frag:note", {"confidence": 0.9}),
    ("GATED_ON", "cap:turn", "cmp:lamp", {"kind": "TRL", "min_level": 6}),
    ("GOVERNED_BY", "cap:shine", "dec:oil", {"note": "What it burns."}),
    ("GOVERNED_BY", "req:cheap", "dec:oil", {}),
    ("HAS_OBSERVATION", "cmp:lamp", "observe:flicker", {}),
    ("HAS_READINESS", "cmp:lamp", "ready:lens", {}),
    ("HAS_SNAPSHOT", "req:far", "snap:far", {}),
    ("HAS_TEMPORAL_FACT", "cap:shine", "fact:fog", {}),
    ("IMPLEMENTS", "art:check", "ver:night", {"covers": "whole"}),
    ("IMPOSES", "env:pier", "erule:chart", {}),
    ("INCLUDES", "rel:first", "cmp:lamp", {}),
    ("INCLUDES", "rel:first", "art:drawing", {"as_checksum": "sha256:" + "a" * 64}),
    ("INTERACTS_WITH", "act:pilot", "cap:shine", {"interaction": "steers by it"}),
    ("INVALIDATES", "chg:lens", "ver:day", {"note": "The lens is another."}),
    ("MASKS", "rule:paint", "drift:lens", {"evidence": "Paint hides the edge."}),
    ("MITIGATES", "cap:turn", "fact:fog", {"evidence": "A turning beam is seen sooner."}),
    ("OBSERVED_IN", "observe:flicker", "frag:note", {}),
    ("OBSOLETES", "ver:night", "ver:day", {"confidence": 1.0}),
    ("OCCURS_DURING", "chg:lens", "epoch:lit", {}),
    ("OPERATES_IN", "proj:light", "env:pier", {}),
    ("OWNED_BY", "cmp:lamp", "who:mira", {"since": "2026-02-01"}),
    ("PART_OF_FLOW", "cap:shine", "flow:night", {"step_order": 1}),
    ("PERFORMED_IN", "ver:night", "env:pier", {}),
    ("PRECEDES", "epoch:lit", "epoch:turns", {}),
    ("PREMISE_OF", "req:far", "inf:seen", {"role": "premise", "uses": 1}),
    ("PRODUCES", "ver:night", "art:log", {"outcome": "pass"}),
    ("PROVIDES", "cmp:lamp", "ifc:oil", {}),
    ("PUTS_TOGETHER", "cap:turn", "cmp:tower", {}),
    ("REALIZES", "art:drawing", "cap:shine", {"completeness": "complete"}),
    ("REQUIRES_RESOURCE", "cap:shine", "res:oil", {"criticality": "required"}),
    ("RISKS", "fact:fog", "req:seen", {"severity": "high", "evidence": "One mile is not nine."}),
    ("SATISFIES", "cap:shine", "req:far", {"coverage": "full"}),
    ("SATISFIES", "cap:turn", "req:colour", {"coverage": "planned"}),
    ("SCHEDULED_FOR", "cap:turn", "epoch:turns", {"modality": "required"}),
    ("SCHEDULED_FOR", "cap:shine", "epoch:lit", {"modality": "expected"}),
    ("SPECIFIES", "art:drawing", "ifc:oil", {"format": "svg"}),
    ("SUPERSEDES", "ver:night", "ver:day", {"diff_summary": "By night, from a boat."}),
    ("SUPPLEMENTS", "frag:note", "frag:older", {"grounding": "verified"}),
    ("TRIGGERS", "drift:lens", "chg:lens", {"role": "asked for it"}),
    ("VALID_FROM", "fact:fog", "epoch:lit", {}),
    ("VALID_TO", "fact:fog", "epoch:turns", {}),
    ("VERIFIES", "ver:night", "req:far", {"coverage": "full"}),
    ("VERIFIES", "ver:turning", "cap:turn", {"coverage": "partial"}),
    ("VIOLATES", "drift:lens", "rule:brass", {"evidence": "An iron pin."}),
    (
        "VIOLATES_RULE",
        "cmp:lamp",
        "erule:chart",
        {"severity": "low", "status": "proposed", "proposer": "check"},
    ),
    ("YIELDED", "frag:note", "cap:turn", {"action": "created"}),
]


def one_of_everything(stamp):
    """The design as an export, under `stamp`, the one reflow2's own export carries."""
    nodes, second = [], 0
    for kind in sorted(_RECORDS):
        for id, properties in sorted(_RECORDS[kind].items()):
            second += 1
            times = {
                "server_created_at": f"2026-03-04T05:06:{second:02}.000001Z",
                "server_changed_at": f"2026-03-05T06:07:{second:02}.000002Z",
            }
            nodes.append({"node_type": kind, "node_id": id, "properties": {**properties, **times}})
    edges = [
        {"edge_type": kind, "from_id": start, "to_id": end, "properties": properties}
        for kind, start, end, properties in sorted(_LINKS, key=lambda link: link[:3])
    ]
    return {"stamp": stamp, "nodes": nodes, "edges": edges}
