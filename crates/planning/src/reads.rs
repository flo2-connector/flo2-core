//! The small reads of a design that more than one reading here makes: the links of a record, what a record says under a
//! field, and which type holds an id.

use std::collections::{BTreeMap, BTreeSet};

use checks::ChecksError;
use graph::{ById, GraphError, Link, Properties, Reader, Record, Value};
use kinds::epoch::plan::{NeedsOrder, order_of_needs};
use schema::names;

/// A text property, when it is text.
pub(crate) fn text<'a>(properties: &'a Properties, key: &str) -> Option<&'a str> {
    properties.get(key).and_then(Value::as_str)
}

/// The links of one type out of a record.
pub(crate) fn out_of(
    view: &dyn Reader,
    id: &str,
    link_type: &str,
) -> Result<Vec<Link>, ChecksError> {
    Ok(view
        .links_out(id, Some(link_type))?
        .collect::<Result<_, _>>()?)
}

/// The links of one type into a record.
pub(crate) fn into(view: &dyn Reader, id: &str, link_type: &str) -> Result<Vec<Link>, ChecksError> {
    Ok(view
        .links_in(id, Some(link_type))?
        .collect::<Result<_, _>>()?)
}

/// The type an id is held under, the first in the order of their names when several hold it.
pub(crate) fn type_holding(view: &dyn Reader, id: &str) -> Result<Option<String>, GraphError> {
    Ok(match view.record_by_id(id)? {
        ById::Absent => None,
        ById::One(record) => Some(record.record_type),
        ById::Several(types) => types.into_iter().next(),
    })
}

/// The record an id names, under the first of its types in the order of their names.
pub(crate) fn record_by_id(view: &dyn Reader, id: &str) -> Result<Option<Record>, ChecksError> {
    Ok(match view.record_by_id(id)? {
        ById::Absent => None,
        ById::One(record) => Some(record),
        ById::Several(types) => match types.first() {
            Some(t) => view.record(t, id)?,
            None => None,
        },
    })
}

/// `items` in the order their needs give: one ask for each item's DEPENDS_ON links, and no record.
pub(crate) fn in_order_of_needs(
    view: &dyn Reader,
    items: &BTreeSet<String>,
) -> Result<NeedsOrder, GraphError> {
    let mut depends_on = BTreeMap::new();
    for item in items {
        let ends = view
            .links_out(item, Some(names::link::DEPENDS_ON))?
            .map(|link| link.map(|link| link.to))
            .collect::<Result<BTreeSet<String>, GraphError>>()?;
        depends_on.insert(item.clone(), ends);
    }
    Ok(order_of_needs(items, depends_on))
}
