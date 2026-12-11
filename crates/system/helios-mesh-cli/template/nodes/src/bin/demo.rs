//! The demo node's RP2040 image: the Feather board, its optional LoRa radio, and the node runtime.

#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::Spawner;
use panic_probe as _;
use static_cell::StaticCell;

use {{crate}}_nodes::Demo;
use helios_mesh_board_feather_rp2040::{self as board, peripherals};
use helios_mesh_core::{
    boot::Boot,
    firmware::Firmware,
    link::{LinkManager, usb::UsbLink},
    node::{self, Node as _},
    peripheral::{self, Optional},
};

static NODE: StaticCell<node::Runtime<Demo, board::Storage, board::Platform>> = StaticCell::new();
static LINKS: StaticCell<Links> = StaticCell::new();

type Links = LinkManager<board::UsbReader, board::UsbWriter, board::RadioLink>;

/// Every peripheral this image may use, checked against the board's pins at compile time.
type Peripherals = (Optional<peripherals::LoraRadio>,);

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    peripheral::verified::<peripherals::FeatherRp2040Rfm95, Peripherals>();
    let hardware = defmt::unwrap!(board::Hardware::new().validate());
    let mut board = board::Board::start(spawner, Demo::METADATA.identifier, hardware).await;
    let mut boot = Boot::new();
    let radio = defmt::unwrap!(boot.initialize::<Optional<peripherals::LoraRadio>>(board.radio.take()).await);
    let boot = boot.seal();
    defmt::assert!(boot.declares::<Peripherals>());
    let runtime = NODE.init(node::Runtime::compose(
        board.identity,
        node::storage::FlashStorage::new(board.flash),
        board.platform,
        boot,
        Demo::new(),
    ));
    defmt::info!("{{identifier}} ready id={}", board.identity.node.0);
    let (usb_reader, usb_writer) = board.usb;
    let firmware = Firmware::new(runtime, LINKS.init(LinkManager::new(UsbLink::new(usb_reader, usb_writer), radio)));
    firmware.run().await
}
