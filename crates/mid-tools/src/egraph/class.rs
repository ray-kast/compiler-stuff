use std::fmt;

use derive_where::derive_where;

use crate::union_find::{disjoint_set, ClassId, NoNode, UnionFind};

#[derive_where(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash; )]
#[repr(transparent)]
pub struct EClass<C: ?Sized = ()>(ClassId<C>);

impl<C: ?Sized> EClass<C> {
    #[inline]
    pub(super) const fn new(id: ClassId<C>) -> Self { Self(id) }

    #[inline]
    #[must_use]
    pub const fn class(self) -> ClassId<C> { self.0 }
}

impl<C: ?Sized> fmt::Debug for EClass<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self(id) = self;
        f.debug_tuple("EClass").field(&id.id()).finish()
    }
}

impl<C: ?Sized> From<EClass<C>> for ClassId<C> {
    fn from(value: EClass<C>) -> Self {
        let EClass(i) = value;
        i
    }
}

#[derive_where(Default, Clone; )]
#[repr(transparent)]
pub struct EqUnionFind<C: ?Sized>(UnionFind<C>);

impl<C: ?Sized> fmt::Debug for EqUnionFind<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { fmt::Debug::fmt(&self.0, f) }
}

type ClassIter<I, C> = std::iter::Map<I, fn(ClassId<C>) -> EClass<C>>;

impl<C: ?Sized> EqUnionFind<C> {
    #[inline]
    pub(super) fn new() -> Self { Self(UnionFind::new()) }

    #[inline]
    pub(super) fn len(&self) -> usize { self.0.len() }

    #[inline]
    pub(super) fn find(&self, class: EClass<C>) -> Result<EClass<C>, NoNode> {
        self.0.find(class.class()).map(EClass::new)
    }

    #[inline]
    pub(super) fn classes(&self) -> ClassIter<crate::union_find::Classes<C>, C> {
        self.0.classes().map(EClass::new)
    }

    #[inline]
    pub(super) fn roots(&self) -> ClassIter<crate::union_find::Roots<'_, C>, C> {
        self.0.roots().map(EClass::new)
    }

    #[inline]
    #[must_use]
    pub(super) fn add(&mut self) -> EClass<C> { EClass::new(self.0.add()) }

    #[inline]
    pub(super) fn union(&mut self, a: EClass<C>, b: EClass<C>) -> Result<Unioned<C>, NoNode> {
        self.0
            .union(a.class(), b.class())
            .map(|u| u.map(EClass::new))
    }
}

pub type Unioned<C> = disjoint_set::Unioned<EClass<C>>;
