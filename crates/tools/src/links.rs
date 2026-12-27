//! A record's links, read back as links: what `get_node` gives with `include_edges` (detailed design 11).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/node_edges.rs` (the listing) and
//! `crates/reflow2-mcp/src/include_edges.rs` (the argument's two shapes). Every link on the record is
//! listed, in both directions, each with its type, its stored ends, `direction` (`out` when it leaves the
//! record read, `in` when it arrives), the record at the other end (id, type and `name`), the link's own
//! properties, and `twin_of` when the link is the copy of a record's property. Nothing is dropped
//! silently: `total` and `by_type` count every link and are never filtered; the list says which bound
//! stopped it (`capped_by`) and where to resume (`next_offset`); a type that crowds the rest out is named
//! (`dominant`); and an empty list says which empty it is (`empty_because`).
//!
//! One member is added beside reflow2's on an author link that names no agent for one of its roles: `who_acted`,
//! which says "unknown agent" for each such role (interface 10, section 11). Every other link's row is reflow2's.
//!
//! A link that names in `argued_by` the claim that argues for it has that claim read beside it, under
//! `argument`: whether it holds, whether its proof is confirmed, and what is wrong with it when it is not.
//!
//! The links are `views`' neighbours of the record (where-reflow2s-code-goes, `node_edges.rs`: "In
//! flo2-core the neighbours come from `views`"); the reply's shape, which is `get_node`'s, is written here.

use crate::below::{Below, ReadsReasoning};
use std::collections::{BTreeMap, HashMap};

use graph::{ById, GraphError, Link, Reader, Record};
use schema::{Properties, TwinEnd, Value};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

use crate::answer::budget::DEFAULT_REPLY_BUDGET_CHARS;

/// How many links one reply lists when the caller names no `limit`. reflow2 measured its own design on
/// 2026-10-02: the median record holds 3 links and the 99th percentile 225, so 50 returns the whole set
/// for nearly every record in one call.
pub const DEFAULT_EDGE_LIMIT: usize = 50;

/// The order the list is in, said in the reply so a reader that never read the tool's description still
/// knows how to page it.
pub const EDGE_ORDER: &str = "rarest edge type first, then by edge type, direction (out before \
     in) and the other end's id; stable, so `offset` pages it";

/// Which of a record's links to read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeDirection {
    /// Links that arrive at the record (it is `to_id`).
    In,
    /// Links that leave the record (it is `from_id`).
    Out,
    /// Both. The default.
    #[default]
    Both,
}

/// Which side of one link the record read sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EdgeSide {
    /// The link leaves the record read: it is `from_id`.
    Out,
    /// The link arrives at the record read: it is `to_id`.
    In,
}

/// What to read. Every field defaults to "everything".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EdgeQuery {
    pub direction: EdgeDirection,
    /// Keep only these link types. Empty keeps every type.
    pub edge_types: Vec<String>,
    /// Drop these link types.
    pub exclude_edge_types: Vec<String>,
    /// How many to list. `None` is [`DEFAULT_EDGE_LIMIT`].
    pub limit: Option<usize>,
    /// Where to start in the ordered list.
    pub offset: usize,
}

