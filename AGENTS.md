# Repository Instructions

Helios Mesh is a Rust library, gateway, and Python package for controlling
RP2040 LoRa mesh nodes (Feather RP2040 RFM95). Read
[CONTRIBUTING.md](CONTRIBUTING.md) for the full task and CI reference.

## Layout

| Path | Contents |
| --- | --- |
| `crates/common/helios-mesh-protocol` | Wire types, operation table, `module!` contracts |
| `crates/system/helios-mesh` | Public Rust facade for hosts and firmware authors |
| `crates/system/helios-mesh-{cli,python,macros}` | CLI, PyO3 adapter, authoring macros |
| `crates/firmware/helios-mesh-core` | Node runtime: dispatcher, invocations, journal, mesh |
| `crates/firmware/helios-mesh-{nodes,drivers,board-feather-rp2040}` | Node images, drivers, board wiring |
| `tools/python` | Project automation behind the mise tasks |
| `tools/project.toml`, `.stkr/project.toml` | Runtime policy; local authoring metadata |

Contracts live in `crates/system/helios-mesh/README.md` (host API, wire rules)
and `crates/firmware/helios-mesh-board-feather-rp2040/README.md` (hardware,
wiring, flashing). Update them in the same change as the behavior.

## Vocabulary

Follow Harmos. The node runtime is the host; modules are compile-time plugins
with dotted ids (`helios.motion`). Hosts call **operations** by dotted name
(`node.status`, `helios.motion.move_to`); work that outlives its response is an
**invocation**, executed by a firmware job. Node kinds are dotted labels
(`helios.gateway`, `helios.rotator`, `helios.sidecar`). The Gateway is an
opaque router.

## Protocol

- The wire version is 16. Breaking changes are fine before 1.0; no backwards
  compatibility is kept. Any wire change bumps the version and ships host and
  firmware together.
- Runtime operation ids (`0x00`-`0x3F`) are never reused or renumbered; module
  operations take per-node slots from `0x40`.
- Firmware updates are USB only (1200-baud touch into BOOTSEL); no OTA.

## Tasks

Use mise tasks, not ad hoc commands. Run `mise run prepare` once, then:

- `mise run format` before committing.
- `mise run check` (or `-- --language rust|python|repository`): taplo,
  cargo-machete, clippy with warnings denied, Python lints, workflow syntax.
- `mise run build:rust:focused -- test <cargo args> -- <filter>` for targeted
  Rust tests; `mise run test -- --language <l> --layer <layer>` for one lane.

Run targeted checks locally; hosted CI covers Linux and Windows (both
required) and builds all RP2040 images on Linux. Hardware flashing and RF tests
need an explicit decision and physical setup.

## Workflow

- Branch from `dev`, use Conventional Commits, open one PR into `dev`, squash
  merge. Releases bump versions in `chore(release): prepare vX` commits.
- Use git only; never jj.
- Workspace crates and firmware share one version. Cargo owns dependencies and
  licensing (Apache-2.0); mise owns build, test, and package recipes.
- GitHub is authoritative; GitLab is a one-way mirror.
- Keep specifications, machine state, and diagnostics under the ignored
  `.stkr/` paths. `AGENTS.md` is hand-owned; `CLAUDE.md` only references it.
