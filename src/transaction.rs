//! Pattern: Unit of Work - what was noted under one name waits in [`Transactions`] until its connection commits it.
//! Nothing here touches a system: only who may add, what is held and for how long.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Command;
use fs_kernel_signing::Staged;

use crate::refusal::refusal;

/// Pattern: Value Object - the numbers of the backend's profile. Data given to the backend, there are no levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    /// How many packages one transaction holds.
    pub packages: usize,
    /// How many transactions are open at the same time.
    pub open: usize,
    /// How long after its first note a transaction can be added to and committed, in seconds.
    pub seconds: u64,
}

/// Pattern: Identity Object - ONE living connection. Whoever holds the connection makes one value for it, hands it to
/// [`crate::run_on`] with every command that came over it, and drops it when the connection ends. It cannot be copied,
/// and nothing a sender writes can name it.
#[derive(Debug, Default)]
pub struct Connection(Arc<()>);

impl Connection {
    /// A new connection, different from every other.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// One noted command, with what was staged for it then: a withdrawal after the note counts even if the file is staged
/// again.
pub(crate) struct Item {
    pub(crate) record: String,
    pub(crate) command: Command,
    pub(crate) held: Arc<Staged>,
}

struct Open {
    of: Weak<()>,
    since: Instant,
    items: Vec<Item>,
}

/// The open transactions of ONE backend object; they end with it.
pub struct Transactions {
    bounds: Bounds,
    open: Mutex<BTreeMap<String, Open>>,
}

impl std::fmt::Debug for Transactions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transactions")
            .field("bounds", &self.bounds)
            .finish_non_exhaustive()
    }
}

fn over() -> Refusal {
    refusal("refused", 409, "transaction-over")
}

fn not_yours() -> Refusal {
    refusal("refused", 403, "not-your-transaction")
}

impl Transactions {
    /// No transaction open, bounded by `bounds`.
    #[must_use]
    pub fn new(bounds: Bounds) -> Self {
        Self {
            bounds,
            open: Mutex::default(),
        }
    }

    /// The open ones of living connections. One whose time is over holds nothing any more, but its name stays taken: a
    /// later note must never begin a new, smaller transaction that the sender takes for the old one.
    fn living(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Open>> {
        let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.retain(|_, o| o.of.strong_count() > 0);
        for o in open.values_mut() {
            if self.lapsed(o) {
                o.items.clear();
            }
        }
        open
    }

    fn lapsed(&self, open: &Open) -> bool {
        open.since.elapsed() >= Duration::from_secs(self.bounds.seconds)
    }

    /// Notes `item` under `name` for `from`; the first note makes `from` the owner.
    pub(crate) fn note(&self, name: &str, from: &Connection, item: Item) -> Result<(), Refusal> {
        let full = || refusal("refused", 409, "too-many-packages");
        let mut open = self.living();
        if let Some(there) = open.get_mut(name) {
            if !Weak::ptr_eq(&there.of, &Arc::downgrade(&from.0)) {
                return Err(not_yours());
            }
            if self.lapsed(there) {
                return Err(over());
            }
            if there.items.iter().any(|i| i.record == item.record) {
                return Err(refusal("refused", 409, "package-twice"));
            }
            if there.items.len() >= self.bounds.packages {
                return Err(full());
            }
            there.items.push(item);
            return Ok(());
        }
        if self.bounds.packages == 0 {
            return Err(full());
        }
        if open.len() >= self.bounds.open {
            return Err(refusal("refused", 409, "too-many-transactions"));
        }
        let new = Open {
            of: Arc::downgrade(&from.0),
            since: Instant::now(),
            items: vec![item],
        };
        open.insert(name.to_owned(), new);
        Ok(())
    }

    /// Hands out what is noted under `name` and forgets it, only to its owner.
    pub(crate) fn take(&self, name: &str, from: &Connection) -> Result<Vec<Item>, Refusal> {
        let mut open = self.living();
        let there = open
            .get(name)
            .ok_or_else(|| refusal("not-found", 404, "no-transaction"))?;
        if !Weak::ptr_eq(&there.of, &Arc::downgrade(&from.0)) {
            return Err(not_yours());
        }
        match open.remove(name) {
            Some(taken) if !self.lapsed(&taken) => Ok(taken.items),
            _ => Err(over()),
        }
    }
}