/// `include_edges` as the caller gave it: `None` when it is off (left out, `false` or `null`), else the
/// query and the reply budget the links are fitted to (the filter's `budget_chars`, or 30,000). The
/// published input schema has already been checked, so anything else is a wrong argument.
pub(crate) fn asked(include_edges: Option<&Json>) -> Result<Option<(EdgeQuery, usize)>, String> {
    let filter = match include_edges {
        None | Some(Json::Null) | Some(Json::Bool(false)) => return Ok(None),
        Some(Json::Bool(true)) => {
            return Ok(Some((EdgeQuery::default(), DEFAULT_REPLY_BUDGET_CHARS)));
        }
        Some(Json::Object(filter)) => filter,
        Some(other) => {
            return Err(format!(
                "`include_edges` is `true`, `false`, or a filter object; got {other}."
            ));
        }
    };
    let names = |field: &str| -> Result<Vec<String>, String> {
        match filter.get(field) {
            None | Some(Json::Null) => Ok(Vec::new()),
            Some(Json::Array(items)) => items
                .iter()
                .map(|i| {
                    i.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| format!("`include_edges.{field}` lists edge type names."))
                })
                .collect(),
            Some(_) => Err(format!(
                "`include_edges.{field}` is a list of edge type names."
            )),
        }
    };
    let number = |field: &str| -> Result<Option<usize>, String> {
        match filter.get(field) {
            None | Some(Json::Null) => Ok(None),
            Some(v) => v
                .as_u64()
                .map(|n| Some(usize::try_from(n).unwrap_or(usize::MAX)))
                .ok_or_else(|| format!("`include_edges.{field}` is a whole number, 0 or more.")),
        }
    };
    let direction = match filter.get("direction") {
        None | Some(Json::Null) => EdgeDirection::Both,
        Some(v) => serde_json::from_value(v.clone())
            .map_err(|_| format!("`include_edges.direction` is `in`, `out` or `both`; got {v}."))?,
    };
    Ok(Some((
        EdgeQuery {
            direction,
            edge_types: names("edge_types")?,
            exclude_edge_types: names("exclude_edge_types")?,
            limit: number("limit")?,
            offset: number("offset")?.unwrap_or(0),
        },
        number("budget_chars")?.unwrap_or(DEFAULT_REPLY_BUDGET_CHARS),
    )))
}

/// How many links of one type leave and arrive at the record.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct DirectionCounts {
    pub out: usize,
    #[serde(rename = "in")]
    pub incoming: usize,
}

/// The filter as it was applied, said back so a reader can tell a filtered list from a whole one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppliedFilter {
    pub direction: EdgeDirection,
    /// `null` when every type was kept.
    pub edge_types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exclude_edge_types: Vec<String>,
    pub limit: usize,
    pub offset: usize,
}

/// The record at the other end of one link.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OtherEnd {
    pub node_id: String,
    /// `null` when no type holds the id (`missing`) or when more than one does (`held_by`): never a guess.
    pub node_type: Option<String>,
    /// The other record's `name`, `null` when it carries none.
    pub name: Option<String>,
    /// True when nothing in the design holds this id: the link dangles.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub missing: bool,
    /// Every type holding the id, when it is more than one. Absent otherwise.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub held_by: Vec<String>,
}

/// One link, as stored, seen from the record read.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EdgeRow {
    pub edge_type: String,
    pub direction: EdgeSide,
    pub from_id: String,
    pub to_id: String,
    pub other: OtherEnd,
    /// The link's own properties, exactly as stored. `{}` when it carries none.
    pub properties: Properties,
    /// `RecordType.property` when this link is the copy of that property: the property rules, and the
    /// link follows it. Absent on an ordinary link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twin_of: Option<String>,
    /// What the claim the link names in `argued_by` reads. Absent on a link that names none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub argument: Option<Json>,
    /// flo2-core's own, beside reflow2's fields: on an author link, each role that names no agent, by the name of
    /// its list of agents, with "unknown agent", unless the contributor is itself an agent. Absent otherwise
    /// (`kinds::common::who_acted`; interface 10, section 11).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub who_acted: Option<kinds::common::who_acted::WhoActed>,
}

/// One link type holding most of what matched.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DominantType {
    pub edge_type: String,
    pub count: usize,
    pub of: usize,
    pub note: String,
}

