/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Modules: named, fingerprinted groups of operations that a node composes at build time.
//
// The node runtime is the host: it admits, dispatches and tracks every operation. A module is a plugin that declares
// operations under a dotted identifier such as `helios.motion` or `acme.relay`, and a node binary composes the modules it
// serves. Each composed module receives a base slot at or above `MODULE_BASE`; its operations take consecutive
// one-byte identifiers from that base, in declaration order. `node.modules` reports the catalog, so hosts resolve an
// operation name to its identifier per node, and gateways forward module operations without decoding them.
//
// A module's fingerprint hashes its identifier, operations and the postcard schemas of its request, response and event
// types. Every module request carries a check byte derived from the fingerprint, so a node refuses a request encoded
// for another build of the module.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use core::fmt;

// Third Party Imports
use postcard_schema::{
    Schema,
    schema::{DataModelType, DataModelVariant, NamedType},
};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};

// Local Imports
use crate::{error::Error, node::MAX_CHANNELS};

/* === Constants === */

/// The first operation identifier a module slot can take; identifiers below it belong to the node runtime.
pub const MODULE_BASE: u8 = 0x40;

/// One past the last operation identifier a module slot can take; `0xFF` stays reserved for error responses.
pub const MODULE_END: u8 = 0xFF;

/// The last operation identifier a module slot can take.
pub const MODULE_LAST: u8 = MODULE_END - 1;

/// The most modules one node composes; the catalog fits one radio packet.
pub const MAX_MODULES: usize = 6;

/// The largest encoded module request, response or event body.
pub const MAX_PAYLOAD: usize = crate::wire::mesh::MAX_PACKET_SIZE;

/// The longest dotted module identifier.
pub const MAX_MODULE_ID: usize = 32;

const FNV_OFFSET: u32 = 0x811C_9DC5;
const FNV_PRIME: u32 = 0x0100_0193;
const ADMISSION_URGENT: u8 = 0x80;
const ADMISSION_INVOCATIONS: u8 = 0x07;

/* === Macros === */

/// Declares a module: its dotted identifier, its request, response and event types, and one entry per request variant.
///
/// The request type must be an enum whose variants are newtypes named after their body types, declared in the same
/// order as the operations. Each operation names its short name and its admission flags: `usb`, `mesh`, `write`,
/// `urgent` and `invocations = N` for operations that start up to `N` invocations.
///
/// ```ignore
/// helios_mesh_protocol::module! {
///     /// Switches relays.
///     pub struct Relay = "acme.relay" {
///         request: Request,
///         response: Response,
///         event: Event,
///         operations: {
///             Toggle => "toggle" { usb, mesh, write },
///             Read => "read" { usb, mesh },
///         },
///     }
/// }
/// ```
#[macro_export]
macro_rules! module {
    (
        $(#[$meta:meta])*
        $vis:vis struct $module:ident = $id:literal {
            request: $request:ty,
            response: $response:ty,
            event: $event:ty,
            operations: {
                $( $operation:ident => $name:literal { $( $flag:ident $( = $value:expr )? ),* $(,)? } ),+ $(,)?
            } $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        $vis struct $module;

        const _: () = {
            #[allow(non_camel_case_types, dead_code, clippy::enum_variant_names)]
            #[repr(u8)]
            enum __Ordinal { $( $operation ),+ }

            impl $crate::module::Module for $module {
                const DEFINITION: &'static $crate::module::ModuleDefinition = &$crate::module::ModuleDefinition::new(
                    $id,
                    &[ $( $crate::module::OperationDefinition::named($name) $( .$flag($( $value )?) )* ),+ ],
                    &[ $( ::core::stringify!($operation) ),+ ],
                    [
                        <$request as $crate::__private::Schema>::SCHEMA,
                        <$response as $crate::__private::Schema>::SCHEMA,
                        <$event as $crate::__private::Schema>::SCHEMA,
                    ],
                );

                type Request = $request;

                type Response = $response;

                type Event = $event;
            }

            $(
                impl $crate::module::ModuleOperation for $operation {
                    type Module = $module;

                    const ORDINAL: u8 = __Ordinal::$operation as u8;
                }

                impl $crate::wire::operation::RouteRequest for $operation {
                    const ROUTE: $crate::wire::operation::Route = $crate::wire::operation::Route::Module {
                        key: <$module as $crate::module::Module>::DEFINITION.key,
                        ordinal: __Ordinal::$operation as u8,
                    };

                    fn from_request(request: $crate::wire::Request) -> ::core::result::Result<Self, $crate::error::Error> {
                        match request {
                            $crate::wire::Request::Module(request) => $crate::module::decode_payload(&request.payload),
                            _ => ::core::result::Result::Err($crate::error::Error::InvalidInput),
                        }
                    }
                }
            )+

            impl ::core::convert::From<$response> for $crate::wire::Response {
                fn from(response: $response) -> Self {
                    $crate::wire::Response::module(&response)
                }
            }
        };
    };
}

/* === Type Aliases === */

pub type Payload = heapless::Vec<u8, MAX_PAYLOAD>;

pub type ModuleId = heapless::String<MAX_MODULE_ID>;

/* === Structs === */

/// One operation a module declares: its short name and admission rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "Each flag is an independent admission rule that the wire carries.")]
pub struct OperationDefinition {
    pub name: &'static str,

    pub usb: bool,

    pub mesh: bool,

    pub write: bool,

    /// Gateways schedule urgent operations ahead of queued interactive traffic.
    pub urgent: bool,

    /// The most invocations one request starts, so a gateway reserves tracking capacity before forwarding it.
    pub invocations: u8,
}

/// A module's identity, fingerprint and operations, in ordinal order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ModuleDefinition {
    pub id: &'static str,

    pub key: ModuleKey,

    pub fingerprint: Fingerprint,

    pub operations: &'static [OperationDefinition],
}

