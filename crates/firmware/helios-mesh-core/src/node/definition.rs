/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// The node contract: one node's genuine behavior behind the shared chassis.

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
    error::Error,
    module::{ModuleCatalog, ModuleDefinition},
    nodes,
    wire::{
        self,
        operation::{OperationSet, Route, RouteRequest},
    },
};

/* === Constants === */

pub const MAX_STATUS_ROWS: usize = 6;

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[derive(Clone, Debug)]
pub struct Outcome {
    pub(crate) response: wire::Response,
}

/// A request the runtime matched to a route: a runtime operation, or a module operation it resolved through the
/// node's catalog and verified against the module's fingerprint.
#[derive(Clone, Debug)]
pub struct Routed {
    pub(crate) request: wire::Request,
    pub(crate) route: Route,
}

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

pub trait Node: Sized {
    type Config: Document;

    /// A dotted label such as `acme.greenhouse`; hosts read capabilities from operations and modules instead.
    const KIND: &'static str;

    /// The modules this node composes, in slot order; their operations take identifiers from `MODULE_BASE` upward.
    const MODULES: &'static [&'static ModuleDefinition] = &[];

    /// The runtime operations `handle_request` serves; `#[helios_mesh::node]` derives it from the routes.
    const ROUTES: OperationSet = OperationSet::EMPTY;

    fn channels(&self) -> impl Iterator<Item = crate::jobs::ChannelRef<'_>> {
        core::iter::empty()
    }

    fn handle_request(&mut self, cx: &mut Ctx<'_, Self>, request: Routed) -> impl Future<Output = Outcome>;

    fn before_request(&mut self, _request: &mut wire::Request) -> Result<(), helios_mesh_protocol::error::Error> {
        Ok(())
    }

    fn after_response(&mut self, _response: &mut wire::Response) {}

    fn cancel_invocation(&mut self, id: helios_mesh_protocol::node::InvocationId) -> Result<(), helios_mesh_protocol::error::Error> {
        self.channels().find(|channel| channel.status(id).is_some()).ok_or(helios_mesh_protocol::error::Error::NotFound)?.cancel(id)
    }

    fn invocation_status(&self, id: helios_mesh_protocol::node::InvocationId) -> Option<helios_mesh_protocol::node::InvocationSnapshot> {
        self.channels().find_map(|channel| channel.snapshot(id))
    }

    fn restore(&mut self, _config: &Self::Config) {}

    fn tick(&mut self, _cx: &mut Ctx<'_, Self>) {}

    fn status(&self, _out: &mut StatusRows) {}
}

/* === Implementations === */

impl Outcome {
    #[must_use]
    pub fn reply(response: impl Into<wire::Response>) -> Self {
        Self { response: response.into() }
    }
}

impl Routed {
    #[must_use]
    pub const fn route(&self) -> Route {
        self.route
    }

    #[must_use]
    pub const fn request(&self) -> &wire::Request {
        &self.request
    }

    /// The typed body when this request is `T`'s route: `Err(self)` hands it to the next route.
    #[cfg_attr(
        not(target_arch = "arm"),
        expect(clippy::result_large_err, reason = "The unmatched request moves on to the next route; no_std routing cannot box it.")
    )]
    pub fn take<T: RouteRequest>(self) -> Result<Result<T, Error>, Self> {
        if self.route.matches(T::ROUTE) { Ok(T::from_request(self.request)) } else { Err(self) }
    }
}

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

/* === Public Functions === */

/// Whether a node's kind and modules are valid; `#[helios_mesh::node]` asserts it at compile time.
#[must_use]
pub const fn composes(kind: &str, modules: &[&'static ModuleDefinition]) -> bool {
    nodes::is_node_kind(kind) && ModuleCatalog::fits(modules)
}

/// Adds a route to a node's runtime operation set, refusing a module route whose module the node does not compose.
#[must_use]
pub const fn with_route(set: OperationSet, route: Route, modules: &[&'static ModuleDefinition]) -> OperationSet {
    if let Route::Module { key, ordinal } = route {
        let mut index = 0;
        let mut found = false;
        while index < modules.len() {
            if modules[index].key.0 == key.0 {
                assert!((ordinal as usize) < modules[index].operations.len(), "a module route names an undeclared operation");
                found = true;
            }
            index += 1;
        }
        assert!(found, "a route serves a module missing from the node's MODULES");
    }
    set.with_route(route)
}

/* === Private Functions === */

/* === Tests === */
