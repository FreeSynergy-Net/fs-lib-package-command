//! Pattern: Unit of Work (the commit) - every item is checked again, all are switched, and when not all arrive what was
//! switched is put back. ONE implementation for every format.

use fs_interfaces::module::Refusal;
use fs_kernel_catalogs::software::PackageName;

use crate::door::{self, Checked};
use crate::refusal::{cancelled, refusal};
use crate::transaction::Item;
use crate::{Order, Packages, State};

/// What a package was before the commit.
struct Start {
    before: State,
    earlier: Option<State>,
}

/// Applies `items` and answers what was applied, `name=version` each.
pub(crate) fn all(on: &dyn Packages, items: &[Item]) -> Result<String, Refusal> {
    let withdrawn = || items.iter().any(|i| i.held.withdrawn());
    if withdrawn() {
        return Err(cancelled());
    }
    // nothing is switched before every item passed again
    let checked = items
        .iter()
        .map(|i| door::checked(&i.command, on.stage()))
        .collect::<Result<Vec<_>, _>>()?;
    let orders: Vec<Order<'_>> = checked.iter().map(Checked::order).collect();
    for order in &orders {
        on.look(order)?;
    }
    let start = orders
        .iter()
        .map(|o| {
            Ok(Start {
                before: on.state(o.name())?,
                earlier: on.replaced(o.name()),
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let cancel = || withdrawn() || orders.iter().any(|o| o.staged().withdrawn());
    match switch(on, &orders, &cancel).and_then(|()| arrived(on, &orders)) {
        Ok(()) => Ok(list(
            orders.iter().map(|o| (o.name(), o.version().to_string())),
        )),
        Err(why) => Err(put_back(on, &orders, &start, why)),
    }
}

fn list<'a>(of: impl Iterator<Item = (&'a PackageName, String)>) -> String {
    of.map(|(name, at)| format!("{}={at}", name.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn switch(
    on: &dyn Packages,
    orders: &[Order<'_>],
    cancel: &dyn Fn() -> bool,
) -> Result<(), Refusal> {
    if cancel() {
        return Err(cancelled());
    }
    if let Some(at_once) = on.place_together(orders) {
        return at_once;
    }
    for order in orders {
        if cancel() {
            return Err(cancelled());
        }
        on.place(order)?;
    }
    Ok(())
}

/// Every package is at its version, whatever the run said.
fn arrived(on: &dyn Packages, orders: &[Order<'_>]) -> Result<(), Refusal> {
    let there = |o: &Order<'_>| {
        on.state(o.name())
            .is_ok_and(|s| s == State::Present(Some(o.version())))
    };
    if orders.iter().all(there) {
        Ok(())
    } else {
        Err(refusal("failed", 500, "not-as-asked"))
    }
}

/// Puts back what was switched. All as before: the answer is `why`. Else `failed` names where every package stands;
/// the way-back fact of a package that stays switched keeps saying what it replaced.
fn put_back(on: &dyn Packages, orders: &[Order<'_>], start: &[Start], why: Refusal) -> Refusal {
    let as_before = |name: &PackageName, s: &Start| on.state(name).is_ok_and(|now| now == s.before);
    // again while something moves: one package may hold another
    let mut moved = true;
    while moved {
        moved = false;
        for (order, s) in orders.iter().zip(start).rev() {
            let name = order.name();
            // the rule of the way back holds here too: only to what the switch replaced
            if on.state(name).is_ok_and(|now| now != s.before)
                && on.replaced(name).as_ref() == Some(&s.before)
                && on.go_back(name, &s.before).is_ok()
                && as_before(name, s)
            {
                moved = true;
            }
        }
    }
    let mut all_back = true;
    for (order, s) in orders.iter().zip(start) {
        if as_before(order.name(), s) {
            // as if never switched: the fact from before holds again
            all_back &= on.keep(order.name(), s.earlier.clone()).is_ok();
        } else {
            all_back = false;
        }
    }
    if all_back {
        return why;
    }
    let stands = list(orders.iter().map(|o| {
        let at = match on.state(o.name()) {
            Ok(State::Absent) => "absent".to_owned(),
            Ok(State::Present(Some(v))) => v.to_string(),
            Ok(State::Present(None)) | Err(_) => "unknown".to_owned(),
        };
        (o.name(), at)
    }));
    refusal("failed", 500, &format!("not-put-back: {stands}"))
}
