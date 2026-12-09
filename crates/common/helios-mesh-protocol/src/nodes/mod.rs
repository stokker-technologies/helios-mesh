/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// Node kinds: dotted labels a firmware binary reports. What a node can do comes from its operations and modules.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports

// Local Imports

/* === Constants === */

/// The longest node kind label.
pub const MAX_NODE_KIND: usize = 24;

/// The gateway binary: a USB coordinator that forwards operations to mesh nodes.
pub const GATEWAY: &str = "helios.gateway";

/// The rotator binary: two rotational channels served by the `helios.motion` module.
pub const ROTATOR: &str = "helios.rotator";

/// The sidecar binary: auxiliary GPIO only.
pub const SIDECAR: &str = "helios.sidecar";

/* === Macros === */

/* === Type Aliases === */

pub type NodeKind = heapless::String<MAX_NODE_KIND>;

/* === Structs === */

/* === Enums === */

/* === Traits === */

/* === Implementations === */

/* === Public Functions === */

/// Whether `kind` is a dotted node kind such as `acme.greenhouse`, of at most [`MAX_NODE_KIND`] bytes.
#[must_use]
pub const fn is_node_kind(kind: &str) -> bool {
    crate::module::is_dotted_id(kind, MAX_NODE_KIND)
}

/// A node kind label; `None` unless [`is_node_kind`] accepts it.
#[must_use]
pub fn node_kind(kind: &str) -> Option<NodeKind> {
    if is_node_kind(kind) { NodeKind::try_from(kind).ok() } else { None }
}

/* === Private Functions === */

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_kinds_dotted() {
        for kind in [GATEWAY, ROTATOR, SIDECAR, "acme.greenhouse"] {
            assert_eq!(node_kind(kind).as_deref(), Some(kind));
        }
        assert_eq!(node_kind("Rotator"), None);
        assert_eq!(node_kind("rotator"), None);
        assert_eq!(node_kind("acme.a_very_long_node_kind"), None);
    }
}