/// The stable 32-bit key of a dotted module identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ModuleKey(pub u32);

/// A hash over a module's identifier, operations and payload schemas.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Fingerprint(pub u32);

/// Gateway scheduling facts for one module request, copied from its operation definition.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Admission(pub u8);

/// One composed module as a node reports it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct ModuleSlot {
    pub key: ModuleKey,

    pub fingerprint: Fingerprint,

    /// The operation identifier of ordinal zero.
    pub base: u8,

    pub operations: u8,
}

/// The modules a node composes, in slot order; the answer to `node.modules`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModuleCatalog {
    pub modules: heapless::Vec<ModuleSlot, MAX_MODULES>,
}

/// A module operation addressed by its per-node identifier; the body is the operation's postcard encoding.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ModuleRequest {
    pub operation: u8,

    pub check: u8,

    pub admission: Admission,

    pub payload: Payload,
}

/// A module event tagged with its module's base slot; the body is the module event's postcard encoding.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ModuleEvent {
    pub module: u8,

    pub payload: Payload,
}

/* === Enums === */

/* === Traits === */

/// A module: the plugin half of the node runtime, declared with [`module!`](crate::module!).
pub trait Module: 'static {
    const DEFINITION: &'static ModuleDefinition;

    type Request: Schema;

    type Response: Serialize + DeserializeOwned + Schema;

    type Event: Serialize + DeserializeOwned + Schema;
}

/// The body of one module operation.
pub trait ModuleOperation: Serialize + DeserializeOwned {
    type Module: Module;

    const ORDINAL: u8;

    #[must_use]
    fn definition() -> &'static OperationDefinition {
        &<Self::Module as Module>::DEFINITION.operations[Self::ORDINAL as usize]
    }
}

/* === Implementations === */

impl OperationDefinition {
    #[must_use]
    pub const fn named(name: &'static str) -> Self {
        Self {
            name,
            usb: false,
            mesh: false,
            write: false,
            urgent: false,
            invocations: 0,
        }
    }

    #[must_use]
    pub const fn usb(mut self) -> Self {
        self.usb = true;
        self
    }

    #[must_use]
    pub const fn mesh(mut self) -> Self {
        self.mesh = true;
        self
    }

    #[must_use]
    pub const fn write(mut self) -> Self {
        self.write = true;
        self
    }

    #[must_use]
    pub const fn urgent(mut self) -> Self {
        self.urgent = true;
        self
    }

    #[must_use]
    pub const fn invocations(mut self, count: u8) -> Self {
        assert!(count as usize <= MAX_CHANNELS, "an operation starts at most one invocation per channel");
        self.invocations = count;
        self
    }

    #[must_use]
    pub const fn admission(&self) -> Admission {
        Admission(if self.urgent { ADMISSION_URGENT } else { 0 } | (self.invocations & ADMISSION_INVOCATIONS))
    }
}

