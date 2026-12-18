use std::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    sync::Arc,
};

use sum_tree::{ContextLessSummary, Item, KeyedItem};

/// An identifier for a position in a ordered collection.
///
/// Allows prepending and appending without needing to renumber existing locators
/// using `Locator::between(lhs, rhs)`.
///
/// The initial location for a collection should be `Locator::between(Locator::min(), Locator::max())`,
/// leaving room for items to be inserted before and after it.
#[derive(Clone, Debug)]
pub enum Locator {
    Empty,
    Point(u64),
    Pair(u64, u64),
    Range(Arc<[u64]>),
}

impl Locator {
    const fn from_value(lo: u64) -> Self {
        Self::Point(lo)
    }

    fn from_vec(vec: Vec<u64>) -> Self {
        if vec.is_empty() {
            Self::Empty
        } else if vec.len() == 1 {
            Self::Point(vec[0])
        } else if vec.len() == 2 {
            Self::Pair(vec[0], vec[1])
        } else {
            Self::Range(Arc::from(vec))
        }
    }

    pub const fn min() -> Self {
        Self::from_value(u64::MIN)
    }

    pub const fn max() -> Self {
        Self::from_value(u64::MAX)
    }

    pub const fn min_ref() -> &'static Self {
        const { &Self::min() }
    }

    pub const fn max_ref() -> &'static Self {
        const { &Self::max() }
    }

    pub fn assign(&mut self, other: &Self) {
        *self = other.clone();
    }

    pub fn between(lhs: &Self, rhs: &Self) -> Self {
        debug_assert!(lhs < rhs, "lhs must be < rhs");

        let mut lhs_iter = lhs.iter().copied();
        let mut rhs_iter = rhs.iter().copied();

        let lhs = lhs_iter.next().unwrap_or(0);
        let rhs = rhs_iter.next().unwrap_or(u64::MAX);

        let mut mid = lhs + ((rhs.saturating_sub(lhs)) >> 48);
        if mid == 0 && rhs > 1 {
            mid = 1;
        }

        if mid > lhs {
            return Self::from_value(mid);
        }

        let mut location = Vec::with_capacity(4);
        location.push(mid);

        loop {
            let lhs = lhs_iter.next().unwrap_or(0);
            let rhs = rhs_iter.next().unwrap_or(u64::MAX);

            let mut mid = lhs + ((rhs.saturating_sub(lhs)) >> 48);
            if mid == 0 && rhs > 1 {
                mid = 1;
            }
            location.push(mid);

            if mid > lhs {
                break;
            }
        }

        Self::from_vec(location)
    }

    fn iter(&self) -> impl Iterator<Item = &u64> {
        let (a, b, c) = match self {
            Locator::Empty => (None, None, [].as_slice()),
            Locator::Point(p) => (Some(p), None, [].as_slice()),
            Locator::Pair(lo, hi) => (Some(lo), Some(hi), [].as_slice()),
            Locator::Range(items) => (None, None, items.as_ref()),
        };
        a.into_iter().chain(b).chain(c.iter())
    }

    pub fn len(&self) -> usize {
        match self {
            Locator::Empty => 0,
            Locator::Point(_) => 1,
            Locator::Pair(_, _) => 2,
            Locator::Range(items) => items.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Locator::Empty)
    }
}

impl Default for Locator {
    fn default() -> Self {
        Self::min()
    }
}

impl Ord for Locator {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Locator::Point(a), Locator::Point(b)) => a.cmp(b),
            (Locator::Pair(a1, a2), Locator::Pair(b1, b2)) => (a1, a2).cmp(&(b1, b2)),
            (Locator::Range(a), Locator::Range(b)) if Arc::ptr_eq(a, b) => Ordering::Equal,
            _ => self.iter().cmp(other.iter()),
        }
    }
}

impl PartialOrd for Locator {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Locator {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Locator {}

impl Hash for Locator {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.len().hash(state);
        for item in self.iter() {
            item.hash(state);
        }
    }
}

impl Item for Locator {
    type Summary = Locator;

    fn summary(&self, _cx: ()) -> Self::Summary {
        self.clone()
    }
}

impl KeyedItem for Locator {
    type Key = Locator;

    fn key(&self) -> Self::Key {
        self.clone()
    }
}

impl ContextLessSummary for Locator {
    fn zero() -> Self {
        Default::default()
    }

    fn add_summary(&mut self, summary: &Self) {
        self.assign(summary);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::prelude::*;
    use std::mem;

    #[gpui::test(iterations = 100)]
    fn test_locators(mut rng: StdRng) {
        let mut lhs = Default::default();
        let mut rhs = Default::default();
        while lhs == rhs {
            lhs = Locator::from_vec(
                (0..rng.random_range(1..=5))
                    .map(|_| rng.random_range(0..=100))
                    .collect(),
            );
            rhs = Locator::from_vec(
                (0..rng.random_range(1..=5))
                    .map(|_| rng.random_range(0..=100))
                    .collect(),
            );
        }

        if lhs > rhs {
            mem::swap(&mut lhs, &mut rhs);
        }

        let middle = Locator::between(&lhs, &rhs);
        assert!(middle > lhs);
        assert!(middle < rhs);
        for ix in 0..middle.len() - 1 {
            assert!(
                middle.iter().nth(ix).unwrap() == lhs.iter().nth(ix).unwrap_or(&0)
                    || middle.iter().nth(ix).unwrap() == rhs.iter().nth(ix).unwrap_or(&0)
            );
        }
    }
}
