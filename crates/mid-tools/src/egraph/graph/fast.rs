use super::prelude::*;

#[derive_where(Debug; )]
#[derive_where(Clone; S)]
struct OpData<F, C, S> {
    nodes: HashSet<ClassId<ENode<F, C>>, S>,
}

impl<F, C, S> OpData<F, C, S> {
    #[inline]
    fn new(h: S) -> Self {
        Self {
            nodes: HashSet::with_hasher(h),
        }
    }
}

#[derive_where(Debug; )]
#[derive_where(Clone; S)]
struct EClassData<F, C, S> {
    parents: HashMap<ClassId<ENode<F, C>>, EClass<C>, S>,
}

impl<F, C, S> EClassData<F, C, S> {
    #[inline]
    fn new(h: S) -> Self {
        Self {
            parents: HashMap::with_hasher(h),
        }
    }
}

#[derive_where(Debug, Clone; )]
struct NodeData<F, C> {
    node: ENode<F, C>,
    class: EClass<C>,
}

impl<F, C> NodeData<F, C> {
    #[inline]
    fn new(node: ENode<F, C>, class: EClass<C>) -> Self { Self { node, class } }
}

macro_rules! new_hasher {
    ($self:expr) => {
        $self.node_congr_classes.hasher().clone()
    };
}

#[derive_where(Debug; F)]
#[derive_where(Default; S)]
#[derive_where(Clone; F, S)]
pub struct EGraph<F, C, S = hashbrown::DefaultHashBuilder> {
    eq_uf: EqUnionFind<C>,
    congr_uf: UnionFind<ENode<F, C>>,
    op_data: OpMap<F, OpData<F, C, S>>,
    class_data: HashMap<EClass<C>, EClassData<F, C, S>, S>,
    node_data: HashMap<ClassId<ENode<F, C>>, NodeData<F, C>, S>,
    node_congr_classes: HashMap<ENode<F, C>, ClassId<ENode<F, C>>, S>,
    poison: bool,
}

impl<F, C> EGraph<F, C> {
    #[inline]
    #[must_use]
    pub fn new() -> Self { Self::with_hasher(hashbrown::DefaultHashBuilder::default()) }
}

impl<F, C, S: Clone> EGraph<F, C, S> {
    #[must_use]
    pub fn with_hasher(h: S) -> Self {
        Self {
            eq_uf: EqUnionFind::new(),
            congr_uf: UnionFind::new(),
            op_data: OpMap::new(),
            class_data: HashMap::with_hasher(h.clone()),
            node_data: HashMap::with_hasher(h.clone()),
            node_congr_classes: HashMap::with_hasher(h),
            poison: false,
        }
    }
}

impl<F, C, S> EGraph<F, C, S> {
    #[inline]
    fn poison_check(&self) {
        assert!(!self.poison, "e-graph was poisoned!");
    }
}

impl<F, C, S: BuildHasher> From<EGraph<F, C, S>> for EGraphParts<F, C> {
    fn from(eg: EGraph<F, C, S>) -> Self {
        eg.poison_check();

        let EGraph {
            eq_uf,
            congr_uf: _,
            op_data: _,
            class_data: _,
            mut node_data,
            node_congr_classes,
            poison: _,
        } = eg;

        assert_eq!(node_congr_classes.len(), node_data.len());

        let node_classes = node_congr_classes
            .into_iter()
            .map(|(k, v)| (k, eq_uf.find(node_data.remove(&v).unwrap().class).unwrap()))
            .collect();

        EGraphParts {
            uf: eq_uf,
            node_classes,
        }
    }
}

impl<F: Eq + Hash, C, S: Clone + BuildHasher> EGraphCore for EGraph<F, C, S> {
    type Class = C;
    type FuncSymbol = F;

    #[inline]
    fn atomize(&mut self, op: Self::FuncSymbol) -> ENodeOp<Self::FuncSymbol> {
        self.op_data
            .atomize(op, || OpData::new(new_hasher!(self)))
            .0
    }

    #[inline]
    fn get_op(&self, op: ENodeOp<Self::FuncSymbol>) -> Option<&Self::FuncSymbol> {
        self.op_data.get(op)
    }