/// One record's links, bounded, with every count a filter or a bound could otherwise hide.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NodeEdges {
    /// Every link on the record, both directions, before any filter. A link from the record to itself
    /// counts once.
    pub total: usize,
    /// Per link type, how many leave the record (`out`) and arrive at it (`in`), over every link, never
    /// filtered. A link to itself counts on both sides, because it is both.
    pub by_type: BTreeMap<String, DirectionCounts>,
    pub filter: AppliedFilter,
    /// Links the filter kept.
    pub matched: usize,
    /// Links the filter left out: `total - matched`.
    pub filtered_out: usize,
    /// How many are in `items`.
    pub returned: usize,
    /// Matching links not in this reply.
    pub omitted: usize,
    /// Where to resume, `null` when this reply reached the end.
    pub next_offset: Option<usize>,
    /// `limit` or `size` when the list stopped early; `null` when it did not.
    pub capped_by: Option<&'static str>,
    /// The reply budget the list was fitted to, in characters of JSON.
    pub budget_chars: usize,
    pub order: &'static str,
    /// How many listed links are copies of a property (`twin_of` set).
    pub twins: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twins_note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dominant: Option<DominantType>,
    pub items: Vec<EdgeRow>,
    /// Said whenever `items` is empty: which empty it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub empty_because: Option<String>,
    /// Said whenever the list stopped early: what stopped it and how to read on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Why a listing was not made.
#[derive(Debug, Clone, PartialEq)]
pub enum EdgesError {
    /// The caller named a link type the schema does not declare: refused, in reflow2's words.
    Refused(String),
    /// Reading the view failed.
    Read(GraphError),
    /// Reading the claim that argues for a link failed.
    Reasoning(checks::ChecksError),
}

impl From<GraphError> for EdgesError {
    fn from(e: GraphError) -> Self {
        EdgesError::Read(e)
    }
}

/// A record's links out and in, each with the side the record sits on: out first, then in, each by link
/// type and the id at the other end.
///
/// The one place the listing reads links: `views`' neighbours of the record (interface 14, "a record's
/// neighbours"), every link type.
pub(crate) fn links_of<B: Below>(
    view: &B::View,
    id: &str,
) -> Result<Vec<(EdgeSide, Link)>, GraphError> {
    let found = B::neighbours(view, id, None).map_err(|e| match e {
        views::ViewsError::Read(failure) => failure,
        // The neighbours ask keeps no result, so it fails only by reading.
        other => GraphError::Storage(other.to_string()),
    })?;
    Ok(found
        .into_iter()
        .map(|n| {
            let side = match n.direction {
                views::Direction::Out => EdgeSide::Out,
                views::Direction::In => EdgeSide::In,
            };
            (side, n.link)
        })
        .collect())
}

fn json_len<T: Serialize + ?Sized>(v: &T) -> usize {
    serde_json::to_string(v).map_or(usize::MAX, |s| s.len())
}

/// What one id resolved to: the record when exactly one type holds it, else the holders (none, or more
/// than one, sorted).
type Resolved = (Option<Record>, Vec<String>);

struct Ends<'a, 'r, B: Below> {
    view: &'a dyn Reader,
    reasoning: &'a B::Reasoning<'r>,
    read: &'a Record,
    cache: HashMap<String, Resolved>,
}

impl<B: Below> Ends<'_, '_, B> {
    /// The record at the other end, found by its id across every type, because a link's ends are keyed
    /// by id alone and most link types are open at one end. More than one holder is reported, never
    /// guessed between.
    fn resolve(&mut self, id: &str) -> Result<Resolved, GraphError> {
        if let Some(hit) = self.cache.get(id) {
            return Ok(hit.clone());
        }
        let resolved = match self.view.record_by_id(id)? {
            ById::Absent => (None, Vec::new()),
            ById::One(r) => (Some(r), Vec::new()),
            ById::Several(mut types) => {
                types.sort();
                (None, types)
            }
        };
        self.cache.insert(id.to_string(), resolved.clone());
        Ok(resolved)
    }