impl ModuleDefinition {
    /// Validates a module declaration and derives its key and fingerprint; [`module!`](crate::module!) calls it.
    #[must_use]
    pub const fn new(
        id: &'static str, operations: &'static [OperationDefinition], variants: &[&str], schemas: [&'static NamedType; 3],
    ) -> Self {
        assert!(is_module_id(id), "module identifiers are dotted lowercase segments, such as `acme.relay`, of at most 32 bytes");
        assert!(!operations.is_empty(), "a module declares at least one operation");
        assert!(operations.len() < (MODULE_END - MODULE_BASE) as usize, "a module declares too many operations");
        let mut index = 0;
        while index < operations.len() {
            assert!(is_segment(operations[index].name.as_bytes()), "operation names are one lowercase segment, such as `move_to`");
            let mut other = 0;
            while other < index {
                assert!(!str_eq(operations[index].name, operations[other].name), "duplicate operation name");
                other += 1;
            }
            index += 1;
        }
        let DataModelType::Enum(request_variants) = schemas[0].ty else {
            panic!("a module request is an enum with one newtype variant per operation");
        };
        assert!(
            request_variants.len() == operations.len() && variants.len() == operations.len(),
            "declare one operation per request variant"
        );
        let mut index = 0;
        while index < request_variants.len() {
            assert!(str_eq(request_variants[index].name, variants[index]), "operations follow the request variants in declaration order");
            assert!(
                matches!(request_variants[index].ty, DataModelVariant::NewtypeVariant(_)),
                "each request variant wraps its operation body"
            );
            index += 1;
        }

        let mut hash = hash_str(FNV_OFFSET, id);
        let mut index = 0;
        while index < operations.len() {
            let operation = &operations[index];
            hash = hash_str(hash, operation.name);
            hash = fnv(hash, &[operation.usb as u8, operation.mesh as u8, operation.write as u8, operation.admission().0]);
            index += 1;
        }
        let mut index = 0;
        while index < schemas.len() {
            hash = hash_type(hash, schemas[index]);
            index += 1;
        }
        Self {
            id,
            key: ModuleKey::of(id),
            fingerprint: Fingerprint(hash),
            operations,
        }
    }

    #[must_use]
    pub const fn operation(&self, ordinal: u8) -> Option<&OperationDefinition> {
        if (ordinal as usize) < self.operations.len() { Some(&self.operations[ordinal as usize]) } else { None }
    }

    /// The ordinal of an operation by its short name.
    #[must_use]
    pub fn ordinal(&self, name: &str) -> Option<u8> {
        self.operations.iter().position(|operation| operation.name == name).and_then(|index| u8::try_from(index).ok())
    }

    /// The slot this module would take at `base` in a catalog.
    #[must_use]
    pub const fn slot(&self, base: u8) -> ModuleSlot {
        ModuleSlot {
            key: self.key,
            fingerprint: self.fingerprint,
            base,
            #[expect(clippy::cast_possible_truncation, reason = "`new` bounds the operation count below the slot range")]
            operations: self.operations.len() as u8,
        }
    }
}

impl ModuleKey {
    /// The key of a dotted module identifier: its 32-bit FNV-1a hash.
    #[must_use]
    pub const fn of(id: &str) -> Self {
        Self(fnv(FNV_OFFSET, id.as_bytes()))
    }
}

impl Fingerprint {
    /// The byte every request for this module carries; it folds all four fingerprint bytes.
    #[must_use]
    pub const fn check(self) -> u8 {
        let [a, b, c, d] = self.0.to_le_bytes();
        a ^ b ^ c ^ d
    }
}

impl Admission {
    #[must_use]
    pub const fn is_urgent(self) -> bool {
        self.0 & ADMISSION_URGENT != 0
    }

