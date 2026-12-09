# Helios Mesh Host Contracts

Helios Mesh has one public Rust facade, `helios_mesh`, used by host applications and firmware
authors. Host support is the default feature. Firmware uses
`default-features = false, features = ["firmware"]`. The Python adapter mirrors
the typed host API through PyO3.

## Crate Boundaries

The optional `testing` feature supplies an in-process byte-stream backend under
`helios_mesh::testing`. Host integration stories use it to drive the real framing,
request, typed-handle, and invocation logic without USB hardware. The local
`test:rust:extended` task enables this feature; ordinary host and Python users
use the default features.

| Crate | Responsibility |
| --- | --- |
| `helios-mesh-protocol` | Shared wire types, node metadata, request and response catalogs |
| `helios_mesh` | Public types, USB discovery, typed handles, firmware authoring exports |
| `helios-mesh-macros` | Node metadata, typed route dispatch, job catalog delegation |
| `helios-mesh-core` | Shared dispatcher, jobs, storage, mesh, diagnostics, UI projection |
| `helios-mesh-board-feather-rp2040` | Validated wiring and exclusive board resource grants |
| `helios-mesh-drivers` | Peripheral drivers and motor timing residents |
| `helios-mesh-nodes` | Node definitions, jobs, hardware declarations, firmware entry points |
| `helios-mesh-cli`, `helios-mesh-python` | Thin adapters over `helios_mesh` |

## Identity, Kinds, And Modules

Helios mirrors a Harmos host. The node runtime is the host: it owns
admission, invocations, events, the journal, and the mesh. Modules are its
plugins: each declares a dotted id such as `helios.motion`, its operations,
and their typed request, response, and event payloads. A firmware binary
composes the modules it serves at compile time. The Gateway is an opaque
router, and the host library is the client.

`NodeInfo` contains `id`, `kind`, and `firmware`. `kind` is a dotted label of
at most 24 bytes, such as `helios.gateway`, `helios.rotator`, or
`helios.sidecar` (`helios_mesh::kinds`). It names a firmware build for people
and selection; it implies no API. What a node serves is its runtime
operations plus the modules `node.modules` reports, so a host may control a
kind it has never seen.

