use super::utils::{get_link_graph_snapshot, setup_link_graph_analysis};

/* Link Graph RPC */

// Link graph collects content nodes and fref reference edges between them
#[test]
fn link_graph_should_collect_content_nodes_and_reference_edges() {
  let analysis = setup_link_graph_analysis();
  let output = get_link_graph_snapshot(&analysis);
  assert_eq!(
    output,
    r#"NODE card.td type=page schema=Card label=Card
NODE index.td type=index schema=none label=Home
NODE note.td type=page schema=Note label=Note
EDGE card.td -> note.td (reference)
EDGE index.td -> card.td (hierarchy)
EDGE index.td -> note.td (hierarchy)"#
  );
}