    fn add(&mut self, mut node: ENode<F, C>) -> Result<EClass<C>, NoNode> {
        node.canonicalize_classes(&self.eq_uf)?;

        if let Some(c) = self.node_congr_classes.get(&node) {
            return Ok(self.node_data.get(c).unwrap().class);
        }

        let eq_class = self.eq_uf.add();
        let congr_class = self.congr_uf.add();

        assert!(self
            .node_data
            .insert(congr_class, NodeData::new(node.clone(), eq_class))
            .is_none());
        assert!(self
            .class_data
            .insert(eq_class, EClassData::new(new_hasher!(self)))
            .is_none());

        for &arg in node.args() {
            assert!(self
                .class_data
                .get_mut(&arg)
                .unwrap()
                .parents
                .insert(congr_class, eq_class)
                .is_none_or(|c| eq_class == c));
        }

        assert!(self.node_congr_classes.insert(node, congr_class).is_none());

        Ok(eq_class)
    }
}

impl<F: Eq + Hash, C, S: Clone + BuildHasher> EGraphRead for EGraph<F, C, S> {
    type Hasher = S;

    #[inline]
    fn find(&self, class: EClass<C>) -> Result<EClass<C>, NoNode> {
        self.poison_check();
        self.eq_uf.find(class)
    }

    #[inline]
    fn canonicalize(&self, node: &mut ENode<F, C>) -> Result<bool, NoNode> {
        self.poison_check();
        node.canonicalize_classes(&self.eq_uf)
    }

    #[inline]
    fn is_canonical(&self, node: &ENode<F, C>) -> Result<bool, NoNode> {
        self.poison_check();
        node.classes_canonical(&self.eq_uf)
    }

    fn class_nodes(&self) -> ClassNodes<'_, Self, S> {
        self.poison_check();

        self.node_data.values().fold(
            HashMap::with_capacity_and_hasher(self.node_data.len(), new_hasher!(self)),
            |mut m, d| {
                assert!(m
                    .entry(self.eq_uf.find(d.class).unwrap())
                    .or_insert_with(|| HashSet::with_hasher(new_hasher!(self)))
                    .insert(&d.node));
                m
            },
        )
    }

    #[inline]
    fn dot<M: trace::dot::Formatter<F>>(&self, f: M) -> dot::Graph<'static> {
        self.poison_check();
        trace::dot_graph(f, &self.op_data, self.class_nodes())
    }
}

impl<F: Eq + Hash, C, S: Clone + BuildHasher> EGraphUpgradeTrace for EGraph<F, C, S> {
    type WriteRef<'a, T: EGraphTrace<F, C>>
        = EGraphMut<'a, F, C, T, S>
    where Self: 'a;

    fn write_trace<T: EGraphTrace<F, C>>(&mut self, tracer: T) -> Self::WriteRef<'_, T> {
        self.poison_check();
        self.poison = true;

        let h = new_hasher!(self);
        EGraphMut {
            eg: self,
            dirty: HashMap::with_hasher(h),
            tracer,
        }
    }
}

type DirtySet<C, S> = HashMap<EClass<C>, HashSet<EClass<C>, S>, S>;

#[derive_where(Debug; F, T)]
pub struct EGraphMut<'a, F: Eq + Hash, C, T: EGraphTrace<F, C>, S: Clone + BuildHasher> {
    eg: &'a mut EGraph<F, C, S>,
    dirty: DirtySet<C, S>,
    tracer: T,
}

impl<F: Eq + Hash, C, T: EGraphTrace<F, C>, S: Clone + BuildHasher> Drop
    for EGraphMut<'_, F, C, T, S>
{
    fn drop(&mut self) {
        self.rebuild();
        self.eg.poison = false;
    }
}

trait ExpectInvariant<T> {
    fn expect_invariant(self, msg: &str) -> T;

    fn expect_none_invariant(self, msg: &str);
}

#[cfg(any(test, feature = "test"))]
impl<T> ExpectInvariant<T> for Option<T> {
    #[inline]
    fn expect_invariant(self, msg: &str) -> T { self.expect(msg) }

    #[inline]
    fn expect_none_invariant(self, msg: &str) {
        assert!(self.is_none(), "{msg}");
    }
}

#[cfg(any(test, feature = "test"))]
impl<T, E> ExpectInvariant<T> for Result<T, E> {
    #[inline]
    fn expect_invariant(self, msg: &str) -> T { self.unwrap_or_else(|_| panic!("{msg}")) }

