use masonry::kurbo::Point;
use wi_xilem::{
    graph::{Checked, Edge, Graph, NodeStyle, Port},
    view::{graph_editor, graph_editor_modals},
};
use xilem::{
    view::{button, flex_row, label, zstack},
    winit::dpi::LogicalSize,
    EventLoop, WidgetView, WindowOptions, Xilem,
};

#[derive(Debug, Clone, Copy)]
enum NodeKind {
    Add,
    Sub,
    Zero,
    One,
}

impl NodeKind {
    fn inputs(self) -> &'static [&'static str] {
        match self {
            Self::Add => &["lhs", "rhs"],
            Self::Sub => &["lhs", "rhs"],
            Self::Zero => &[],
            Self::One => &[],
        }
    }

    fn outputs(self) -> &'static [&'static str] {
        match self {
            Self::Add => &["sum"],
            Self::Sub => &["diff"],
            Self::Zero => &["val"],
            Self::One => &["val"],
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Zero => "0",
            Self::One => "1",
        }
    }

    fn style(self) -> NodeStyle {
        match self {
            Self::Add | Self::Sub => NodeStyle::Medium,
            Self::Zero | Self::One => NodeStyle::Small,
        }
    }
}

#[derive(Debug, Clone)]
struct Node {
    position: Point,
    kind: NodeKind,
}

impl wi_xilem::graph::Node for Node {
    type Icon = ();
    type PortShape = ();
    type Prototype = NodeKind;
    type Widget = ();

    fn create(kind: Self::Prototype, position: Point) -> Self { Self { position, kind } }

    #[inline]
    fn in_arity(&self) -> u16 {
        self.kind
            .inputs()
            .len()
            .try_into()
            .unwrap_or_else(|_| unreachable!())
    }

    #[inline]
    fn out_arity(&self) -> u16 {
        self.kind
            .outputs()
            .len()
            .try_into()
            .unwrap_or_else(|_| unreachable!())
    }

    #[inline]
    fn in_port(
        &self,
        index: u16,
    ) -> Port<'_, Self::PortShape, wi_xilem::graph::InputLabel<'_, Self::Widget>> {
        Port {
            name: self.kind.inputs()[usize::from(index)].into(),
            ..Port::default()
        }
    }

    #[inline]
    fn out_port(&self, index: u16) -> Port<'_, Self::PortShape, wi_xilem::graph::OutputLabel<'_>> {
        Port {
            name: self.kind.outputs()[usize::from(index)].into(),
            ..Port::default()
        }
    }

    #[inline]
    fn name(&self) -> std::borrow::Cow<'_, str> { self.kind.name().into() }

    #[inline]
    fn position(&self) -> Point { self.position }

    #[inline]
    fn position_mut(&mut self) -> Option<&mut Point> { Some(&mut self.position) }

    #[inline]
    fn style(&self) -> NodeStyle { self.kind.style() }
}

struct State {
    graph: Checked<Graph<Node>>,
}

fn app_logic(_: &mut State) -> impl WidgetView<State> + use<> {
    graph_editor_modals(|state: &mut State, params, mut modal| {
        zstack((
            graph_editor(state.graph.clone(), params, |s: &mut State, g, _| {
                s.graph = g;
            }),
            modal.want_node_prototype().map(|m| {
                flex_row((
                    button(label("Add"), move |_| m.respond(Some(NodeKind::Add))),
                    button(label("Subtract"), move |_| m.respond(Some(NodeKind::Sub))),
                    button(label("Zero"), move |_| m.respond(Some(NodeKind::Zero))),
                    button(label("One"), move |_| m.respond(Some(NodeKind::One))),
                    button(label("Cancel"), move |_| m.respond(None)),
                ))
            }),
        ))
    })
}

fn main() {
    let mut graph = Graph::<Node>::new();

    let a = graph.add_node(
        Node {
            kind: NodeKind::One,
            position: Point::new(0.0, 0.0),
        }
        .into(),
    );

    let b = graph.add_node(
        Node {
            kind: NodeKind::Add,
            position: Point::new(240.0, 0.0),
        }
        .into(),
    );

    let c = graph.add_node(
        Node {
            kind: NodeKind::Sub,
            position: Point::new(240.0, 72.0),
        }
        .into(),
    );

    graph.add_edge(a, b, Edge {
        from_port: 0,
        to_port: 0,
    });
    graph.add_edge(a, c, Edge {
        from_port: 0,
        to_port: 0,
    });
    graph.add_edge(a, c, Edge {
        from_port: 0,
        to_port: 1,
    });

    let app = Xilem::new_simple(
        State {
            graph: Checked::new(graph.into()),
        },
        app_logic,
        WindowOptions::new("fired")
            .with_min_inner_size(LogicalSize::new(525.0, 350.0))
            .with_initial_inner_size(LogicalSize::new(810.0, 540.0))
            .with_resizable(true),
    );
    app.run_in(EventLoop::with_user_event()).unwrap();
}
