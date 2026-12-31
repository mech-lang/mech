//! Evidence for fixed producer delays. These bounds account for logical
//! payloads only. Physical reservations have independent costs.

use std::collections::VecDeque;
use std::sync::Arc;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum History {
    Fixed { producer: String, lag: u64 },
    Unknown,
}

impl History {
    pub fn fixed(producer: &str, lag: u64) -> Self {
        Self::Fixed {
            producer: producer.into(),
            lag,
        }
    }

    /// A delay of a delayed sample counts both sets of producer updates.
    pub fn delayed_by(&self, next: &Self) -> Self {
        self.combine(next, u64::checked_add)
    }

    /// Independent consumers of the same producer share retained rows.
    pub fn shared_with(&self, other: &Self) -> Self {
        self.combine(other, |a, b| Some(a.max(b)))
    }

    fn combine(&self, other: &Self, combine: impl FnOnce(u64, u64) -> Option<u64>) -> Self {
        match (self, other) {
            (
                Self::Fixed { producer, lag },
                Self::Fixed {
                    producer: clock,
                    lag: rhs,
                },
            ) if producer == clock => {
                combine(*lag, *rhs).map_or(Self::Unknown, |lag| Self::fixed(producer, lag))
            }
            _ => Self::Unknown,
        }
    }

    pub fn payload_bytes(&self, capacity: Option<u64>, element_bytes: u64) -> Option<u64> {
        let Self::Fixed { lag, .. } = self else {
            return None;
        };
        lag.checked_add(1)?
            .checked_mul(capacity?)?
            .checked_mul(element_bytes)
    }

    /// Only an established finite lookback justifies bounded history storage.
    pub fn rows<T>(&self, capacity: usize) -> Result<Rows<T>, String> {
        let Self::Fixed { producer, lag } = self else {
            return Err("no finite history evidence".into());
        };
        let slots = usize::try_from(*lag)
            .ok()
            .and_then(|n| n.checked_add(1))
            .ok_or("history size overflow")?;
        Ok(Rows {
            producer: producer.clone(),
            capacity,
            slots,
            samples: VecDeque::new(),
        })
    }
}

/// Byte estimates or limits per category. Unknown costs must never count as zero.
/// In particular a bound on sends says nothing about their byte lengths.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TurnBytes {
    pub retained: Option<u64>,
    pub pending_output: Option<u64>,
    pub snapshots: Option<u64>,
    pub readers: Option<u64>,
    pub scratch: Option<u64>,
    pub metadata: Option<u64>,
    pub queued_effects: Option<u64>,
}

impl TurnBytes {
    fn components(self) -> [Option<u64>; 7] {
        [
            self.retained,
            self.pending_output,
            self.snapshots,
            self.readers,
            self.scratch,
            self.metadata,
            self.queued_effects,
        ]
    }

    pub fn total(self) -> Option<u64> {
        self.components()
            .into_iter()
            .try_fold(0u64, |sum, x| sum.checked_add(x?))
    }

    pub fn fits(self, limits: Self) -> Option<bool> {
        let mut result = Some(true);
        for (usage, limit) in self.components().into_iter().zip(limits.components()) {
            match (usage, limit) {
                (Some(n), Some(limit)) if n > limit => return Some(false),
                (Some(_), Some(_)) => (),
                _ => result = None,
            }
        }
        result
    }
}

/// A timestamp provided by the host. Event counts alone do not measure age.
#[derive(Clone, Debug)]
pub struct Timestamp {
    pub clock: String,
    pub ticks: u64,
}

#[derive(Clone)]
struct Sample<T> {
    row: Arc<[T]>,
    at: Option<Timestamp>,
}

/// Retained rows are immutable. A proposed update borrows the previous rows
/// through shared storage, keeping the committed version available for abort.
#[derive(Clone)]
pub struct Rows<T> {
    producer: String,
    capacity: usize,
    slots: usize,
    samples: VecDeque<Sample<T>>,
}

pub struct PendingRows<T> {
    next: Rows<T>,
    updated: bool,
}

impl<T: Clone> Rows<T> {
    pub fn propose(
        &self,
        event: &str,
        row: Option<Vec<T>>,
        at: Option<Timestamp>,
    ) -> Result<PendingRows<T>, String> {
        if row.is_some() && event != self.producer {
            return Err(format!("no {} update on a {event} turn", self.producer));
        }
        if row.is_none() && at.is_some() {
            return Err("timestamp without a producer update".into());
        }
        let mut next = self.clone();
        let updated = row.is_some();
        if let Some(row) = row {
            if row.len() > self.capacity {
                return Err(format!(
                    "{} exceeds row capacity {}",
                    row.len(),
                    self.capacity
                ));
            }
            if next.samples.len() == self.slots {
                next.samples.pop_back();
            }
            next.samples.push_front(Sample {
                row: row.into(),
                at,
            });
        }
        Ok(PendingRows { next, updated })
    }
}

impl<T> PendingRows<T> {
    pub fn fresh(&self) -> Result<&[T], String> {
        if self.updated {
            Ok(&self.next.samples[0].row)
        } else {
            Err(format!("{} did not update this turn", self.next.producer))
        }
    }

    /// Delay zero is a held sample. Handle absence explicitly at startup.
    pub fn held(&self, delay: usize) -> Option<&[T]> {
        self.next
            .samples
            .get(delay)
            .map(|sample| sample.row.as_ref())
    }

    pub fn age(&self, delay: usize, now: &Timestamp) -> Option<u64> {
        let then = self.next.samples.get(delay)?.at.as_ref()?;
        if then.clock != now.clock {
            return None;
        }
        now.ticks.checked_sub(then.ticks)
    }

    /// Use this value as the successor passed to Turn::commit.
    pub fn successor(self) -> Rows<T> {
        self.next
    }
}