Requests, responses, event payloads, and errors encode as a one-byte
identifier followed by a body, never as an enum position; see
[Operations And Invocations](#operations-and-invocations).

The Rust catalog locations are:

| Catalog | Registration | Implementations |
| --- | --- | --- |
| Node kinds | `helios-mesh-protocol/src/nodes/mod.rs` | One constant per built kind |
| Runtime requests and responses | `helios-mesh-protocol/src/wire/mod.rs` | `node.rs`, `gateway.rs` |
| Module contract | `helios-mesh-protocol/src/module.rs` | `module!` declarations, such as `wire/motion/mod.rs` |
| Operation identifiers | `helios-mesh-protocol/src/wire/operation.rs` | One table row per runtime operation |
| Sidecar jobs | `helios-mesh-nodes/src/nodes/sidecar/jobs/mod.rs` | `pulse.rs` |
| Rotator jobs | `helios-mesh-nodes/src/nodes/rotator/jobs/mod.rs` | `turn.rs`, `home.rs`, `stop.rs` |
| FeatherWings | `helios-mesh-board-feather-rp2040/src/wings/mod.rs` | Wing-specific wiring files |

### Operations And Invocations

Helios follows the Harmos vocabulary. An operation is what a host calls: a
dotted name such as `node.status` or `helios.motion.move_to`, its USB, mesh,
and write rules, and its typed input and output. An invocation is one call
whose work outlives its response, such as a move or a pulse, identified by its
`InvocationId`; shorter calls are correlated by request ID alone. A job
executes an invocation's work inside the firmware.

Operation identifiers are one byte, split in two ranges:

- `0x00`-`0x3F` are runtime operations. `wire::operation::OPERATIONS` lists
  them; firmware admission reads the same table, and the
  `operation_table_frozen` test pins it. A change to anything a runtime
  operation carries gives it a new identifier; never reuse or renumber one.
- `0x40`-`0xFE` are module slots, assigned per node. A node composes up to six
  modules in declaration order from `0x40`; each takes one identifier per
  operation, in the order its `module!` declaration lists them.
  `node.modules` returns the catalog: each module's key (FNV-1a of its id),
  fingerprint, base identifier, and operation count. `0xFF` stays the error
  response tag.

A module's fingerprint hashes its id, its operation names and rules, and the
postcard schemas of its request, response, and event types. The host refuses
a module whose fingerprint differs from its own definition
(`Error::ModuleMismatch`) instead of guessing at the encoding, as a Harmos host
refuses a mismatched plugin contract. Every module request also carries one
check byte folded from the fingerprint, so a node answers a stale host with
`UnknownOperation`; the host then reloads the catalog once and retries.

A module request carries an admission byte copied from the operation's
definition: whether it is urgent and how many invocations it may start. A
module operation that starts work answers with the runtime `Accepted`
response, listing each `(channel, invocation)` it started, and reports
progress as module events tagged with the module's base slot. The Gateway
forwards module requests, responses, and events without decoding them: it
schedules urgent requests (such as `helios.motion.stop`) ahead of others and
tracks invocations from `Accepted`, so new modules need no Gateway changes.

`node.describe` returns the runtime operations a node serves
(`NodeDescription::operations`); `node.cancel_invocation` answers with the
invocation's snapshot as cancellation left it: terminal, or still `Active`
while its cleanup runs, matching Harmos's cancel. Wire version 16 freezes the
frame header (version, request ID, destination) and these rules:

- A new runtime operation is a new table row with an unused identifier. Older
  firmware answers it with `UnknownOperation` instead of failing the whole
  frame, so the host reports `Unsupported`.
- A frame from another wire version, or with an unreadable body, is answered
  with `UnsupportedVersion` or `InvalidInput` carrying its request ID, over
  USB and over the mesh.
- New error codes and event kinds carry no payload that later fields depend
  on: a host decodes an unknown code as `Error::Unknown` and an unknown event
  as `EventPayload::Unknown`, which still advances the event cursor.
- A module request body holds at most 96 bytes; over the mesh, the whole
  request must also fit one 96-byte packet with its header.

## Rust Host API

Use `helios_mesh::prelude::*` for shared protocol types and macros, host discovery
and typed handles, and firmware authoring types when their features are enabled.
Board and wing types additionally require an ARM target and the `firmware` feature.
The same items remain available through their existing crate paths.

```rust
use helios_mesh::prelude::*;
use std::time::Duration;

let devices = helios_mesh::discover_kind(kinds::SIDECAR).await?;
let device = devices.first().ok_or(helios_mesh::Error::DeviceNotFound)?;
let ConnectedNode::Sidecar(sidecar) = device.connect().await? else {
    unreachable!("the discovery entry rechecks identity and kind")
};

let invocation = sidecar.pulse_gpio(AuxGpioId(1), Duration::from_millis(250)).await?;
let snapshot = invocation.completed().await?;
assert!(snapshot.cleanup_error.is_none());
let status = sidecar.node().status().await?;
```

`discover()` enumerates and handshakes all attached Helios Mesh USB devices;
`discover_kind(kinds::GATEWAY)` filters by the firmware's declared kind.
Opening a discovered entry rechecks both its device ID and kind.
`SidecarNode::connect`, `RotatorNode::connect`, and `GatewayNode::connect`
accept a `DeviceSelector` for direct selection.

Gateway returns the same typed enum for mesh nodes:

```rust
use helios_mesh::prelude::*;

let gateway = GatewayNode::connect(DeviceSelector::Only).await?;
let summary = gateway.scan_one(Some(kinds::ROTATOR)).await?;
let ConnectedNode::Rotator(rotator) = gateway.connect_node(summary).await? else {
    unreachable!()
};
let channels = rotator.channels().await?;
```

`NodeHandle` exposes runtime requests, the typed `request<C: Call>` escape
hatch, and module operations. GPIO methods belong to `SidecarNode`; motion
configuration and axes belong to `RotatorNode`; mesh scans belong to
`GatewayNode`. A kind without a typed handle connects as
`ConnectedNode::Generic(NodeHandle)`.

Module operations are called through the node's catalog, typed or by name:

```rust
use helios_mesh::prelude::*;

let accepted = node.call(Stop { channel: ChannelId(1) }).await?.invocation()?;
let reply = node.operation("helios.motion.stop", &serde_json::json!({ "channel": 1 })).await?;
```

`call` encodes a `ModuleOperation` from its Rust type. `operation` encodes a
JSON body against a registered `ModuleDescriptor`: the module's operations and
postcard schemas as JSON, so tools can drive a module they were not compiled
with. `helios.motion` is always registered; `modules::register` adds others,
and `ModuleDescriptor::of::<M>().to_json()` exports one from firmware sources.

## Python Host API

```python
import asyncio
from datetime import timedelta
import helios_mesh

async def main():
    devices = await helios_mesh.discover(helios_mesh.NodeKind.SIDECAR)
    sidecar = await devices[0].connect()
    assert isinstance(sidecar, helios_mesh.SidecarNode)

    invocation = await sidecar.pulse_gpio(helios_mesh.AuxGpioId(1), timedelta(milliseconds=250))
    snapshot = await invocation.completed()
    assert snapshot.cleanup_error is None
    print(sidecar.id, devices[0].kind)

asyncio.run(main())
```

Use `await helios_mesh.discover(helios_mesh.NodeKind.GATEWAY)` to find gateways. For mesh
selection, `await gateway.scan_one(helios_mesh.NodeKind.ROTATOR)` followed by
`await gateway.connect_node(summary)` returns a `RotatorNode` instance. Kinds
are plain strings, so any dotted label works. The published stubs express the
dynamic connection result as a union of the concrete classes and `NodeHandle`,
used for kinds without a typed class, allowing `isinstance` narrowing.

`await node.modules()` lists a node's modules, and
`await node.operation("helios.motion.stop", {"channel": 1})` calls a module
operation with a JSON-compatible body. `helios_mesh.register_module(json)`
registers another module's descriptor; module mismatches raise `ModuleError`.

## Device Selection

The CLI uses one command tree. With exactly one node attached over USB, that
node is selected automatically. With several attached, the single Gateway
takes precedence; otherwise select the attachment with `--device <id>` or
`--port <serial-port>`. IDs have six decimal digits. `--node <id>` addresses a
remote node through the selected Gateway; without it, commands address the
attached node itself.

```sh
mise run dev:cli -- --device 273282 status
mise run dev:cli -- --device 273282 --node 566114 status
mise run dev:cli -- --port /dev/ttyACM1 status
```

Ambiguous-device errors list the attached nodes. Remote addressing requires a
Gateway, and gateway brokerage commands such as `nodes` remain gateway-only.
USB product strings retain the `Helios Node Mesh` prefix, preserving discovery
across the rename. Node kinds use the `helios.*` labels above.

On Linux, grant the current user access to the serial device. Fedora and Debian
family systems commonly use `sudo usermod -aG dialout $USER`, followed by a new
login. Windows exposes the node as a COM port without an additional driver.

The Python distribution is named `helios-mesh` and imports as `helios_mesh`.
Build with `mise run build --profile dev`; `mise run dev:python` installs the
extension for local development. Wheels are ABI3 packages for each native host.
Stable releases publish Rust libraries to crates.io, ABI3 wheels to PyPI, and CLI and firmware downloads to GitHub.
Protected `ci.yml` jobs use trusted publishing in the `release` environment.
Source builds do not require a published package.

## Operation Ownership

`RotatorNode` owns `configure` and `axes`; `SidecarNode` owns `set_gpio` and
`pulse_gpio`. Python invocations are native awaitables, so independent channels
can run with `asyncio.gather`. `invocation.cancel()` requests cleanup without
terminating the worker and returns the snapshot cancellation left; await
`settled()` for the final state. Disconnecting the host does not cancel admitted work.
Execution and cleanup failures remain distinct in invocation snapshots.

Universal requests live on the typed handle's `node()` accessor in Rust and
`node` property in Python. `NodeHandle` provides universal access directly.
Firmware resources and bounded queues belong to their initialized channels;
the node macro supplies worker tasks and permanent storage. Completion futures
compose with Embassy `join`.

## Transport And Diagnostics

USB has one framing reader and writer and correlates concurrent requests by
request ID. Callers do not hold a connection-wide lock while awaiting responses;
completed requests can return out of order. A corrupt frame costs one frame,
not the connection. The half-duplex radio resident exclusively owns the RFM95
and executes one selected transaction at a time.

LoRa exchanges use a random boot-session ID, a 32-bit request ID, three bounded
interactive attempts, a fixed low-latency retry interval, and receiver-side
response replay. Retries reuse the same session/request pair. Background
discovery and maintenance use one short attempt rather than a foreground retry
budget. Long-running requests return an invocation ID on admission; status reads
the worker's completion state, including cleanup errors.

### Remote Readiness And Refusals

`GatewayNode::connect` verifies the USB gateway only. `remote(id)` constructs an
addressed handle without probing it; `SidecarNode::from_handle` sends `Describe`
and verifies the returned type. Neither gateway connection nor a cached roster
entry guarantees a live radio exchange. `scan` reads that cached roster.

For a registered node, an exhausted radio exchange returns `Unavailable`; an
unsuccessful probe of an unknown ID returns `NotFound`. Three 200 ms receive
windows with 20 ms between attempts can therefore refuse a remote conversion
within roughly a second, before the host's 20-second remote timeout. A malformed
packet is discarded within the same receive window; unrelated packets do not
restart its deadline. Radio driver failures can also abort an exchange.

Retrying a read such as `Describe` is safe, within the caller's existing overall
deadline. A new mutation call uses a new request ID: do not blindly retry an
uncertain admission, because its physical work may already have started. Firmware
retries retain the original ID and replay the response. `Unavailable` also covers
missing or faulted channel resources, failed configuration persistence, motor
driver failure or completion timeout, job deadline expiry, and exhaustion of a
channel's 24-bit invocation sequence until reboot. Repeated calls cannot repair
every cause. A stale roster entry can persist until both eight consecutive
failures and four minutes of silence justify eviction.

There is no fleet-readiness API today. Prefer a future explicit, deadline-bounded
remote probe over waiting for the entire fleet inside USB gateway connection:
the fleet is dynamic, and one absent leaf must not delay local gateway use.
Such an API would establish only that one node answered a read at that instant.

### Multi-Node Bounds

The Gateway has capacity for 16 registered nodes and 32 pending radio jobs,
including two emergency slots. Selection orders emergency, interactive,
invocation, maintenance, and discovery work, then deadline and least-recently
served node. Maintenance deadlines are staggered over thirty seconds; an
arriving host request takes precedence over new background work. Node listings
are paged in stable ID order. Best-effort broadcast discovery continues while
nodes are registered so newly powered nodes can join without a Gateway restart.

These are shared bounds, not per-node credits: the host allows 16 in-flight USB
requests, but firmware retains only eight pending forwards. Excess forwards or
scheduled work return `Busy`. Firmware has eight input slots, eight USB response
slots with oldest-response eviction, six cached radio replies per node, and one
mesh reply slot for its single radio resident. Nearby/UI observations hold 16
peers. Each job channel defaults to four queued jobs and 128 history records;
the gateway tracks 64 invocations across leaves. The two motor/GPIO channels and
two emergency slots are not two-peer limits.

Radio routing is a gateway-to-leaf star on one channel, not multi-hop relaying.
Each leaf has its own request sequence at the gateway; duplicate detection uses
source ID, source boot session, and request ID at the receiving node. Distinct
physical boards must have distinct six-digit IDs; there is no duplicate-ID
negotiation. Write binding belongs to each leaf, so adding another leaf does not
take another leaf's binding. `BoundElsewhere` rejects writes from another gateway;
reads, including the typed-handle `Describe`, remain open.

The deterministic firmware harness in `helios-mesh-core/tests/jobs/mesh.rs` drives
the production gateway dispatcher, coordinator, link, and codec with scheduled
chip-level packet arrivals. It covers 2, 3, 4, 8, and 17 total nodes, roster paging,
addressing, lost-reply replay, queue saturation, malformed frames, and receive
deadlines. Host transport coverage checks concurrent typed handles and reversed
responses at the same sizes. These tests prescribe packet delivery; they do not
model RF capture, airtime overlap, signal strength, or board scheduling.

Transport establishes request origin; caller metadata does not establish it.
Gateway brokerage arriving over radio is rejected before replay and dispatch.
Ordinary node reads remain open over radio; mutations use the firmware's
[write binding](../../firmware/helios-mesh-board-feather-rp2040/README.md#radio-write-binding).
A radio source ID is a transport identity, not a cryptographically authenticated
principal. USB bypasses this radio write binding.

`diagnostics` projects the selected node's live request counters; `events` reads
its bounded in-memory journal. `record journal.jsonl` follows events into the
versioned `helios_mesh::journal` record schema. Recording does not await or fill
the behavioral mailbox. Journal sequence numbers and boot-relative timestamps
are local to each node; compare intervals and ordering rather than absolute
timestamps between boards. Capture evidence before rebooting.

`restart` reboots the selected attached node; `--node <id> restart` forwards
the request and follows radio write-binding admission. `--bootloader` enters
the selected node's USB BOOTSEL mode.

Connection requests include queueing, USB writing and response waiting in their existing deadline.
A stalled or partially written USB frame terminates the driver and its reader, releasing the transport; reconnect before issuing another command.
GPIO writes and pulses are never replayed automatically after an uncertain acknowledgement.
Host `tracing` events report the node, request type, remote route, deadline and failure; gateway probe events also name the USB port.
The application owns subscriber installation and capturing those messages. Serial-open errors include the port in their returned error.