    #[inline]
    fn expect_none_invariant(self, msg: &str) {
        assert!(self.is_err(), "{msg}");
    }
}

#[cfg(not(any(test, feature = "test")))]
impl<T> ExpectInvariant<T> for Option<T> {
    #[inline]
    fn expect_invariant(self, _: &str) -> T { self.unwrap_or_else(|| unreachable!()) }

    #[inline]
    fn expect_none_invariant(self, _: &str) {
        if self.is_some() {
            unreachable!();
        }
    }
}

#[cfg(not(any(test, feature = "test")))]
impl<T, E> ExpectInvariant<T> for Result<T, E> {
    #[inline]
    fn expect_invariant(self, _: &str) -> T { self.unwrap_or_else(|_| unreachable!()) }

    #[inline]
    fn expect_none_invariant(self, _: &str) {
        if self.is_ok() {
            unreachable!();
        }
    }
}

macro_rules! invariant {
    ($($tt:tt)*) => {
        #[cfg(any(test, feature = "test"))]
        { panic!($($tt)*) }

        #[cfg(not(any(test, feature = "test")))]
        { unreachable!() }
    };
}

impl<F: Eq + Hash, C, T: EGraphTrace<F, C>, S: Clone + BuildHasher> EGraphCore
    for EGraphMut<'_, F, C, T, S>
{
    type Class = C;
    type FuncSymbol = F;

    #[inline]
    fn atomize(&mut self, op: Self::FuncSymbol) -> ENodeOp<Self::FuncSymbol> { self.eg.atomize(op) }

    #[inline]
    fn get_op(&self, op: ENodeOp<Self::FuncSymbol>) -> Option<&Self::FuncSymbol> {
        self.eg.get_op(op)
    }

    #[inline]
    fn add(&mut self, node: ENode<F, C>) -> Result<EClass<C>, NoNode> { self.eg.add(node) }
}

impl<F: Eq + Hash, C, T: EGraphTrace<F, C>, S: Clone + BuildHasher> EGraphWrite
    for EGraphMut<'_, F, C, T, S>
{
    fn merge(&mut self, a: EClass<C>, b: EClass<C>) -> Result<Unioned<C>, NoNode> {
        let union = self.eg.eq_uf.union(a, b)?;

        if let Some(other) = union.unioned {
            self.dirty
                .entry(union.root)
                .or_insert_with(|| HashSet::with_hasher(new_hasher!(self.eg)))
                .insert(other);
        }

        Ok(union)
    }
}