    /// `RecordType.property` when `link` is the copy of a property that names its far end; `None` for
    /// an ordinary link.
    fn twin_of(&self, link: &Link, other: Option<&Record>) -> Option<String> {
        for paired in schema::the_schema()
            .paired_links()
            .iter()
            .filter(|p| p.twin.edge == link.link_type)
        {
            let (owner_id, far) = match paired.twin.names {
                TwinEnd::Source => (&link.to, &link.from),
                TwinEnd::Target => (&link.from, &link.to),
            };
            let owner = if *owner_id == self.read.id {
                Some(self.read)
            } else {
                other.filter(|r| &r.id == owner_id)
            };
            let Some(owner) = owner else { continue };
            if owner.record_type != paired.record_type {
                continue;
            }
            if owner
                .properties
                .get(&paired.property)
                .and_then(Value::as_str)
                == Some(far.as_str())
            {
                return Some(format!("{}.{}", paired.record_type, paired.property));
            }
        }
        None
    }

    fn row(&mut self, side: EdgeSide, link: &Link) -> Result<EdgeRow, EdgesError> {
        let other_id = match side {
            EdgeSide::Out => &link.to,
            EdgeSide::In => &link.from,
        };
        let (record, held_by) = self.resolve(other_id)?;
        let twin_of = self.twin_of(link, record.as_ref());
        // An author link leaves the record it credits and enters the contributor: the contributor is the other end
        // when the link leaves the record read, and the record read when it arrives.
        let who_acted = if link.link_type == schema::names::link::AUTHORED_BY {
            let contributor = match side {
                EdgeSide::Out => record.as_ref(),
                EdgeSide::In => Some(self.read),
            };
            kinds::common::who_acted::of_author_link(
                &link.properties,
                contributor.is_some_and(kinds::common::who_acted::is_an_agent_record),
            )
        } else {
            None
        };
        let other = OtherEnd {
            node_id: other_id.clone(),
            node_type: record.as_ref().map(|r| r.record_type.clone()),
            name: record
                .as_ref()
                .and_then(|r| r.properties.get("name"))
                .and_then(Value::as_str)
                .map(str::to_string),
            missing: record.is_none() && held_by.is_empty(),
            held_by,
        };
        Ok(EdgeRow {
            edge_type: link.link_type.clone(),
            direction: side,
            from_id: link.from.clone(),
            to_id: link.to.clone(),
            other,
            properties: link.properties.clone(),
            twin_of,
            argument: self
                .reasoning
                .of_a_link(link)
                .map_err(EdgesError::Reasoning)?
                .map(|argument| serde_json::json!(argument)),
            who_acted,
        })
    }
}

/// Refuse a link type name the schema does not declare. A filter naming an unknown type would otherwise
/// match nothing and answer "no such edge" for what is really "no such type". The words are reflow2's
/// `UnknownEdgeType` error, as its server answers it.
fn check_edge_type_names(field: &str, names: &[String]) -> Result<(), EdgesError> {
    let schema = schema::the_schema();
    for name in names {
        if schema.link_type(name).is_some() {
            continue;
        }
        let mut known: Vec<&str> = schema.link_types().collect();
        known.sort_unstable();
        let near: Vec<&str> = known
            .iter()
            .copied()
            .filter(|k| k.eq_ignore_ascii_case(name))
            .collect();
        let hint = if near.is_empty() {
            String::new()
        } else {
            format!(" Did you mean {}?", near.join(" or "))
        };
        return Err(EdgesError::Refused(format!(
            "Unknown edge type: {name:?} in include_edges.{field} is not an edge type in this schema, so \
             filtering on it would answer \"no such edge\" for what is really \"no such \
             type\".{hint} Known edge types: {}.",
            known.join(", ")
        )));
    }
    Ok(())
}

