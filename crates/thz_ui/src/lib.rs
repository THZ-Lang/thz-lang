//! Modelo declarativo `TELA` / `.thzui` em Rust puro.
//!
//! Substitui a camada Swing + FlatLaf legada (`thz-gui-jvm`), oferecendo uma
//! árvore de componentes agnóstica de backend para renderização via `egui` + `wgpu`
//! no **ThrustIDE**.

/// Elemento declarativo de uma interface `.thzui`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiNode {
    Window {
        title: String,
        children: Vec<UiNode>,
    },
    Row {
        children: Vec<UiNode>,
    },
    Column {
        children: Vec<UiNode>,
    },
    Text {
        value: String,
    },
    Button {
        id: String,
        label: String,
    },
    Input {
        id: String,
        label: String,
        placeholder: String,
    },
}

impl UiNode {
    /// Conta o total de nós da árvore declarativa (incluindo o nó raiz).
    pub fn node_count(&self) -> usize {
        let children = match self {
            Self::Window { children, .. }
            | Self::Row { children }
            | Self::Column { children } => children.as_slice(),
            Self::Text { .. } | Self::Button { .. } | Self::Input { .. } => &[],
        };
        1 + children.iter().map(Self::node_count).sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_tree_counts_nodes() {
        let tree = UiNode::Window {
            title: "Cadastro".into(),
            children: vec![UiNode::Column {
                children: vec![
                    UiNode::Text {
                        value: "Olá THZ".into(),
                    },
                    UiNode::Button {
                        id: "btn_salvar".into(),
                        label: "Salvar".into(),
                    },
                ],
            }],
        };
        assert_eq!(tree.node_count(), 4);
    }
}
