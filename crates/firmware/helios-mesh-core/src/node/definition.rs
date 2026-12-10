/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// The node contract: a node's metadata, its operations and events, and the handlers that serve them.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::future::Future;

// Third Party Imports

// Local Imports
use super::{ctx::Ctx, storage::Document};
use crate::ui::RoundTripStats;
use helios_mesh_protocol::{
    contract::{Catalog, Events, Metadata, Operation, OperationDefinition, decode_payload},
    error::Error,
    nodes, wire,
};

/* === Constants === */

pub const MAX_STATUS_ROWS: usize = 6;

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StatusRow {
    pub label: &'static str,

    pub value: StatusValue,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StatusRows {
    rows: heapless::Vec<StatusRow, MAX_STATUS_ROWS>,
}

/* === Enums === */

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StatusValue {
    Count(u32),

    Ratio(u16, u16),

    RoundTrip(RoundTripStats),

    Text(&'static str),
}

/* === Traits === */

/// A node: its metadata, the operations it serves and the events it emits.
///
/// ```ignore
/// impl Node for Lamp {
///     type Config = ();
///     type Operations = (Blink, SetLevel);
///     type Events = ();
///
///     const METADATA: Metadata = Metadata::new("acme.lamp", "Lamp");
/// }
///
/// impl Handle<Blink> for Lamp {
///     async fn call(&mut self, cx: &mut Context<'_, Self>, request: BlinkRequest) -> Result<(), RequestError> { .. }
/// }
/// ```
pub trait Node: Sized + 'static {
    type Config: Document;

    /// The operations this node serves, in identifier order from `OPERATION_BASE`; the node implements
    /// [`Handle`] for each.
    type Operations: Operations<Self>;

    /// The events this node emits, in kind order from `OPERATION_BASE`.
    type Events: Events;

    /// The node's dotted identifier, such as `acme.greenhouse`, with its label, description and tags.
    const METADATA: Metadata;

    /// Derived from the items above; a malformed node fails the build wherever the runtime evaluates it.
    const CATALOG: Catalog = {
        assert!(nodes::is_node_identifier(Self::METADATA.identifier), "a node identifier is a dotted lowercase label of at most 24 bytes");
        let catalog = Catalog {
            operations: <Self::Operations as Operations<Self>>::DEFINITIONS,
            events: <Self::Events as Events>::DEFINITIONS,
        };
        assert!(catalog.fits(), "a node's operations and events each have unique identifiers and fit the identifier range");
        catalog
    };

    fn channels(&self) -> impl Iterator<Item = crate::jobs::ChannelRef<'_>> {
        core::iter::empty()
    }

    fn before_request(&mut self, _request: &mut wire::Request) -> Result<(), Error> {
        Ok(())
    }

    fn after_response(&mut self, _response: &mut wire::Response) {}

    fn cancel_invocation(&mut self, id: helios_mesh_protocol::node::InvocationId) -> Result<(), Error> {
        self.channels().find(|channel| channel.status(id).is_some()).ok_or(Error::NotFound)?.cancel(id)
    }

    fn invocation_status(&self, id: helios_mesh_protocol::node::InvocationId) -> Option<helios_mesh_protocol::node::InvocationSnapshot> {
        self.channels().find_map(|channel| channel.snapshot(id))
    }

    fn restore(&mut self, _config: &Self::Config) {}

    fn tick(&mut self, _cx: &mut Ctx<'_, Self>) {}

    fn status(&self, _out: &mut StatusRows) {}
}

/// How a node serves operation `O`.
pub trait Handle<O: Operation>: Node {
    fn call(&mut self, cx: &mut Ctx<'_, Self>, request: O::Request) -> impl Future<Output = Result<O::Response, Error>>;
}

/// A tuple of operations a node serves, in identifier order: `(A, B, ..)`.
pub trait Operations<N: Node> {
    const DEFINITIONS: &'static [OperationDefinition];

    /// Decodes the body for operation `index` and calls the node's handler.
    fn dispatch(node: &mut N, cx: &mut Ctx<'_, N>, index: u8, payload: &[u8]) -> impl Future<Output = wire::Response>;
}

/* === Implementations === */

impl StatusRows {
    #[must_use]
    pub const fn new() -> Self {
        Self { rows: heapless::Vec::new() }
    }

    pub fn push(&mut self, label: &'static str, value: StatusValue) {
        let _ = self.rows.push(StatusRow { label, value });
    }

    #[must_use]
    pub fn rows(&self) -> &[StatusRow] {
        &self.rows
    }
}

impl<N: Node> Operations<N> for () {
    const DEFINITIONS: &'static [OperationDefinition] = &[];

    fn dispatch(_node: &mut N, _cx: &mut Ctx<'_, N>, _index: u8, _payload: &[u8]) -> impl Future<Output = wire::Response> {
        core::future::ready(Error::UnknownOperation.into())
    }
}

macro_rules! operations {
    ($($operation:ident),+) => {
        impl<N: Node $(+ Handle<$operation>)+, $($operation: Operation),+> Operations<N> for ($($operation,)+) {
            const DEFINITIONS: &'static [OperationDefinition] = &[$($operation::DEFINITION),+];

            async fn dispatch(node: &mut N, cx: &mut Ctx<'_, N>, index: u8, payload: &[u8]) -> wire::Response {
                let mut remaining = index;
                $(
                    if remaining == 0 {
                        return call::<N, $operation>(node, cx, payload).await;
                    }
                    remaining -= 1;
                )+
                let _ = remaining;
                Error::UnknownOperation.into()
            }
        }
    };
}

operations!(A);
operations!(A, B);
operations!(A, B, C);
operations!(A, B, C, D);
operations!(A, B, C, D, E);
operations!(A, B, C, D, E, F);
operations!(A, B, C, D, E, F, G);
operations!(A, B, C, D, E, F, G, H);
operations!(A, B, C, D, E, F, G, H, I);
operations!(A, B, C, D, E, F, G, H, I, J);
operations!(A, B, C, D, E, F, G, H, I, J, K);
operations!(A, B, C, D, E, F, G, H, I, J, K, L);
operations!(A, B, C, D, E, F, G, H, I, J, K, L, M);
operations!(A, B, C, D, E, F, G, H, I, J, K, L, M, O);
operations!(A, B, C, D, E, F, G, H, I, J, K, L, M, O, P);
operations!(A, B, C, D, E, F, G, H, I, J, K, L, M, O, P, Q);

/* === Public Functions === */

/* === Private Functions === */

async fn call<N: Handle<O>, O: Operation>(node: &mut N, cx: &mut Ctx<'_, N>, payload: &[u8]) -> wire::Response {
    match decode_payload::<O::Request>(payload) {
        Ok(request) => match node.call(cx, request).await {
            Ok(response) => wire::Response::operation(&response),
            Err(error) => error.into(),
        },
        Err(error) => error.into(),
    }
}

/* === Tests === */
