use std::{borrow::Borrow, hash::Hash, ops::Deref};

use derive_where::derive_where;
use hashbrown::HashMap;

#[derive_where(Default; )]
#[derive(Debug)]
pub struct Memoize<T>(HashMap<T, ()>);

impl<T: Clone + Eq + Hash + Deref<Target: Eq + Hash + Into<T>> + Borrow<T::Target>> Memoize<T> {
    pub fn memoize(&mut self, val: T::Target) -> T {
        self.0
            .raw_entry_mut()
            .from_key(&val)
            .or_insert_with(|| (val.into(), ()))
            .0
            .clone()
    }

    pub fn memoize_ref<Q: Eq + Hash + ToOwned<Owned = T::Target> + ?Sized>(
        &mut self,
        val: &Q,
    ) -> T
    where
        T: Borrow<Q>,
    {
        self.0
            .raw_entry_mut()
            .from_key(val)
            .or_insert_with(|| (val.to_owned().into(), ()))
            .0
            .clone()
    }
}
