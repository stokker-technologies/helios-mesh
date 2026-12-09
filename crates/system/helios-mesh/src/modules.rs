/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Host-side module support: typed replies, self-describing descriptors and a registry for identifier-based calls.
//
// A typed call needs the module's Rust crate. An identifier-based call, such as `acme.relay.toggle` with a JSON
// object, needs only the module's descriptor: its identifier, operations and postcard schemas. Descriptors serialize to
// JSON, so a module crate can export one for Python or any host that does not link it.

/* === Modules === */

/* === Re-Exports === */

pub use helios_mesh_protocol::module::{
    Fingerprint, MAX_MODULES, MODULE_BASE, Module, ModuleCatalog, ModuleDefinition, ModuleKey, ModuleOperation, ModuleSlot,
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
    module::{decode_payload, is_module_id},
    node::Accepted,
    schema::{
        Schema,
        schema::owned::{OwnedDataModelType, OwnedDataModelVariant, OwnedNamedType},
    },
};
use serde::{Deserialize, Serialize};

// Local Imports
use crate::{Error, Result};

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/// A module operation as hosts describe it: its short name and admission rules.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[expect(clippy::struct_excessive_bools, reason = "Each flag is an independent admission rule that the wire carries.")]
pub struct OperationDescriptor {
    pub name: String,

    pub usb: bool,

    pub mesh: bool,

    pub write: bool,

    pub urgent: bool,

    pub invocations: u8,
}

/// Everything a host needs to call a module without linking its crate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModuleDescriptor {
    pub id: String,

    pub fingerprint: u32,

    pub operations: Vec<OperationDescriptor>,

    pub request: OwnedNamedType,

    pub response: OwnedNamedType,

    pub event: OwnedNamedType,
}

/// The descriptors this host can call by identifier; the built-in `helios.motion` module is always present.
#[derive(Clone, Debug, Default)]
pub struct ModuleRegistry {
    modules: BTreeMap<String, Arc<ModuleDescriptor>>,
}

/* === Enums === */

/// A module operation's answer: the invocations it started, or the module's own response.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModuleReply<R> {
    Accepted(Accepted),

    Response(R),
}

/* === Traits === */

/* === Implementations === */

impl From<&OperationDefinition> for OperationDescriptor {
    fn from(operation: &OperationDefinition) -> Self {
        Self {
            name: operation.name.to_owned(),
            usb: operation.usb,
            mesh: operation.mesh,
            write: operation.write,
            urgent: operation.urgent,
            invocations: operation.invocations,
        }
    }
}

impl OperationDescriptor {
    #[must_use]
    pub fn admission(&self) -> helios_mesh_protocol::module::Admission {
        let mut definition = OperationDefinition::named("descriptor");
        definition.urgent = self.urgent;
        definition.invocations = self.invocations;
        definition.admission()
    }
}

impl ModuleDescriptor {
    /// The descriptor of a module this host links.
    #[must_use]
    pub fn of<M: Module>() -> Self {
        let definition = M::DEFINITION;
        Self {
            id: definition.id.to_owned(),
            fingerprint: definition.fingerprint.0,
            operations: definition.operations.iter().map(OperationDescriptor::from).collect(),
            request: <M::Request as Schema>::SCHEMA.into(),
            response: <M::Response as Schema>::SCHEMA.into(),
            event: <M::Event as Schema>::SCHEMA.into(),
        }
    }

