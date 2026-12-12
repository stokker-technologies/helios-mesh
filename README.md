# Helios Mesh

[![Release](https://img.shields.io/github/v/release/stokker-technologies/helios-mesh)](https://github.com/stokker-technologies/helios-mesh/releases)
[![CI](https://github.com/stokker-technologies/helios-mesh/actions/workflows/ci.yml/badge.svg)](https://github.com/stokker-technologies/helios-mesh/actions/workflows/ci.yml)
[![CI / Nightly](https://github.com/stokker-technologies/helios-mesh/actions/workflows/nightly.yml/badge.svg)](https://github.com/stokker-technologies/helios-mesh/actions/workflows/nightly.yml)
[![crates.io](https://img.shields.io/crates/v/helios-mesh)](https://crates.io/crates/helios-mesh)
[![PyPI](https://img.shields.io/pypi/v/helios-mesh)](https://pypi.org/project/helios-mesh/)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

<img src="https://stokkertechnologies.ch/logo.svg" height="256" alt="Stokker Technologies Mark">

[Website](https://github.com/stokker-technologies/helios-mesh) ·
[Getting Started](#quick-start) ·
[Tutorials](examples/feather/board/README.md#authoring-a-node) ·
[Examples](#interfaces) ·
[Documentation](crates/system/helios-mesh/README.md)

**Control embedded nodes over USB and LoRa from Rust or Python.**

Helios Mesh connects an engineering workstation to RP2040 boards that run
motion and GPIO operations. Connect a node directly over USB, or use a Gateway to
reach Rotator and Sidecar nodes over LoRa. The firmware owns timing, queued
work, cancellation, and cleanup; your application uses typed handles.

## Features

- **USB And LoRa Control** [host]

  Use the same node operations through a direct USB connection or a Gateway.
  Select devices by stable six-digit IDs derived from onboard flash identity.

- **Typed Host APIs** [host]

  Discover Gateway, Rotator, and Sidecar nodes and connect to their concrete
  Rust or Python handles. Python bindings include type stubs and asynchronous
  invocation handles.

- **Extensible Nodes**

  A node is a Rust type listing the operations it serves, such as
  `helios.motion.move_to`, each a type with its own request, response, and
  rules; no macros. Nodes report their operations and schema fingerprints,
  the Gateway forwards operations unchanged, and hosts call them typed or by
  identifier with a JSON body.

- **Invocations On Lanes**

  Every call runs as an invocation on the node. Calls on different lanes run
  in parallel, calls on the same lane queue by priority, and hosts await
  completion or request cancellation. Execution and cleanup failures remain
  distinct in invocation results.

- **Leases**

  A node runs writes for one host at a time. The first write takes the lease,
  USB outranks a gateway, and expiry pauses while work runs; releasing the
  lease cancels its work and runs the node's `finalize`.

- **Motion And GPIO**

  Configure two Rotator stepper axes, one lane each, with speed, acceleration, and duty
  limits. Sidecar provides two independent GPIOs with high-impedance, high,
  low, and firmware-timed pulse invocations. Motion is open loop and requires
  homing after each restart.

- **Diagnostics**

  Inspect node status and request counters, read the bounded boot-session
  journal, or record its events to JSONL. Local and remote node diagnostics
  use the same CLI command tree.

- **Firmware Authoring** [firmware]

  Declare nodes, their operations, lanes, and attached hardware in Rust, with
  plain traits and no macros. The board validates pin reservations before starting shared buses.
  See the [firmware guide](examples/feather/board/README.md#authoring-a-node)
  for a complete Sidecar implementation.

## Interfaces

### CLI

Inspect nodes, submit bounded invocations, read diagnostics, and flash compatible firmware.

#### Examples

With a Gateway attached over USB and a Sidecar in its radio network, list
the nodes, inspect one, then schedule a one-second pulse on GPIO 1:

```sh
mise run dev:cli -- nodes
mise run dev:cli -- --node <sidecar-id> status
mise run dev:cli -- --node <sidecar-id> gpio-pulse 1 1000
```

The Sidecar times an active-low pulse locally: it drives the pin low for the
duration, then cleanup releases it to high impedance with a pulled-up high idle.
The CLI waits for the pulse to finish, then releases the node's lease, which
would cancel work still running; a host that loses its connection instead
leaves the pulse running. GPIO 1 is D11 on
the built-in Sidecar image; check the
[hardware and GPIO limits](examples/feather/board/README.md#hardware-and-gpio-safety)
before connecting a load.

### Python

Use typed discovery and asynchronous invocation handles from the native Python extension.

#### Examples

Install the local extension after the build:

```sh
mise run dev:python
```

Run this example with a directly attached Sidecar. It discovers that node,
starts a 250 ms pulse, and waits until execution and cleanup have finished:

```python
import asyncio
from datetime import timedelta

import helios_mesh


async def main():
    devices = await helios_mesh.discover(helios_mesh.NodeKind.SIDECAR)
    if not devices:
        raise RuntimeError("Connect a Sidecar over USB")
    sidecar = await devices[0].connect()
    assert isinstance(sidecar, helios_mesh.SidecarNode)

    invocation = await sidecar.pulse_gpio(
        helios_mesh.AuxGpioId(1), timedelta(milliseconds=250)
    )
    result = await invocation.completed()
    print(result)


asyncio.run(main())
```

The [host contracts](crates/system/helios-mesh/README.md#python-host-api)
describe result handling and gateway connections. The
[Python acceptance stories](crates/system/helios-mesh-python/tests/acceptance/)
exercise native exports, discovery errors, and asynchronous behavior without
physical devices. This pulse example requires the matching board and firmware.

The [Rotator sweep](crates/system/helios-mesh-python/examples/rotator_sweep.py)
configures and homes both axes, then runs opposed relative moves. The
[motor tuning example](crates/system/helios-mesh-python/examples/motor_tuning.py)
explores motion settings. Both control physical hardware; read the
[motor setup](examples/feather/board/README.md#motor-setup)
before running them.

### Rust

Use the public facade for typed host control and firmware authoring.

#### Examples

Inside an async application using the `helios-mesh` crate:

```rust
use helios_mesh::prelude::*;
use std::time::Duration;

let devices = helios_mesh::discover_identifier(kinds::SIDECAR).await?;
let device = devices.first().ok_or(helios_mesh::Error::DeviceNotFound)?;
let ConnectedNode::Sidecar(sidecar) = device.connect().await? else {
    unreachable!("discovery rechecks the node kind")
};

let invocation = sidecar.pulse_gpio(AuxGpioId(1), Duration::from_millis(250)).await?;
let result = invocation.completed().await?;
assert!(result.cleanup_error.is_none());
```

See the [Rust host API](crates/system/helios-mesh/README.md#rust-host-api)
for discovery, typed gateway scans, operation ownership, and cancellation.

### Firmware

Built-in images target Feather RP2040 boards with RFM95 radios:

| Role | Attached Hardware | Purpose |
| --- | --- | --- |
| Gateway | TFT FeatherWing V2 | USB attachment and LoRa coordination |
| Rotator | Motor FeatherWing | Two stepper axes |
| Sidecar | OLED FeatherWing | Two independent GPIOs on D11 and D12 |

#### Examples

On Linux, build and package one profile:

```sh
mise run build --profile dev
mise run package --profile dev
```

`target/package/dev/linux-x86_64/rust/firmware/helios-mesh-firmware-feather-rp2040.zip` contains all
three UF2 images, their matching ELF files in `debug/`, flashing instructions,
and the Apache-2.0 license.
Individual UF2s also remain in `target/package/dev/linux-x86_64/rust/firmware/` for local use. Packaging
consumes the existing build; it does not compile firmware again.

For a blank board, hold BOOTSEL while connecting USB. Copy the role's UF2 to
its mounted `RPI-RP2` volume, or use the CLI with exactly one such volume present:

```sh
mise run dev:cli -- flash target/package/dev/linux-x86_64/rust/firmware/helios-mesh-node-sidecar.uf2
```

Flash one physical board at a time. An already-running, compatible node can
be selected with `--device <id>` to restart into its bootloader and flash.
Read the [flashing guide](examples/feather/board/README.md#firmware-packages-and-flashing)
before updating boards across a protocol change.

## Quick Start

Helios Mesh is pre-1.0. Linux and Windows have native CI coverage; Linux also
builds the RP2040 firmware. Start from source with the pinned toolchain and
[mise](https://mise.jdx.dev).

Linux Rust packaging needs `pkg-config` and the libudev development headers.
On Debian or Ubuntu, install them with
`sudo apt-get install pkg-config libudev-dev`. CI installs these prerequisites
only for Rust packaging through `mise run ci:prerequisites -- --firmware`. The
`package:rust` task selects the pinned firmware converter on Linux, including
when called through `package` or a local release rehearsal.

```sh
git clone https://github.com/stokker-technologies/helios-mesh.git
cd helios-mesh
mise trust
mise run prepare
mise run build --profile dev
mise run dev:cli -- --help
```

The help command needs no hardware. To inspect an already-flashed node,
connect it over USB and run:

```sh
mise run dev:cli -- status
mise run dev:cli -- describe
```

With one attached node, selection is automatic. With multiple nodes, the
single Gateway takes precedence; otherwise use `--device <six-digit-id>` or
`--port <serial-port>`. Add `--node <six-digit-id>` to address a remote node
through a Gateway. See [device selection](crates/system/helios-mesh/README.md#device-selection)
for examples and Linux serial permissions.

For a blank board, follow [Firmware](#firmware). Hardware must match the image's
declared attachments, and RFM95 radios need suitable antennas before power-up.
The [board guide](examples/feather/board/README.md)
owns wiring and electrical precautions.

For contributor setup, task outputs, and validation, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Contributing

Bug reports, focused fixes, hardware observations, and examples are welcome.
See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, validation, and pull requests.

## About

Helios Mesh is developed by [Stokker Technologies](https://github.com/stokker-technologies).

Helios Mesh is in active development before 1.0. Pin the revision you use and
expect API changes before 1.0. The wire protocol is version **22** and requires
an exact match between host software and every participating board.

Native Linux and Windows CI validates host behavior and wheel imports. Linux
cross-compiles all three firmware images. These checks do not establish
physical RF or electrical behavior, and macOS is not certified by CI.

Stable releases provide [CLI and firmware downloads](https://github.com/stokker-technologies/helios-mesh/releases),
[PyPI wheels](https://pypi.org/project/helios-mesh/), and [Rust libraries](https://crates.io/crates/helios-mesh).
Use `helios-mesh = "0.1"` in Cargo or `uv add helios-mesh` for Python. Install the `helios-mesh` command with
[mise](https://mise.jdx.dev) by adding it to the project's `mise.toml`, with a release version or `nightly`:

```toml
[tools."github:stokker-technologies/helios-mesh"]
version = "0.1.6"
platforms.windows-x64 = { asset_pattern = "helios-mesh-cli-*-x86_64-pc-windows-msvc.zip" }
platforms.linux-x64 = { asset_pattern = "helios-mesh-cli-*-x86_64-unknown-linux-gnu.tar.gz" }
```

```sh
mise install
helios-mesh --version
```

A Python project keeps `uv` and this entry in one `mise.toml` and the `helios-mesh` package at the same version in
`pyproject.toml`. `helios-mesh new <directory>` writes a firmware workspace whose `mise.toml` already pins the
command to the release that created it.

Each release ships the same file layout as Dokime and Harmos:

| Download | Contents |
| --- | --- |
| `helios-mesh-cli-<version>-<target>.tar.gz` / `.zip` | The `helios-mesh` command with `LICENSE`, `README.md`, `CHANGELOG.md`, `NOTICE` and `THIRD-PARTY-NOTICES` |
| `helios-mesh-firmware-<version>-thumbv6m-none-eabi.zip` | Feather RP2040 UF2 images, their ELF files and flashing notes |
| `helios_mesh-<version>-cp310-abi3-<platform>.whl` | The Python wheels also published to PyPI |
| `helios-mesh-compliance-<version>.zip` | License notices and CycloneDX inventories of the locked Cargo graph per target |
| `release.json` | Release notes and a manifest of every download with its kind, platform, URL, size and SHA-256 |
| `SHA256SUMS` | Checksums of every other download |
The mutable [nightly prerelease](https://github.com/stokker-technologies/helios-mesh/releases/tag/nightly)
contains a release-profile build of changed `dev`; its notes record independent suite results.

Follow [issues](https://github.com/stokker-technologies/helios-mesh/issues)
for development discussions. GitHub is authoritative;
[GitLab](https://gitlab.com/stokker-technologies/open-source/helios-mesh)
is a one-way mirror with CI disabled.

Helios Mesh is licensed under [Apache-2.0](LICENSE).
