/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Host-side operation support: self-describing descriptors, node catalogs and a registry for identifier-based calls.
//
// A typed call needs the operation's Rust type. An identifier-based call, such as `acme.relay.toggle` with a JSON
// object, needs only the operation's descriptor: its identifier, rules and postcard schemas. Descriptors serialize to
// JSON, so a crate that defines operations can export them for Python or any host that does not link it.

/* === Modules === */

/* === Re-Exports === */

pub use helios_mesh_protocol::contract::{
    Admission, CatalogEntry, CatalogPage, Event, EventDefinition, Fingerprint, Key, Metadata, OPERATION_BASE, Operation,
    OperationDefinition,
};

/* === Imports === */

// Standard Library Imports
use std::{
    collections::BTreeMap,
    sync::{Arc, OnceLock, RwLock},
};

// Third Party Imports
use helios_mesh_protocol::{
    contract::is_identifier,
    gpio, motion,
    schema::{Schema, schema::owned::OwnedNamedType},
};
use serde::{Deserialize, Serialize};

// Local Imports
use crate::{Error, Result};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/// Everything a host needs to call an operation without linking its type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OperationDescriptor {
    pub identifier: String,

    pub label: String,

    #[serde(default)]
    pub description: String,

    #[serde(default)]
    pub tags: Vec<String>,

    pub fingerprint: u32,

    pub usb: bool,

    pub mesh: bool,

    pub write: bool,

    pub priority: u8,

    /// The runtime cancels an invocation that runs longer, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,

    pub request: OwnedNamedType,

    pub response: OwnedNamedType,
}

/// Everything a host needs to decode an event without linking its type.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EventDescriptor {
    pub identifier: String,

    pub label: String,

    #[serde(default)]
    pub description: String,

    #[serde(default)]
    pub tags: Vec<String>,

    pub fingerprint: u32,

    pub schema: OwnedNamedType,
}

/// The operations and events one node serves, in identifier order; read with `node.catalog`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct NodeCatalog {
    pub operations: Vec<CatalogEntry>,

    pub events: Vec<CatalogEntry>,
}

/// The descriptors this host can call by identifier; the built-in `helios.motion` and `helios.gpio` operations are
/// always present.
#[derive(Clone, Debug, Default)]
pub struct OperationRegistry {
    operations: BTreeMap<String, Arc<OperationDescriptor>>,

    events: BTreeMap<String, Arc<EventDescriptor>>,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl OperationDescriptor {
    /// The descriptor of an operation this host links.
    #[must_use]
    pub fn of<O: Operation>() -> Self {
        let definition = O::DEFINITION;
        let metadata = definition.metadata;
        Self {
            identifier: metadata.identifier.to_owned(),
            label: metadata.label.to_owned(),
            description: metadata.description.to_owned(),
            tags: metadata.tags.iter().map(|tag| (*tag).to_owned()).collect(),
            fingerprint: definition.fingerprint.0,
            usb: definition.usb,
            mesh: definition.mesh,
            write: definition.write,
            priority: definition.priority,
            timeout_ms: definition.timeout.map(|timeout| u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX)),
            request: <O::Request as Schema>::SCHEMA.into(),
            response: <O::Response as Schema>::SCHEMA.into(),
        }
    }

    /// Parses a descriptor exported as JSON.
    pub fn from_json(json: &str) -> Result<Self> {
        let descriptor: Self = serde_json::from_str(json).map_err(|error| Error::Payload(error.to_string()))?;
        if !is_identifier(&descriptor.identifier) {
            return Err(Error::InvalidArgument("operation identifiers are dotted lowercase segments"));
        }
        Ok(descriptor)
    }

    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self).map_err(|error| Error::Payload(error.to_string()))
    }

    #[must_use]
    pub fn key(&self) -> Key {
        Key::of(&self.identifier)
    }

    #[must_use]
    pub const fn fingerprint(&self) -> Fingerprint {
        Fingerprint(self.fingerprint)
    }

    #[must_use]
    pub const fn admission(&self) -> Admission {
        Admission { priority: self.priority }
    }

    /// Encodes a request body from JSON, following the request schema.
    pub fn encode(&self, body: &serde_json::Value) -> Result<Vec<u8>> {
        postcard_dyn::to_stdvec_dyn(&self.request, body).map_err(|error| Error::Payload(format!("{error:?}")))
    }

    /// Decodes a response body to JSON.
    pub fn decode_response(&self, payload: &[u8]) -> Result<serde_json::Value> {
        postcard_dyn::from_slice_dyn(&self.response, payload).map_err(|error| Error::Payload(format!("{error:?}")))
    }
}

