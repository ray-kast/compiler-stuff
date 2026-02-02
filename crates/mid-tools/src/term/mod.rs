pub trait IntoTerms<Cx>: Sized {
    type Term: Term;

    fn into_terms(self, cx: &Cx) -> impl Iterator<Item = Self::Term>;
}

pub trait TermSingleton<Cx>: IntoTerms<Cx> {
    fn into_term(self, cx: &Cx) -> Self::Term {
        let mut it = self.into_terms(cx);
        let term = it.next().unwrap();
        assert!(it.next().is_none(), "Term set must be a singleton");
        term
    }
}

pub trait Term {
    type Symbol: Eq;
    type Arg;

    fn arity(&self) -> usize;

    fn arg(&self, idx: usize) -> Option<Self::Arg>;
}

impl<Cx, T: Term> IntoTerms<Cx> for T {
    type Term = Self;

    #[inline]
    fn into_terms(self, _: &Cx) -> impl Iterator<Item = Self::Term> { [self].into_iter() }
}

impl<Cx, T: Term> TermSingleton<Cx> for T {
    #[inline]
    fn into_term(self, _: &Cx) -> Self::Term { self }
}

pub trait UniqueTerm<Cx>: Term<Arg: TermSingleton<Cx>> {}
