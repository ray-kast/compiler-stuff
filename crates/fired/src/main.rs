use std::borrow::Cow;

use masonry::kurbo::Point;
use wi_xilem::{
    graph::{
        Checked, Edge, Graph, Label, Port, Ports, SmallStyle, StyleKind, WidgetLabel, WidgetNode,
        WidgetStyle,
    },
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
    fn name(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Zero => "0",
            Self::One => "1",
        }
    }

    fn style(self) -> StyleKind<'static, (), (), ()> {
        let label = Label {
            content: Some(
                match self {
                    NodeKind::Add => "+",
                    NodeKind::Sub => "-",
                    NodeKind::Zero => "0",
                    NodeKind::One => "1",
                }
                .into(),
            ),
            icon: None,
        };

        match self {
            Self::Add | Self::Sub => StyleKind::Small(SmallStyle {
                label,
                in_ports: Ports::Slice(
                    const {
                        &[
                            Port {
                                name: Cow::Borrowed("a"),
                                description: Cow::Borrowed(""),
                                shape: (),
                                label: (),
                            },
                            Port {
                                name: Cow::Borrowed("b"),
                                description: Cow::Borrowed(""),
                                shape: (),
                                label: (),
                            },
                        ]
                    },
                ),
                out_ports: Ports::Slice(
                    const {
                        &[Port {
                            name: Cow::Borrowed("result"),
                            description: Cow::Borrowed(""),
                            shape: (),
                            label: (),
                        }]
                    },
                ),
            }),
            Self::Zero | Self::One => StyleKind::Widget(WidgetStyle {
                in_port: None,
                out_port: Some(Port {
                    name: label.content.as_ref().unwrap().clone(),
                    description: "".into(),
                    shape: (),
                    label: (),
                }),
                label: WidgetLabel::Label(label),
            }),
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
    type Position = Point;
    type Prototype = NodeKind;
    type Widget = ();

    fn create(kind: Self::Prototype, position: Point) -> Self { Self { position, kind } }

    #[inline]
    fn name(&self) -> std::borrow::Cow<'_, str> { self.kind.name().into() }

    #[inline]
    fn description(&self) -> std::borrow::Cow<'_, str> { todo!() }

    #[inline]
    fn position(&self) -> Point { self.position }

    #[inline]
    fn position_mut(&mut self) -> Option<&mut Point> { Some(&mut self.position) }

    #[inline]
    fn style(&self) -> StyleKind<'_, Self::Icon, Self::PortShape, Self::Widget> {
        self.kind.style()
    }
}

impl WidgetNode for Node {}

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
