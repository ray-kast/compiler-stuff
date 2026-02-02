use std::{fmt, sync::Arc};

use derive_where::derive_where;

use super::{EClass, EGraphRead, ENodeOp};
use crate::{egraph::EqUnionFind, union_find::NoNode};

// TODO: probably memoize this rather than use Arc
#[derive_where(Clone, PartialEq, Eq, PartialOrd, Ord, Hash; )]
pub struct ENode<F: ?Sized, C: ?Sized>(ENodeOp<F>, Arc<[EClass<C>]>);

impl<F: ?Sized, C: ?Sized> ENode<F, C> {
    #[must_use]
    pub const fn new(op: ENodeOp<F>, args: Arc<[EClass<C>]>) -> Self { Self(op, args) }

    #[must_use]
    pub fn op(&self) -> ENodeOp<F> { self.0 }

    #[must_use]
    pub fn args(&self) -> &[EClass<C>] { &self.1 }

    pub fn classes_canonical(&self, uf: &EqUnionFind<C>) -> Result<bool, NoNode> {
        for &arg in &*self.1 {
            if arg != uf.find(arg)? {
                return Ok(false);
            }
        }

        Ok(true)
    }

    #[inline]
    pub fn is_canonical<G: EGraphRead<FuncSymbol = F, Class = C>>(
        &self,
        eg: &G,
    ) -> Result<bool, NoNode> {
        eg.is_canonical(self)
    }

    pub fn try_map_args<G: Fn(EClass<C>) -> Result<EClass<C>, E>, E>(
        &mut self,
        f: G,
    ) -> Result<bool, E> {
        enum State<'a, C: ?Sized> {
            Ref(&'a Arc<[EClass<C>]>),
            Mut(&'a mut [EClass<C>]),
        }

        let mut args = State::Ref(&self.1);
        for i in 0..self.1.len() {
            match args {
                State::Ref(a) => {
                    // SAFETY: i is bounded by self.1.len()
                    let arg = unsafe { a.get_unchecked(i) };
                    let root = f(*arg)?;
                    if root != *arg {
                        let args_mut = Arc::make_mut(&mut self.1);
                        // SAFETY: i is bounded by self.1.len()
                        *unsafe { args_mut.get_unchecked_mut(i) } = root;
                        args = State::Mut(args_mut);
                    }
                },
                State::Mut(ref mut m) => {
                    // SAFETY: i is bounded by self.1.len()
                    let arg = unsafe { m.get_unchecked_mut(i) };
                    *arg = f(*arg)?;
                },
            }
        }

        Ok(matches!(args, State::Mut(..)))
    }

    pub fn map_args<G: Fn(EClass<C>) -> EClass<C>>(&mut self, f: G) -> bool {
        let Ok(res) = self.try_map_args::<_, std::convert::Infallible>(|a| Ok(f(a)));
        res
    }

    pub fn canonicalize_classes(&mut self, uf: &EqUnionFind<C>) -> Result<bool, NoNode> {
        self.try_map_args(|a| uf.find(a))
    }

    #[inline]
    pub fn canonicalize<G: EGraphRead<FuncSymbol = F, Class = C>>(
        &mut self,
        eg: &G,
    ) -> Result<bool, NoNode> {
        eg.canonicalize(self)
    }

    #[inline]
    pub fn to_canonical<G: EGraphRead<FuncSymbol = F, Class = C>>(
        &self,
        eg: &G,
    ) -> Result<Self, NoNode> {
        let mut ret = self.clone();
        ret.canonicalize(eg).map(|_: bool| ret)
    }
}

impl<F: ?Sized, C: ?Sized> fmt::Debug for ENode<F, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        #[repr(transparent)]
        struct Args<'a, C: ?Sized>(&'a Arc<[EClass<C>]>);

        impl<C: ?Sized> fmt::Debug for Args<'_, C> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_list()
                    .entries(self.0.iter().map(|c| c.class()))
                    .finish()
            }
        }

        let Self(op, args) = self;
        f.debug_tuple("ENode")
            .field(&op.id())
            .field(&Args(args))
            .finish()
    }
}