    /// Parses a descriptor exported as JSON, refusing one whose operations disagree with its request schema.
    pub fn from_json(json: &str) -> Result<Self> {
        let descriptor: Self = serde_json::from_str(json).map_err(|error| Error::Payload(error.to_string()))?;
        if !is_module_id(&descriptor.id) {
            return Err(Error::InvalidArgument("module identifiers are dotted lowercase segments"));
        }
        let OwnedDataModelType::Enum(variants) = &descriptor.request.ty else {
            return Err(Error::Payload("a module request schema is an enum".into()));
        };
        if variants.len() != descriptor.operations.len() {
            return Err(Error::Payload("declare one operation per request variant".into()));
        }
        Ok(descriptor)
    }

    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self).map_err(|error| Error::Payload(error.to_string()))
    }

    #[must_use]
    pub fn key(&self) -> ModuleKey {
        ModuleKey::of(&self.id)
    }

    #[must_use]
    pub const fn fingerprint(&self) -> Fingerprint {
        Fingerprint(self.fingerprint)
    }

    /// An operation's ordinal and descriptor by its short name.
    #[must_use]
    pub fn operation(&self, name: &str) -> Option<(u8, &OperationDescriptor)> {
        self.operations
            .iter()
            .enumerate()
            .find(|(_, operation)| operation.name == name)
            .and_then(|(index, operation)| u8::try_from(index).ok().map(|ordinal| (ordinal, operation)))
    }

    /// Encodes an operation body from JSON, following the request variant's schema.
    pub fn encode(&self, ordinal: u8, body: &serde_json::Value) -> Result<Vec<u8>> {
        let OwnedDataModelType::Enum(variants) = &self.request.ty else {
            return Err(Error::Payload("a module request schema is an enum".into()));
        };
        let variant = variants.get(usize::from(ordinal)).ok_or(Error::NotFound)?;
        let OwnedDataModelVariant::NewtypeVariant(schema) = &variant.ty else {
            return Err(Error::Payload("each request variant wraps its operation body".into()));
        };
        postcard_dyn::to_stdvec_dyn(schema, body).map_err(|error| Error::Payload(format!("{error:?}")))
    }

    /// Decodes a module response body to JSON.
    pub fn decode_response(&self, payload: &[u8]) -> Result<serde_json::Value> {
        postcard_dyn::from_slice_dyn(&self.response, payload).map_err(|error| Error::Payload(format!("{error:?}")))
    }

    /// Decodes a module event body to JSON.
    pub fn decode_event(&self, payload: &[u8]) -> Result<serde_json::Value> {
        postcard_dyn::from_slice_dyn(&self.event, payload).map_err(|error| Error::Payload(format!("{error:?}")))
    }
}

impl ModuleRegistry {
    /// A registry holding the modules this crate ships.
    #[must_use]
    pub fn builtin() -> Self {
        let mut registry = Self::default();
        registry.insert(ModuleDescriptor::of::<helios_mesh_protocol::motion::Motion>());
        registry
    }

    /// Adds or replaces a descriptor; the replaced one is returned.
    pub fn insert(&mut self, descriptor: ModuleDescriptor) -> Option<Arc<ModuleDescriptor>> {
        self.modules.insert(descriptor.id.clone(), Arc::new(descriptor))
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<Arc<ModuleDescriptor>> {
        self.modules.get(id).cloned()
    }

    #[must_use]
    pub fn by_key(&self, key: ModuleKey) -> Option<Arc<ModuleDescriptor>> {
        self.modules.values().find(|descriptor| descriptor.key() == key).cloned()
    }

    /// Splits a qualified operation such as `acme.relay.toggle` into its module descriptor and ordinal.
    pub fn resolve(&self, operation: &str) -> Result<(Arc<ModuleDescriptor>, u8)> {
        let (module, name) = operation.rsplit_once('.').ok_or(Error::InvalidArgument("operations are named `module.operation`"))?;
        let descriptor = self.get(module).ok_or_else(|| Error::UnknownModule(module.to_owned()))?;
        let (ordinal, _) = descriptor.operation(name).ok_or_else(|| Error::UnknownModule(operation.to_owned()))?;
        Ok((descriptor, ordinal))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Arc<ModuleDescriptor>> {
        self.modules.values()
    }
}

impl<R> ModuleReply<R> {
    /// The single invocation a one-channel operation started.
    pub fn invocation(&self) -> Result<crate::InvocationId> {
        match self {
            Self::Accepted(accepted) => accepted.invocation().ok_or(Error::UnexpectedResponse),
            Self::Response(_) => Err(Error::UnexpectedResponse),
        }
    }

    pub fn accepted(self) -> Result<Accepted> {
        match self {
            Self::Accepted(accepted) => Ok(accepted),
            Self::Response(_) => Err(Error::UnexpectedResponse),
        }
    }

    pub fn response(self) -> Result<R> {
        match self {
            Self::Response(response) => Ok(response),
            Self::Accepted(_) => Err(Error::UnexpectedResponse),
        }
    }
}

/* === Public Functions === */

/// The process-wide registry identifier-based calls use.
pub fn registry() -> &'static RwLock<ModuleRegistry> {
    static REGISTRY: OnceLock<RwLock<ModuleRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| RwLock::new(ModuleRegistry::builtin()))
}