impl EventDescriptor {
    /// The descriptor of an event this host links.
    #[must_use]
    pub fn of<E: Event>() -> Self {
        let definition = E::DEFINITION;
        let metadata = definition.metadata;
        Self {
            identifier: metadata.identifier.to_owned(),
            label: metadata.label.to_owned(),
            description: metadata.description.to_owned(),
            tags: metadata.tags.iter().map(|tag| (*tag).to_owned()).collect(),
            fingerprint: definition.fingerprint.0,
            schema: E::SCHEMA.into(),
        }
    }

    #[must_use]
    pub fn key(&self) -> Key {
        Key::of(&self.identifier)
    }

    /// Decodes an event body to JSON.
    pub fn decode(&self, payload: &[u8]) -> Result<serde_json::Value> {
        postcard_dyn::from_slice_dyn(&self.schema, payload).map_err(|error| Error::Payload(format!("{error:?}")))
    }
}

impl NodeCatalog {
    /// Adds a page's entries; `false` once the page does not continue where the catalog left off.
    pub(crate) fn extend(&mut self, page: &CatalogPage) -> bool {
        let start = usize::from(page.start);
        if start != self.operations.len() + self.events.len() {
            return false;
        }
        for (offset, entry) in page.entries.iter().enumerate() {
            if start + offset < usize::from(page.operations) {
                self.operations.push(*entry);
            } else {
                self.events.push(*entry);
            }
        }
        true
    }

    /// The identifier a node serves an operation at, with the fingerprint it reports.
    #[must_use]
    pub fn operation(&self, key: Key) -> Option<(u8, Fingerprint)> {
        let index = self.operations.iter().position(|entry| entry.key == key)?;
        u8::try_from(index).ok().map(|index| (OPERATION_BASE + index, self.operations[usize::from(index)].fingerprint))
    }

    /// The catalog entry behind an event kind.
    #[must_use]
    pub fn event(&self, kind: u8) -> Option<CatalogEntry> {
        self.events.get(usize::from(kind.checked_sub(OPERATION_BASE)?)).copied()
    }
}

impl OperationRegistry {
    /// A registry holding the operations this crate ships.
    #[must_use]
    pub fn builtin() -> Self {
        let mut registry = Self::default();
        registry.insert(OperationDescriptor::of::<motion::MoveTo>());
        registry.insert(OperationDescriptor::of::<motion::MoveRelative>());
        registry.insert(OperationDescriptor::of::<motion::MoveTogether>());
        registry.insert(OperationDescriptor::of::<motion::Stop>());
        registry.insert(OperationDescriptor::of::<motion::SetHome>());
        registry.insert(OperationDescriptor::of::<motion::Configure>());
        registry.insert(OperationDescriptor::of::<gpio::Configure>());
        registry.insert(OperationDescriptor::of::<gpio::Pulse>());
        registry.insert_event(EventDescriptor::of::<motion::Event>());
        registry
    }

    /// Adds or replaces an operation descriptor; the replaced one is returned.
    pub fn insert(&mut self, descriptor: OperationDescriptor) -> Option<Arc<OperationDescriptor>> {
        self.operations.insert(descriptor.identifier.clone(), Arc::new(descriptor))
    }

