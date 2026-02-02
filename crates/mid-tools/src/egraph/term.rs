use super::ENode;
use crate::{
    egraph::{EClass, EGraphRead},
    term::{IntoTerms, Term},
};

impl<F: Eq, C> Term for ENode<F, C> {
    type Arg = EClass<C>;
    type Symbol = F;

    fn arity(&self) -> usize { self.args().len() }

    fn arg(&self, idx: usize) -> Option<Self::Arg> { self.args().get(idx).copied() }
}

impl<G: EGraphRead<FuncSymbol: Eq>> IntoTerms<G> for EClass<G::Class> {
    type Term = ENode<G::FuncSymbol, G::Class>;

    fn into_terms(self, cx: &G) -> impl Iterator<Item = Self::Term> { [todo!()].into_iter() }
}
