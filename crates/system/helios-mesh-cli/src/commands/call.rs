/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// `call`: invoke any operation a node serves by its dotted identifier, with a JSON request.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports
use clap::Args as ClapArgs;

// Local Imports
use crate::error::Result;
use helios_mesh::NodeHandle;

/* === Constants === */

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

#[derive(Debug, ClapArgs)]
pub(crate) struct Args {
    /// The operation's dotted identifier, such as `acme.lamp.blink`; `descriptor` lists them.
    operation: String,

    /// The request as JSON, shaped by the operation's request schema; `null` when omitted.
    #[arg(default_value = "null")]
    request: String,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

/* === Public Functions === */

/// Waits for the invocation to complete and prints its response as JSON.
pub(crate) async fn run(node: &NodeHandle, args: Args) -> Result<()> {
    let request: serde_json::Value = serde_json::from_str(&args.request)?;
    let response = node.operation(&args.operation, &request).await?;
    println!("{}", serde_json::to_string_pretty(&response)?);
    Ok(())
}

/* === Private Functions === */

/* === Tests === */