    /// Adds or replaces an event descriptor; the replaced one is returned.
    pub fn insert_event(&mut self, descriptor: EventDescriptor) -> Option<Arc<EventDescriptor>> {
        self.events.insert(descriptor.identifier.clone(), Arc::new(descriptor))
    }

    /// The descriptor of an operation identifier such as `acme.relay.toggle`.
    pub fn resolve(&self, identifier: &str) -> Result<Arc<OperationDescriptor>> {
        self.operations.get(identifier).cloned().ok_or_else(|| Error::UnknownOperation(identifier.to_owned()))
    }

    #[must_use]
    pub fn by_key(&self, key: Key) -> Option<Arc<OperationDescriptor>> {
        self.operations.values().find(|descriptor| descriptor.key() == key).cloned()
    }

    #[must_use]
    pub fn event_by_key(&self, key: Key) -> Option<Arc<EventDescriptor>> {
        self.events.values().find(|descriptor| descriptor.key() == key).cloned()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Arc<OperationDescriptor>> {
        self.operations.values()
    }
}

/* === Public Functions === */

/// The process-wide registry identifier-based calls use.
pub fn registry() -> &'static RwLock<OperationRegistry> {
    static REGISTRY: OnceLock<RwLock<OperationRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| RwLock::new(OperationRegistry::builtin()))
}

/// Registers an operation descriptor for identifier-based calls in this process.
pub fn register(descriptor: OperationDescriptor) {
    registry().write().unwrap_or_else(std::sync::PoisonError::into_inner).insert(descriptor);
}

/* === Private Functions === */

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptors_roundtrip_json() {
        let descriptor = OperationDescriptor::of::<motion::MoveTo>();
        assert_eq!(descriptor.fingerprint(), motion::MoveTo::DEFINITION.fingerprint);
        assert_eq!(descriptor.admission(), motion::MoveTo::DEFINITION.admission());
        let json = descriptor.to_json().unwrap();
        assert_eq!(OperationDescriptor::from_json(&json).unwrap(), descriptor);
        assert!(OperationDescriptor::from_json(&json.replace("helios.motion.move_to", "Helios")).is_err());
    }

    #[test]
    fn json_bodies_match_typed() {
        // Identifier-based calls must put the same bytes on the wire as typed ones.
        let registry = OperationRegistry::builtin();
        let descriptor = registry.resolve("helios.motion.move_to").unwrap();
        let typed = motion::MoveTo {
            lane: crate::LaneId(1),
            target: motion::Target::Rotational { microdegrees: -45_000_000 },
            settings: motion::Settings { speed: Some(60), acceleration: None },
        };
        let body = serde_json::to_value(typed).unwrap();
        assert_eq!(descriptor.encode(&body).unwrap(), postcard::to_stdvec(&typed).unwrap());

        let configure = registry.resolve("helios.motion.configure").unwrap();
        let configured = postcard::to_stdvec(&motion::Response::Configured).unwrap();
        assert_eq!(configure.decode_response(&configured).unwrap(), serde_json::json!("Configured"));
        assert!(matches!(registry.resolve("helios.motion.spin"), Err(Error::UnknownOperation(_))));
        assert!(registry.by_key(Key::of("helios.gpio.pulse")).is_some());
    }

    #[test]
    fn catalogs_assemble_pages() {
        let catalog = helios_mesh_protocol::contract::Catalog {
            operations: motion::OPERATIONS,
            events: &[<motion::Event as Event>::DEFINITION],
        };
        let mut assembled = NodeCatalog::default();
        assert!(assembled.extend(&catalog.page(0)));
        assert!(!assembled.extend(&catalog.page(0)));
        assert_eq!(assembled.operations.len(), 6);
        assert_eq!(assembled.operation(motion::Stop::DEFINITION.key), Some((OPERATION_BASE + 3, motion::Stop::DEFINITION.fingerprint)));
        assert_eq!(assembled.event(OPERATION_BASE).map(|entry| entry.key), Some(<motion::Event as Event>::DEFINITION.key));
    }
}