/// One record's links, as links: both directions, each with its type, direction, the other end's id,
/// type and name, its own properties, and whether it is a property's copy. Filtered by `q`, ordered as
/// [`EDGE_ORDER`] says, and bounded by `q.limit` and by `budget_chars` characters of JSON for the whole
/// reply, of which `spent_chars` are already taken by what the caller sends beside the links (`get_node`
/// sends the record). At least one matching link is always listed when any remains, so a link larger than
/// the whole budget is still readable.
pub fn node_edges<B: Below>(
    view: &B::View,
    reasoning: &B::Reasoning<'_>,
    read: &Record,
    q: &EdgeQuery,
    budget_chars: usize,
    spent_chars: usize,
) -> Result<NodeEdges, EdgesError> {
    check_edge_type_names("edge_types", &q.edge_types)?;
    check_edge_type_names("exclude_edge_types", &q.exclude_edge_types)?;
    let id = read.id.as_str();
    let links = links_of::<B>(view, id)?;

    // Every link, counted before any filter. A link to itself is in both directions and is one link.
    let mut by_type: BTreeMap<String, DirectionCounts> = BTreeMap::new();
    let mut self_loops = 0;
    for (side, link) in &links {
        let counts = by_type.entry(link.link_type.clone()).or_default();
        match side {
            EdgeSide::Out => {
                counts.out += 1;
                if link.to == id {
                    self_loops += 1;
                }
            }
            EdgeSide::In => counts.incoming += 1,
        }
    }
    let total = links.len() - self_loops;

    let wanted = |l: &Link| {
        (q.edge_types.is_empty() || q.edge_types.contains(&l.link_type))
            && !q.exclude_edge_types.contains(&l.link_type)
    };
    let mut kept: Vec<(EdgeSide, &Link)> = links
        .iter()
        .filter(|(side, link)| match side {
            EdgeSide::Out => q.direction != EdgeDirection::In,
            // Listed once: with both directions asked, a link to itself is already in as `out`.
            EdgeSide::In => {
                q.direction != EdgeDirection::Out
                    && !(q.direction == EdgeDirection::Both && link.from == id)
            }
        })
        .filter(|(_, link)| wanted(link))
        .map(|(side, link)| (*side, link))
        .collect();
    let matched = kept.len();

    let mut kept_per_type: HashMap<&str, usize> = HashMap::new();
    for (_, link) in &kept {
        *kept_per_type.entry(link.link_type.as_str()).or_default() += 1;
    }
    let other = |side: &EdgeSide, l: &Link| match side {
        EdgeSide::Out => l.to.clone(),
        EdgeSide::In => l.from.clone(),
    };
    kept.sort_by(|(sa, a), (sb, b)| {
        kept_per_type[a.link_type.as_str()]
            .cmp(&kept_per_type[b.link_type.as_str()])
            .then_with(|| a.link_type.cmp(&b.link_type))
            .then_with(|| sa.cmp(sb))
            .then_with(|| other(sa, a).cmp(&other(sb, b)))
    });

    let limit = q.limit.unwrap_or(DEFAULT_EDGE_LIMIT);
    let offset = q.offset.min(matched);
    let filter = AppliedFilter {
        direction: q.direction,
        edge_types: (!q.edge_types.is_empty()).then(|| q.edge_types.clone()),
        exclude_edge_types: q.exclude_edge_types.clone(),
        limit,
        offset: q.offset,
    };

    let mut out = NodeEdges {
        total,
        by_type,
        filter,
        matched,
        filtered_out: total.saturating_sub(matched),
        returned: 0,
        omitted: 0,
        next_offset: None,
        capped_by: None,
        budget_chars,
        order: EDGE_ORDER,
        twins: 0,
        twins_note: None,
        dominant: None,
        items: Vec::new(),
        empty_because: None,
        note: None,
    };
    // What the reply costs before any link is listed, so the links are fitted to what is left of the
    // budget rather than to all of it. The slack covers the sentences added after the list is cut
    // (`note`, `dominant`, `twins_note`), each a few hundred characters.
    let overhead = json_len(&out) + 1_200;
    let room = budget_chars.saturating_sub(spent_chars + overhead);

    let mut ends = Ends::<B> {
        view,
        reasoning,
        read,
        cache: HashMap::new(),
    };
    let mut items: Vec<EdgeRow> = Vec::new();
    let mut spent = 0usize;
    for (side, link) in kept.iter().skip(offset) {
        if items.len() >= limit {
            out.capped_by = Some("limit");
            break;
        }
        let mut row = ends.row(*side, link)?;
        // Measured as reflow2 measures the row: the member is outside the budget (interface 10, section 11).
        let said = row.who_acted.take();
        let size = json_len(&row) + 1;
        row.who_acted = said;
        if !items.is_empty() && spent + size > room {
            out.capped_by = Some("size");
            break;
        }
        spent += size;
        items.push(row);
    }

    let returned = items.len();
    let next = offset + returned;
    out.returned = returned;
    out.omitted = matched - next;
    out.next_offset = (next < matched).then_some(next);
    out.twins = items.iter().filter(|r| r.twin_of.is_some()).count();
    if out.twins > 0 {
        out.twins_note = Some(
            "An edge with `twin_of` is the stored COPY of that node property: the property \
             is the authority and the store keeps the edge in step with it. Change the \
             property to move the relation; the edge tools refuse to draw one that \
             disagrees with it or to delete one it still names."
                .to_string(),
        );
    }

    // A type that holds most of what matched, when the list could not show it all: say so, and name
    // the filter that drops it.
    if (next < matched || offset > 0)
        && kept_per_type.len() > 1
        && let Some((ty, count)) = kept_per_type
            .iter()
            .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
        && count * 2 > matched
    {
        out.dominant = Some(DominantType {
            edge_type: ty.to_string(),
            count: *count,
            of: matched,
            note: format!(
                "{ty} is {count} of the {matched} matching edges, so it is listed last, \
                 after every rarer type, and this reply could not show them all. Pass \
                 include_edges {{\"exclude_edge_types\": [\"{ty}\"]}} to drop it, or \
                 {{\"edge_types\": [\"{ty}\"]}} to page through it alone."
            ),
        });
    }

    out.note = match out.capped_by {
        Some("limit") => Some(format!(
            "Listed {returned} of {matched} matching edge(s), stopped by `limit` {limit}. \
             Resume with include_edges {{\"offset\": {next}}}, raise `limit`, or narrow \
             with `direction`, `edge_types` or `exclude_edge_types`. `total` and `by_type` \
             count every edge."
        )),
        Some(_) => Some(format!(
            "Listed {returned} of {matched} matching edge(s): the next would pass the \
             reply budget of {budget_chars} characters. Each edge is listed whole, with \
             its evidence, or not at all. Resume with include_edges {{\"offset\": \
             {next}}}, raise `budget_chars` if this client has the room, or narrow with \
             `direction`, `edge_types` or `exclude_edge_types`. `total` and `by_type` \
             count every edge."
        )),
        None => None,
    };

    if items.is_empty() {
        out.empty_because = Some(if total == 0 {
            "This node has no edges at all, in either direction: nothing links to it and \
             it links to nothing. That is the whole answer, not a filter or a bound."
                .to_string()
        } else if matched == 0 {
            format!(
                "None of this node's {total} edge(s) match the filter (direction {}, {}{}). \
                 `by_type` lists every edge it has.",
                match q.direction {
                    EdgeDirection::In => "in",
                    EdgeDirection::Out => "out",
                    EdgeDirection::Both => "both",
                },
                if q.edge_types.is_empty() {
                    "every edge type".to_string()
                } else {
                    format!("edge_types {:?}", q.edge_types)
                },
                if q.exclude_edge_types.is_empty() {
                    String::new()
                } else {
                    format!(", excluding {:?}", q.exclude_edge_types)
                }
            )
        } else if limit == 0 {
            format!(
                "`limit` 0 asks for counts only: {matched} edge(s) match, and `by_type` \
                 counts every edge."
            )
        } else {
            format!(
                "`offset` {} is past the end: {matched} edge(s) match. Start at 0.",
                q.offset
            )
        });
    }

    out.items = items;
    Ok(out)
}
