/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

//! Build-script helper for Helios Mesh firmware.
//!
//! Call [`configure`] from a firmware package's `build.rs`. It writes the RP2040 memory layout and, when the package is
//! built for a bare-metal ARM target, links its binaries with `cortex-m-rt` and `defmt`. Host builds of the same package
//! (its unit tests) are left alone.
//!
//! ```no_run
//! // build.rs
//! helios_mesh_build::configure();
//! ```

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports
use std::{
    env,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

// Third Party Imports

// Local Imports

/* === Constants === */

/// Linker arguments every firmware binary needs: `cortex-m-rt`'s script, then `defmt`'s.
pub const LINK_ARGS: [&str; 3] = ["--nmagic", "-Tlink.x", "-Tdefmt.x"];

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/// The memory of an RP2040 board: its external flash and the chip's SRAM.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Memory {
    /// External QSPI flash, in KiB.
    pub flash_kib: u32,

    /// SRAM, in KiB.
    pub ram_kib: u32,
}

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Memory {
    /// The smallest flash an RP2040 board ships with (2 MiB) and the chip's 264 KiB of SRAM; every RP2040 board fits it.
    pub const RP2040: Self = Self { flash_kib: 2048, ram_kib: 264 };

    /// Sets the flash size, for a board with more than 2 MiB.
    #[must_use]
    pub const fn flash_kib(mut self, flash_kib: u32) -> Self {
        self.flash_kib = flash_kib;
        self
    }

    /// The `memory.x` linker script: the second-stage bootloader, then the application, in flash.
    #[must_use]
    pub fn script(&self) -> String {
        let mut script = String::new();
        let _ = writeln!(script, "MEMORY");
        let _ = writeln!(script, "{{");
        let _ = writeln!(script, "  BOOT2 : ORIGIN = 0x10000000, LENGTH = 0x100");
        let _ = writeln!(script, "  FLASH : ORIGIN = 0x10000100, LENGTH = {}K - 0x100", self.flash_kib);
        let _ = writeln!(script, "  RAM   : ORIGIN = 0x20000000, LENGTH = {}K", self.ram_kib);
        let _ = writeln!(script, "}}");
        let _ = writeln!(script);
        let _ = writeln!(script, "SECTIONS {{");
        let _ = writeln!(script, "  .boot2 ORIGIN(BOOT2) :");
        let _ = writeln!(script, "  {{");
        let _ = writeln!(script, "    KEEP(*(.boot2));");
        let _ = writeln!(script, "  }} > BOOT2");
        let _ = writeln!(script, "}} INSERT BEFORE .text;");
        script
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::RP2040
    }
}

/* === Public Functions === */

/// Configures a firmware package for the default RP2040 memory layout ([`Memory::RP2040`]).
///
/// # Panics
///
/// Outside a build script, or when `OUT_DIR` cannot be written.
pub fn configure() {
    configure_with(Memory::RP2040);
}

/// Configures a firmware package for a board's memory layout.
///
/// # Panics
///
/// Outside a build script, or when `OUT_DIR` cannot be written.
pub fn configure_with(memory: Memory) {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo for build scripts"));
    let target = env::var("TARGET").unwrap_or_default();
    for directive in directives(&out, &target, memory) {
        println!("{directive}");
    }
}

/* === Private Functions === */

/// Writes `memory.x` into `out` and returns the Cargo directives for `target`.
fn directives(out: &Path, target: &str, memory: Memory) -> Vec<String> {
    fs::write(out.join("memory.x"), memory.script()).expect("write memory.x into OUT_DIR");
    let mut directives = vec![format!("cargo:rustc-link-search={}", out.display()), "cargo:rerun-if-changed=build.rs".to_owned()];
    // Only bare-metal ARM binaries take the firmware link scripts; host tests of the same package link normally.
    if target.starts_with("thumb") && target.ends_with("-none-eabi") {
        directives.extend(LINK_ARGS.iter().map(|argument| format!("cargo:rustc-link-arg-bins={argument}")));
    }
    directives
}

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firmware_target_links_scripts() {
        let out = tempfile::tempdir().unwrap();
        let directives = directives(out.path(), "thumbv6m-none-eabi", Memory::RP2040);
        assert!(directives.contains(&"cargo:rustc-link-arg-bins=-Tlink.x".to_owned()));
        assert!(directives.contains(&"cargo:rustc-link-arg-bins=-Tdefmt.x".to_owned()));
        let script = fs::read_to_string(out.path().join("memory.x")).unwrap();
        assert!(script.contains("LENGTH = 2048K - 0x100"));
        assert!(script.contains("LENGTH = 264K"));
    }

    #[test]
    fn host_target_links_normally() {
        let out = tempfile::tempdir().unwrap();
        let directives = directives(out.path(), "x86_64-unknown-linux-gnu", Memory::RP2040.flash_kib(8192));
        assert!(!directives.iter().any(|directive| directive.contains("link-arg")));
        assert!(fs::read_to_string(out.path().join("memory.x")).unwrap().contains("LENGTH = 8192K - 0x100"));
    }
}
