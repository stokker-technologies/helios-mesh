//! Host tests of the node's handlers through the runtime's test harness.

use {{crate}}_nodes::{Count, Demo, Echo, Total};
use helios_mesh::Node as _;
use helios_mesh_core::node::testing::{Harness, clock};
use helios_mesh_protocol::node::{InvocationId, InvocationState};
use serde::de::DeserializeOwned;

fn response<T: DeserializeOwned>(harness: &Harness<Demo>, id: InvocationId) -> T {
    let snapshot = harness.status(id);
    assert_eq!(snapshot.state, InvocationState::Completed, "{snapshot:?}");
    postcard::from_bytes(snapshot.response.as_deref().expect("a response")).unwrap()
}

#[test]
fn echo_and_count() {
    let _clock = clock();
    let mut harness = Harness::new(Demo::new());
    let id = harness.call::<Echo>(&Echo { value: 41 }).unwrap();
    assert_eq!(response::<Echo>(&harness, id), Echo { value: 42 });
    harness.call::<Count>(&Count { step: 2 }).unwrap();
    let id = harness.call::<Count>(&Count { step: 3 }).unwrap();
    assert_eq!(response::<Total>(&harness, id), Total { total: 5 });
}

#[test]
fn catalog_lists_operations() {
    let identifiers: Vec<_> = Demo::CATALOG.operations.iter().map(|definition| definition.metadata.identifier).collect();
    assert_eq!(identifiers, ["{{identifier}}.echo", "{{identifier}}.count"]);
}