    #[must_use]
    pub const fn invocations(self) -> usize {
        (self.0 & ADMISSION_INVOCATIONS) as usize
    }
}

impl ModuleSlot {
    #[must_use]
    pub const fn contains(&self, operation: u8) -> bool {
        operation >= self.base && (operation - self.base) < self.operations
    }
}

impl ModuleCatalog {
    /// Lays modules out from [`MODULE_BASE`] in order; [`ModuleCatalog::fits`] proves a composition at compile time.
    #[must_use]
    pub fn compose(modules: &[&'static ModuleDefinition]) -> Self {
        let mut catalog = Self::default();
        let mut base = MODULE_BASE;
        for module in modules {
            let slot = module.slot(base);
            if catalog.modules.push(slot).is_err() {
                break;
            }
            base = base.saturating_add(slot.operations);
        }
        catalog
    }

    /// Whether these modules fit one node: at most [`MAX_MODULES`], unique keys and enough operation identifiers.
    #[must_use]
    pub const fn fits(modules: &[&'static ModuleDefinition]) -> bool {
        if modules.len() > MAX_MODULES {
            return false;
        }
        let mut total = 0usize;
        let mut index = 0;
        while index < modules.len() {
            let mut other = 0;
            while other < index {
                if modules[index].key.0 == modules[other].key.0 {
                    return false;
                }
                other += 1;
            }
            total += modules[index].operations.len();
            index += 1;
        }
        total <= (MODULE_END - MODULE_BASE) as usize
    }

    #[must_use]
    pub fn find(&self, key: ModuleKey) -> Option<&ModuleSlot> {
        self.modules.iter().find(|slot| slot.key == key)
    }

    /// The slot index serving an operation identifier and the operation's ordinal within it.
    #[must_use]
    pub fn resolve(&self, operation: u8) -> Option<(usize, u8)> {
        self.modules.iter().position(|slot| slot.contains(operation)).map(|index| (index, operation - self.modules[index].base))
    }

    #[must_use]
    pub fn by_base(&self, base: u8) -> Option<&ModuleSlot> {
        self.modules.iter().find(|slot| slot.base == base)
    }
}

impl ModuleRequest {
    /// Encodes an operation for the node whose catalog assigned `slot` to its module.
    pub fn new<O: ModuleOperation>(slot: &ModuleSlot, operation: &O) -> Result<Self, Error> {
        let definition = <O::Module as Module>::DEFINITION;
        if slot.key != definition.key || slot.fingerprint != definition.fingerprint || O::ORDINAL >= slot.operations {
            return Err(Error::UnknownOperation);
        }
        Ok(Self {
            operation: slot.base + O::ORDINAL,
            check: definition.fingerprint.check(),
            admission: O::definition().admission(),
            payload: encode_payload(operation)?,
        })
    }
}

impl ModuleEvent {
    pub fn new<M: Module>(slot: &ModuleSlot, event: &M::Event) -> Result<Self, Error> {
        if slot.key != M::DEFINITION.key {
            return Err(Error::UnknownOperation);
        }
        Ok(Self {
            module: slot.base,
            payload: encode_payload(event)?,
        })
    }
}

impl fmt::Display for ModuleKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:08x}", self.0)
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:08x}", self.0)
    }
}

// Keys And Fingerprints Encode As Four Fixed Little-Endian Bytes, Never As Varints.
impl Serialize for ModuleKey {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.to_le_bytes().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ModuleKey {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <[u8; 4]>::deserialize(deserializer).map(|bytes| Self(u32::from_le_bytes(bytes)))
    }
}

impl Serialize for Fingerprint {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.to_le_bytes().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Fingerprint {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        <[u8; 4]>::deserialize(deserializer).map(|bytes| Self(u32::from_le_bytes(bytes)))
    }
}

/* === Public Functions === */

/// Encodes a module body; a body larger than [`MAX_PAYLOAD`] is a firmware or host defect reported as `Unavailable`.
pub fn encode_payload<T: Serialize + ?Sized>(value: &T) -> Result<Payload, Error> {
    let mut buffer = [0; MAX_PAYLOAD];
    let encoded = postcard::to_slice(value, &mut buffer).map_err(|_| Error::Unavailable)?;
    Payload::from_slice(encoded).map_err(|_| Error::Unavailable)
}

/// Decodes a module body, refusing trailing bytes.
pub fn decode_payload<T: DeserializeOwned>(payload: &[u8]) -> Result<T, Error> {
    match postcard::take_from_bytes(payload) {
        Ok((value, [])) => Ok(value),
        _ => Err(Error::InvalidInput),
    }
}

/// Whether `id` is a dotted module identifier: two or more `[a-z][a-z0-9_]*` segments, at most [`MAX_MODULE_ID`] bytes.
#[must_use]
pub const fn is_module_id(id: &str) -> bool {
    is_dotted_id(id, MAX_MODULE_ID)
}

/// Whether `id` has two or more dotted `[a-z][a-z0-9_]*` segments and at most `max` bytes.
#[must_use]
pub const fn is_dotted_id(id: &str, max: usize) -> bool {
    let bytes = id.as_bytes();
    if bytes.is_empty() || bytes.len() > max {
        return false;
    }
    let mut segments = 0;
    let mut start = 0;
    let mut index = 0;
    while index <= bytes.len() {
        if index == bytes.len() || bytes[index] == b'.' {
            let (_, tail) = bytes.split_at(start);
            let (segment, _) = tail.split_at(index - start);
            if !is_segment(segment) {
                return false;
            }
            segments += 1;
            start = index + 1;
        }
        index += 1;
    }
    segments >= 2
}