impl<F: Eq + Hash, C, T: EGraphTrace<F, C>, S: Clone + BuildHasher> EGraphMut<'_, F, C, T, S> {
    fn trace<G: FnOnce() -> I, I: IntoIterator<Item = EClass<C>>>(&mut self, current: G) {
        self.tracer.graph(|g| {
            let mut nodes = trace::snapshot_graph(
                g,
                &self.eg.op_data,
                self.eg.node_data.values().fold(
                    HashMap::with_hasher(new_hasher!(self.eg)),
                    |mut m: HashMap<_, HashSet<_, _>, _>, d| {
                        assert!(m
                            .entry(self.eg.eq_uf.find(d.class).unwrap())
                            .or_insert_with(|| HashSet::with_hasher(new_hasher!(self.eg)))
                            .insert(&d.node));
                        m
                    },
                ),
            );

            let mut seen = HashSet::with_hasher(new_hasher!(self.eg));
            for class in current() {
                let data = self.eg.class_data.get(&class).unwrap();
                for (&parent, &par_id) in &data.parents {
                    let parent = self.eg.congr_uf.find(parent).unwrap();
                    let par_id = self.eg.eq_uf.find(par_id).unwrap();

                    if !seen.insert((class, parent, par_id)) {
                        continue;
                    }

                    for class in [class, par_id] {
                        nodes
                            .class_reps
                            .entry(class)
                            .or_insert_with(|| g.equiv_class(class).id().clone());
                    }

                    g.parent_edge(
                        nodes.class_reps.get(&class).unwrap(),
                        nodes
                            .node_ids
                            .get(&self.eg.node_data.get(&parent).unwrap().node)
                            .unwrap(),
                        Some(nodes.class_reps.get(&par_id).unwrap()),
                        Some(&format!("{}-{}", class.class().id(), parent.id())),
                    );
                }
            }

            // let mut uf = g.union_find("congruence");
            // let mut congr_ids = BTreeMap::new();

            // for id in self.congr_uf.classes() {
            //     let class = uf.class(format_args!("{}", id.id()));
            //     congr_ids.insert(id, class.id().clone());
            // }

            // for class in self.congr_uf.classes() {
            //     uf.parent(
            //         congr_ids.get(&class).unwrap(),
            //         congr_ids
            //             .get(&self.congr_uf.parent(class).unwrap())
            //             .unwrap(),
            //     );
            // }

            // for (node, class) in &self.node_congr_classes {
            //     uf.link_to_node(
            //         congr_ids.get(class).unwrap(),
            //         nodes.node_ids.get(&node).unwrap(),
            //     );
            // }

            // for class in current() {
            //     let data = self.class_data.get(&class).unwrap();
            //     for (parent, par_id) in &data.parents {
            //         uf.link_from_graph_class(
            //             nodes.class_reps.get(&class).unwrap(),
            //             congr_ids.get(parent).unwrap(),
            //         );
            //     }
            // }
        });
    }

    fn rebuild(&mut self) {
        let mut q = DirtySet::with_capacity_and_hasher(self.dirty.len(), new_hasher!(self.eg));
        while !self.dirty.is_empty() {
            #[cfg(any(test, feature = "test"))]
            {
                assert!(q.is_empty());
            }

            for (root, unioned) in self.dirty.drain() {
                let root = self
                    .eg
                    .eq_uf
                    .find(root)
                    .expect_invariant("Invalid root repair class");

                q.entry(root)
                    .or_insert_with(|| {
                        HashSet::with_capacity_and_hasher(unioned.len(), new_hasher!(self.eg))
                    })
                    .extend(unioned);
            }

            for (c, o) in q.drain() {
                self.repair(c, o);
                // TODO: print remaining values in q?
                self.tracer.hl_merges(
                    self.dirty
                        .iter()
                        .flat_map(|(&l, r)| r.iter().map(move |&r| (l, r))),
                );
            }
        }

        self.assert_invariants();
    }

    #[allow(clippy::too_many_lines, reason = "its just that complicated")]
    fn repair(&mut self, root: EClass<C>, unioned: HashSet<EClass<C>, S>) {
        use hashbrown::hash_map::Entry;

        self.trace(|| [root].into_iter().chain(unioned.iter().copied()));
        self.tracer.hl_class(root);
        self.tracer.hl_classes(unioned.iter().copied());

        let merged_data: Vec<_> = unioned
            .into_iter()
            .map(|c| {
                self.eg
                    .class_data
                    .remove(&c)
                    .expect_invariant("Missing data for merged repair class")
            })
            .collect();

        let h = new_hasher!(self.eg);
        let root_data = self
            .eg
            .class_data
            .get_mut(&root)
            .expect_invariant("Missing data for root repair class");

        let mut new_parents = HashMap::with_capacity_and_hasher(root_data.parents.len(), h);
        let mut to_merge = vec![];
        for (old_congr_class, old_eq_class) in merged_data
            .into_iter()
            .flat_map(|EClassData { parents }| parents)
            .chain(root_data.parents.drain())
        {
            let old_congr_class = self
                .eg
                .congr_uf
                .find(old_congr_class)
                .expect_invariant("Invalid parent ID in repair class");

            let Entry::Occupied(mut old_par) = self.eg.node_data.entry(old_congr_class) else {
                invariant!("Missing node data for repair class parent");
            };

            let mut new_par = old_par.get().node.clone();
            let was_not_canon = new_par
                .canonicalize_classes(&self.eg.eq_uf)
                .expect_invariant("Invalid resolved parent in repair class");

            let new_congr_class;
            let new_par_data;
            if was_not_canon {
                let old_par = old_par.remove();

                new_congr_class =
                    if let Some(other_congr_class) = self.eg.node_congr_classes.remove(&new_par) {
                        self.eg
                            .node_data
                            .remove(
                                &self
                                    .eg
                                    .congr_uf
                                    .find(other_congr_class)
                                    .expect_invariant("Invalid existing ID for updated parent"),
                            )
                            .expect_invariant("Missing data for updated parent");

                        let UfUnioned { root, unioned } = self
                            .eg
                            .congr_uf
                            .union(other_congr_class, old_congr_class)
                            .expect_invariant("Unable to union updated parent IDs");

                        if let Some(unioned) = unioned
                            && let Some(class) = new_parents.remove(&unioned)
                        {
                            new_parents.insert(root, class);
                        }

                        root
                    } else {
                        old_congr_class
                    };

                self.eg
                    .node_congr_classes
                    .remove(&old_par.node)
                    .expect_invariant("Invalid previous parent for update");
                self.eg
                    .node_congr_classes
                    .insert(new_par.clone(), new_congr_class)
                    .expect_none_invariant("Updated parent collided when storing ID");

                let Entry::Vacant(v) = self.eg.node_data.entry(new_congr_class) else {
                    invariant!("Missing node data for updated parent");
                };

                new_par_data = v.insert(NodeData::new(new_par.clone(), old_eq_class));
            } else {
                new_congr_class = old_congr_class;
                new_par_data = old_par.get_mut();
            }

            let new_eq_class = self
                .eg
                .eq_uf
                .find(old_eq_class)
                .expect_invariant("Invalid equivalence class for repair");

            match new_parents.entry(new_congr_class) {
                Entry::Vacant(v) => {
                    v.insert(new_eq_class);
                    new_par_data.class = new_eq_class;
                },
                Entry::Occupied(mut o) => {
                    to_merge.push((o.insert(new_eq_class), new_eq_class));
                },
            }
        }

        if !mem::replace(&mut root_data.parents, new_parents).is_empty() {
            invariant!("Root parent list was not fully drained");
        }

        self.trace(|| [root]);
        self.tracer.hl_class(root);

        for (a, b) in to_merge {
            self.merge(a, b)
                .expect_invariant("Unable to perform upward merge");
        }
    }

    #[cfg(not(any(test, feature = "test")))]
    #[inline]
    fn assert_invariants(&self) { let _ = self; }

    #[cfg(any(test, feature = "test"))]
    fn assert_invariants(&self) {
        assert_eq!(
            self.eg.node_data.len(),
            self.eg.node_congr_classes.len(),
            "Length mismatch between node_data vs. node_congr_classes"
        );

        for (node, &congr_class) in &self.eg.node_congr_classes {
            assert!(*node == self.eg.node_data.get(&congr_class).unwrap().node);
            assert!(node.classes_canonical(&self.eg.eq_uf).unwrap());

            let root = self.eg.congr_uf.find(congr_class).unwrap();
            for arg in node.args() {
                assert!(self
                    .eg
                    .class_data
                    .get(arg)
                    .unwrap()
                    .parents
                    .keys()
                    .any(|&c| self.eg.congr_uf.find(c).unwrap() == root));
            }
        }

        for &congr_class in self.eg.node_data.keys() {
            assert_eq!(
                congr_class,
                self.eg.congr_uf.find(congr_class).unwrap(),
                "Congruence class was not canonical"
            );
        }

        for congr_root in self.eg.congr_uf.roots() {
            assert!(self.eg.node_data.contains_key(&congr_root));
        }

        for eq_root in self.eg.eq_uf.roots() {
            assert!(self.eg.class_data.contains_key(&eq_root));
        }

        for (&eq_class, EClassData { parents }) in &self.eg.class_data {
            assert_eq!(
                eq_class,
                self.eg.eq_uf.find(eq_class).unwrap(),
                "Equivalence class was not canonical"
            );

            let mut seen = HashMap::with_hasher(new_hasher!(self.eg));
            for (&congr_class, &eq_class) in parents {
                let congr_class = self.eg.congr_uf.find(congr_class).unwrap();
                let eq_class = self.eg.eq_uf.find(eq_class).unwrap();

                assert_eq!(
                    eq_class,
                    self.eg
                        .eq_uf
                        .find(self.eg.node_data.get(&congr_class).unwrap().class)
                        .unwrap(),
                    "Node parent class is different than registered node class"
                );

                if let Some(&other_eq_class) = seen.get(&congr_class) {
                    assert_eq!(
                        other_eq_class, eq_class,
                        "Class referents canonicalize to multiple duplicate classes"
                    );
                } else {
                    seen.insert(congr_class, eq_class);
                }
            }
        }
    }
}
