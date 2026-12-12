# Feather Example

The in-repo consumer of Hyphos: everything a downstream project owns,
built against the library crates only. CI builds it, and release packaging
takes its UF2 images from here.

| Path | Contents |
| --- | --- |
| `board/` | Feather RP2040 RFM95 board: pins, USB, radio, flash, FeatherWings, peripherals |
| `drivers/` | Peripheral drivers: motor wing steppers, displays, shared buses |
| `nodes/` | The gateway, rotator, and sidecar nodes, one `operations/` file per operation, and their binaries |

The packages depend on `hyphos` (feature `firmware`),
`hyphos-core`, and `hyphos-protocol`, and `nodes/build.rs` calls
`hyphos_build::configure()`. Each binary composes its board and
peripherals, then runs `Firmware::new(runtime, links).run().await`.

Build every node image and flash one:

```sh
mise run dev:cli -- build -p hyphos-nodes -F firmware
mise run dev:cli -- --device <id> flash hyphos-node-sidecar
```

`build` writes `target/hyphos/<binary>.uf2`. The
[board guide](board/README.md) covers wiring, hardware safety, flashing, node
authoring, and field debugging.