/* === Private Functions === */

const fn is_segment(segment: &[u8]) -> bool {
    if segment.is_empty() || !segment[0].is_ascii_lowercase() {
        return false;
    }
    let mut index = 1;
    while index < segment.len() {
        let byte = segment[index];
        if !(byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_') {
            return false;
        }
        index += 1;
    }
    true
}

const fn str_eq(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

const fn fnv(mut hash: u32, bytes: &[u8]) -> u32 {
    let mut index = 0;
    while index < bytes.len() {
        hash ^= bytes[index] as u32;
        hash = hash.wrapping_mul(FNV_PRIME);
        index += 1;
    }
    hash
}

const fn hash_str(hash: u32, value: &str) -> u32 {
    #[expect(clippy::cast_possible_truncation, reason = "schema names are far shorter than 4 GiB")]
    let length = (value.len() as u32).to_le_bytes();
    fnv(fnv(hash, &length), value.as_bytes())
}

const fn hash_types(mut hash: u32, types: &[&NamedType]) -> u32 {
    #[expect(clippy::cast_possible_truncation, reason = "schemas hold far fewer than 4 billion members")]
    let length = (types.len() as u32).to_le_bytes();
    hash = fnv(hash, &length);
    let mut index = 0;
    while index < types.len() {
        hash = hash_type(hash, types[index]);
        index += 1;
    }
    hash
}

const fn hash_type(hash: u32, ty: &NamedType) -> u32 {
    hash_model(hash_str(hash, ty.name), ty.ty)
}

const fn hash_model(hash: u32, model: &DataModelType) -> u32 {
    // Each Data Model Shape Hashes Its Own Tag Ahead Of Its Members, Including Names, So A Renamed Field Changes The
    // Fingerprint Too: Hosts Map JSON Fields By Name.
    match model {
        DataModelType::Bool => fnv(hash, &[0]),
        DataModelType::I8 => fnv(hash, &[1]),
        DataModelType::U8 => fnv(hash, &[2]),
        DataModelType::I16 => fnv(hash, &[3]),
        DataModelType::I32 => fnv(hash, &[4]),
        DataModelType::I64 => fnv(hash, &[5]),
        DataModelType::I128 => fnv(hash, &[6]),
        DataModelType::U16 => fnv(hash, &[7]),
        DataModelType::U32 => fnv(hash, &[8]),
        DataModelType::U64 => fnv(hash, &[9]),
        DataModelType::U128 => fnv(hash, &[10]),
        DataModelType::Usize => fnv(hash, &[11]),
        DataModelType::Isize => fnv(hash, &[12]),
        DataModelType::F32 => fnv(hash, &[13]),
        DataModelType::F64 => fnv(hash, &[14]),
        DataModelType::Char => fnv(hash, &[15]),
        DataModelType::String => fnv(hash, &[16]),
        DataModelType::ByteArray => fnv(hash, &[17]),
        DataModelType::Option(inner) => hash_type(fnv(hash, &[18]), inner),
        DataModelType::Unit => fnv(hash, &[19]),
        DataModelType::UnitStruct => fnv(hash, &[20]),
        DataModelType::NewtypeStruct(inner) => hash_type(fnv(hash, &[21]), inner),
        DataModelType::Seq(inner) => hash_type(fnv(hash, &[22]), inner),
        DataModelType::Tuple(members) => hash_types(fnv(hash, &[23]), members),
        DataModelType::TupleStruct(members) => hash_types(fnv(hash, &[24]), members),
        DataModelType::Map { key, val } => hash_type(hash_type(fnv(hash, &[25]), key), val),
        DataModelType::Struct(fields) => {
            #[expect(clippy::cast_possible_truncation, reason = "schemas hold far fewer than 4 billion members")]
            let mut hash = fnv(fnv(hash, &[26]), &(fields.len() as u32).to_le_bytes());
            let mut index = 0;
            while index < fields.len() {
                hash = hash_type(hash_str(hash, fields[index].name), fields[index].ty);
                index += 1;
            }
            hash
        }
        DataModelType::Enum(variants) => {
            #[expect(clippy::cast_possible_truncation, reason = "schemas hold far fewer than 4 billion members")]
            let mut hash = fnv(fnv(hash, &[27]), &(variants.len() as u32).to_le_bytes());
            let mut index = 0;
            while index < variants.len() {
                hash = hash_str(hash, variants[index].name);
                hash = match variants[index].ty {
                    DataModelVariant::UnitVariant => fnv(hash, &[0]),
                    DataModelVariant::NewtypeVariant(inner) => hash_type(fnv(hash, &[1]), inner),
                    DataModelVariant::TupleVariant(members) => hash_types(fnv(hash, &[2]), members),
                    DataModelVariant::StructVariant(fields) => {
                        #[expect(clippy::cast_possible_truncation, reason = "schemas hold far fewer than 4 billion members")]
                        let mut hash = fnv(fnv(hash, &[3]), &(fields.len() as u32).to_le_bytes());
                        let mut field = 0;
                        while field < fields.len() {
                            hash = hash_type(hash_str(hash, fields[field].name), fields[field].ty);
                            field += 1;
                        }
                        hash
                    }
                };
                index += 1;
            }
            hash
        }
        DataModelType::Schema => fnv(hash, &[28]),
    }
}

/* === Tests === */

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use crate::motion;

    #[test]
    fn module_identifiers() {
        assert!(is_module_id("helios.motion"));
        assert!(is_module_id("acme.relay_bank.v2"));
        assert!(!is_module_id("motion"));
        assert!(!is_module_id("Helios.motion"));
        assert!(!is_module_id("helios..motion"));
        assert!(!is_module_id("helios.motion."));
        assert!(!is_module_id("helios.2motion"));
        assert!(!is_module_id("a.bcdefghijklmnopqrstuvwxyz0123456"));
    }

    #[test]
    fn keys_and_fingerprints_frozen() {
        // FNV-1a Over The Identifier; Changing The Hash Would Orphan Every Deployed Key.
        assert_eq!(ModuleKey::of("helios.motion"), ModuleKey(0xbe19_4119));
        let mut bytes = [0; 8];
        assert_eq!(postcard::to_slice(&ModuleKey(0x0102_0304), &mut bytes).unwrap(), [4, 3, 2, 1]);
        assert_eq!(Fingerprint(0x0102_0304).check(), 4);
    }

    #[test]
    fn motion_definition() {
        let definition = <motion::Motion as Module>::DEFINITION;
        assert_eq!(definition.id, "helios.motion");
        assert_eq!(definition.key, ModuleKey::of("helios.motion"));
        assert_eq!(
            definition.operations.iter().map(|operation| operation.name).collect::<std::vec::Vec<_>>(),
            ["move_to", "move_relative", "move_together", "stop", "set_home", "configure"]
        );
        assert_eq!(<motion::Stop as ModuleOperation>::ORDINAL, 3);
        assert!(motion::Stop::definition().urgent);
        assert_eq!(motion::MoveTogether::definition().admission(), Admission(u8::try_from(MAX_CHANNELS).unwrap()));
        assert_eq!(definition.ordinal("configure"), Some(5));
    }

    #[test]
    fn catalog_assigns_slots() {
        let catalog = ModuleCatalog::compose(&[<motion::Motion as Module>::DEFINITION]);
        let slot = catalog.find(motion::Motion::DEFINITION.key).unwrap();
        assert_eq!(slot.base, MODULE_BASE);
        assert_eq!(slot.operations, 6);
        assert_eq!(catalog.resolve(MODULE_BASE + 3), Some((0, 3)));
        assert_eq!(catalog.resolve(MODULE_BASE + 6), None);
        assert!(ModuleCatalog::fits(&[motion::Motion::DEFINITION]));
        assert!(!ModuleCatalog::fits(&[motion::Motion::DEFINITION, motion::Motion::DEFINITION]));
    }

    #[test]
    fn requests_follow_slot() {
        let slot = motion::Motion::DEFINITION.slot(0x50);
        let request = ModuleRequest::new(&slot, &motion::Stop { channel: crate::node::ChannelId(2) }).unwrap();
        assert_eq!(request.operation, 0x53);
        assert_eq!(request.check, motion::Motion::DEFINITION.fingerprint.check());
        assert!(request.admission.is_urgent());
        assert_eq!(request.payload.as_slice(), [2]);
        let stale = ModuleSlot { fingerprint: Fingerprint(0), ..slot };
        assert_eq!(ModuleRequest::new(&stale, &motion::Stop { channel: crate::node::ChannelId(2) }), Err(Error::UnknownOperation));
        assert_eq!(decode_payload::<motion::Stop>(&[2, 0]), Err(Error::InvalidInput));
    }
}
