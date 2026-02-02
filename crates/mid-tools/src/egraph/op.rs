use std::{fmt, hash::Hash, marker::PhantomData};

use derive_where::derive_where;
use indexmap::{map::Entry, IndexMap};

use crate::egraph::trace::ReifyOp;

#[derive_where(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash; )]
#[repr(transparent)]
pub struct ENodeOp<F: ?Sized = ()>(usize, PhantomData<F>);

impl<F: ?Sized> ENodeOp<F> {
    #[inline]
    pub(super) const fn new(id: usize) -> Self { Self(id, PhantomData) }

    #[inline]
    #[must_use]
    pub const fn id(self) -> usize { self.0 }
}

impl<F: ?Sized> fmt::Debug for ENodeOp<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(id, PhantomData) = self;
        f.debug_tuple("ENodeOp").field(id).finish()
    }
}

impl<F: ?Sized> From<ENodeOp<F>> for usize {
    fn from(value: ENodeOp<F>) -> Self {
        let ENodeOp(i, PhantomData) = value;
        i
    }
}

#[derive(Debug, Clone)]
#[derive_where(Default; )]
#[derive_where(PartialEq; F: Eq + Hash, T)]
#[repr(transparent)]
pub(super) struct OpMap<F, T>(IndexMap<F, T>);

impl<F, T> OpMap<F, T> {
    pub fn new() -> Self { Self(IndexMap::new()) }
}

impl<F: Eq + Hash, T> OpMap<F, T> {
    pub fn atomize<V: FnOnce() -> T>(&mut self, op: F, value: V) -> (ENodeOp<F>, &mut T) {
        let entry = match self.0.entry(op) {
            Entry::Occupied(o) => o,
            Entry::Vacant(v) => v.insert_entry(value()),
        };

        (ENodeOp::new(entry.index()), entry.into_mut())
    }

    #[inline]
    pub fn get(&self, op: ENodeOp<F>) -> Option<&F> { self.0.get_index(op.id()).map(|(f, _)| f) }
}

impl<F, T> ReifyOp<F> for OpMap<F, T> {
    #[inline]
    fn reify(&self, op: ENodeOp<F>) -> &F {
        self.0
            .get_index(op.id())
            .unwrap_or_else(|| unreachable!())
            .0
    }
}