/// Registers a descriptor for identifier-based calls in this process.
pub fn register(descriptor: ModuleDescriptor) {
    registry().write().unwrap_or_else(std::sync::PoisonError::into_inner).insert(descriptor);
}

/// Decodes a typed module reply from a raw wire response.
pub(crate) fn typed_reply<M: Module>(response: crate::Response) -> Result<ModuleReply<M::Response>> {
    match response {
        crate::Response::Accepted(accepted) => Ok(ModuleReply::Accepted(accepted)),
        crate::Response::Module(payload) => decode_payload(&payload).map(ModuleReply::Response).map_err(Error::from),
        crate::Response::Error(error) => Err(error.into()),
        _ => Err(Error::UnexpectedResponse),
    }
}

/// Decodes a raw wire response to JSON with a descriptor: `{"accepted": [...]}` or the module response.
pub(crate) fn json_reply(descriptor: &ModuleDescriptor, response: crate::Response) -> Result<serde_json::Value> {
    match response {
        crate::Response::Accepted(accepted) => Ok(serde_json::json!({
            "accepted": accepted
                .invocations
                .iter()
                .map(|started| serde_json::json!({ "channel": started.channel.0, "invocation": started.invocation.0 }))
                .collect::<Vec<_>>(),
        })),
        crate::Response::Module(payload) => descriptor.decode_response(&payload),
        crate::Response::Error(error) => Err(error.into()),
        _ => Err(Error::UnexpectedResponse),
    }
}

/* === Private Functions === */

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;
    use helios_mesh_protocol::motion;

    #[test]
    fn descriptors_roundtrip_json() {
        let descriptor = ModuleDescriptor::of::<motion::Motion>();
        assert_eq!(descriptor.fingerprint(), motion::Motion::DEFINITION.fingerprint);
        let json = descriptor.to_json().unwrap();
        assert_eq!(ModuleDescriptor::from_json(&json).unwrap(), descriptor);
        assert!(ModuleDescriptor::from_json(&json.replace("helios.motion", "Helios")).is_err());
    }

    #[test]
    fn json_bodies_match_typed() {
        // Identifier-based calls must put the same bytes on the wire as typed ones.
        let registry = ModuleRegistry::builtin();
        let (descriptor, ordinal) = registry.resolve("helios.motion.move_to").unwrap();
        assert_eq!(ordinal, <motion::MoveTo as ModuleOperation>::ORDINAL);
        let typed = motion::MoveTo {
            channel: crate::ChannelId(2),
            target: motion::Target::Rotational { microdegrees: -45_000_000 },
            settings: motion::Settings { speed: Some(60), acceleration: None },
        };
        let body = serde_json::to_value(typed).unwrap();
        assert_eq!(descriptor.encode(ordinal, &body).unwrap(), postcard::to_stdvec(&typed).unwrap());

        let configured = postcard::to_stdvec(&motion::Response::Configured).unwrap();
        assert_eq!(descriptor.decode_response(&configured).unwrap(), serde_json::json!("Configured"));
        assert!(matches!(registry.resolve("helios.motion.spin"), Err(Error::UnknownModule(_))));
        assert!(matches!(registry.resolve("acme.relay.toggle"), Err(Error::UnknownModule(_))));
    }
}
