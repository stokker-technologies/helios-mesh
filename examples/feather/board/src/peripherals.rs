/* ***
 *
 * Helios Mesh
 *
 * SPDX-License-Identifier: Apache-2.0
 *
 * ***
 */

// The Feather RP2040 RFM95 as a Helios board, and its radio and wings as Helios peripherals.

/* === Modules === */

/* === Re-Exports === */

/* === Imports === */

// Standard Library Imports

// Third Party Imports

// Local Imports
use helios_mesh_core::peripheral::{Board, Capabilities, Claim, Electrical, Level, PinDefinition, Role};
use helios_mesh_protocol::contract::Metadata;

/* === Constants === */

const DIGITAL: Capabilities = Capabilities::DIGITAL.with(Capabilities::PWM);
const ANALOG: Capabilities = DIGITAL.with(Capabilities::ANALOG);

/// The onboard RFM95 radio; it shares the header SPI bus behind its own internal chip select.
pub const RADIO: Metadata = Metadata::new("adafruit.rfm95", "RFM95 LoRa radio");

/// Adafruit product 3315, standard jumpers.
pub const TFT_FEATHERWING_V2: Metadata = Metadata::new("adafruit.tft_featherwing_v2", "2.4\" TFT FeatherWing V2");

/// Adafruit product 4650, standard jumpers.
pub const OLED_FEATHERWING: Metadata = Metadata::new("adafruit.oled_featherwing", "128x64 OLED FeatherWing");

/// Adafruit product 2927 at address `0x60`.
pub const MOTOR_FEATHERWING: Metadata = Metadata::new("adafruit.motor_featherwing", "DC Motor + Stepper FeatherWing");

pub const RADIO_CLAIMS: &[Claim] = &[Claim::Spi];

/// TFT select (D9) and SD select (D5) stay deasserted by pull-ups; the touch IRQ (D6) is pulled up; data/command (D10)
/// floats until the panel drives it. The TSC2007 touch controller answers on `0x48`.
pub const TFT_CLAIMS: &[Claim] = &[
    Claim::Spi,
    Claim::Pin {
        role: Role::D9,
        safe: Level::PullUp,
        needs: Capabilities::DIGITAL,
    },
    Claim::Pin {
        role: Role::D10,
        safe: Level::HighImpedance,
        needs: Capabilities::DIGITAL,
    },
    Claim::Pin {
        role: Role::D6,
        safe: Level::PullUp,
        needs: Capabilities::DIGITAL,
    },
    Claim::Pin {
        role: Role::D5,
        safe: Level::PullUp,
        needs: Capabilities::DIGITAL,
    },
    Claim::I2c { address: 0x48 },
];

/// Buttons A, B and C on D9, D6 and D5, pulled up; the SH1107 panel on `0x3C`.
pub const OLED_CLAIMS: &[Claim] = &[
    Claim::Pin {
        role: Role::D9,
        safe: Level::PullUp,
        needs: Capabilities::DIGITAL,
    },
    Claim::Pin {
        role: Role::D6,
        safe: Level::PullUp,
        needs: Capabilities::DIGITAL,
    },
    Claim::Pin {
        role: Role::D5,
        safe: Level::PullUp,
        needs: Capabilities::DIGITAL,
    },
    Claim::I2c { address: 0x3C },
];

/// The PCA9685 on `0x60`, which also answers the all-call address `0x70`. Motor power comes from its own terminal.
pub const MOTOR_CLAIMS: &[Claim] = &[Claim::I2c { address: 0x60 }, Claim::I2c { address: 0x70 }];

pub const RADIO_ELECTRICAL: Electrical = Electrical::LOGIC_3V3.drawing(120);
pub const TFT_ELECTRICAL: Electrical = Electrical::LOGIC_3V3.drawing(100);
pub const OLED_ELECTRICAL: Electrical = Electrical::LOGIC_3V3.drawing(20);
pub const MOTOR_ELECTRICAL: Electrical = Electrical {
    min_mv: 2_300,
    max_mv: 5_500,
    current_ma: 10,
};

/* === Macros === */

/* === Type Aliases === */

/* === Structs === */

/// The Adafruit Feather RP2040 RFM95. The radio's select, reset and interrupt lines are not on the header.
pub struct FeatherRp2040Rfm95;

/// The onboard radio as a peripheral.
pub struct LoraRadio;

pub struct TftFeatherWing;

pub struct OledFeatherWing;

pub struct MotorFeatherWing;

/* === Enums === */

/* === Traits === */

/* === Implementations === */

impl Board for FeatherRp2040Rfm95 {
    const METADATA: Metadata = Metadata::new("adafruit.feather_rp2040_rfm95", "Feather RP2040 RFM95");

    const PINS: &'static [PinDefinition] = &[
        PinDefinition {
            role: Role::Tx,
            gpio: 0,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::Rx,
            gpio: 1,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::Sda,
            gpio: 2,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::Scl,
            gpio: 3,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D5,
            gpio: 5,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D6,
            gpio: 6,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::Miso,
            gpio: 8,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D9,
            gpio: 9,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D10,
            gpio: 10,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D11,
            gpio: 11,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D12,
            gpio: 12,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D13,
            gpio: 13,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::Sck,
            gpio: 14,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::Mosi,
            gpio: 15,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D24,
            gpio: 24,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::D25,
            gpio: 25,
            capabilities: DIGITAL,
            reserved: false,
        },
        PinDefinition {
            role: Role::A0,
            gpio: 26,
            capabilities: ANALOG,
            reserved: false,
        },
        PinDefinition {
            role: Role::A1,
            gpio: 27,
            capabilities: ANALOG,
            reserved: false,
        },
        PinDefinition {
            role: Role::A2,
            gpio: 28,
            capabilities: ANALOG,
            reserved: false,
        },
        PinDefinition {
            role: Role::A3,
            gpio: 29,
            capabilities: ANALOG,
            reserved: false,
        },
    ];

    const IO_VOLTAGE_MV: u16 = 3_300;

    /// The 600 mA regulator, less the RP2040, flash and status pixel.
    const CURRENT_BUDGET_MA: u16 = 500;
}

impl FeatherRp2040Rfm95 {
    /// The GPIO behind `role`, if the header has it.
    #[must_use]
    pub const fn gpio(role: Role) -> Option<u8> {
        let mut index = 0;
        while index < Self::PINS.len() {
            if Self::PINS[index].role as u8 == role as u8 {
                return Some(Self::PINS[index].gpio);
            }
            index += 1;
        }
        None
    }
}

#[cfg(target_arch = "arm")]
mod adapters {
    /* === Imports === */

    // Third Party Imports
    use defmt::Debug2Format;

    // Local Imports
    use super::{
        LoraRadio, MOTOR_CLAIMS, MOTOR_ELECTRICAL, MOTOR_FEATHERWING, MotorFeatherWing, OLED_CLAIMS, OLED_ELECTRICAL, OLED_FEATHERWING,
        OledFeatherWing, RADIO, RADIO_CLAIMS, RADIO_ELECTRICAL, TFT_CLAIMS, TFT_ELECTRICAL, TFT_FEATHERWING_V2, TftFeatherWing,
    };
    use crate::{MotorResources, MotorWing, OledResources, Radio, RadioLink, TftResources};
    use helios_mesh_core::{
        boot::Outcome,
        peripheral::{Claim, Electrical, Peripheral},
    };
    use helios_mesh_protocol::contract::Metadata;

    /* === Implementations === */

    impl Peripheral for LoraRadio {
        const METADATA: Metadata = RADIO;
        const CLAIMS: &'static [Claim] = RADIO_CLAIMS;
        const ELECTRICAL: Electrical = RADIO_ELECTRICAL;

        type Resources = Radio;
        type Ready = RadioLink;
        type Fault = crate::Error;

        async fn initialize(radio: Radio) -> Outcome<RadioLink, crate::Error> {
            match radio.link().await {
                Ok(link) => Outcome::Ready(link),
                Err(error) => Outcome::Faulted(error),
            }
        }
    }

    impl Peripheral for TftFeatherWing {
        const METADATA: Metadata = TFT_FEATHERWING_V2;
        const CLAIMS: &'static [Claim] = TFT_CLAIMS;
        const ELECTRICAL: Electrical = TFT_ELECTRICAL;

        type Resources = TftResources;
        type Ready = TftResources;
        type Fault = ();

        async fn initialize(mut resources: TftResources) -> Outcome<TftResources, ()> {
            // Dropping an absent wing's bundle keeps its pins at their safe levels.
            if resources.detect().await { Outcome::Ready(resources) } else { Outcome::Absent }
        }
    }

    impl Peripheral for OledFeatherWing {
        const METADATA: Metadata = OLED_FEATHERWING;
        const CLAIMS: &'static [Claim] = OLED_CLAIMS;
        const ELECTRICAL: Electrical = OLED_ELECTRICAL;

        type Resources = OledResources;
        type Ready = OledResources;
        type Fault = ();

        async fn initialize(mut resources: OledResources) -> Outcome<OledResources, ()> {
            if resources.detect().await { Outcome::Ready(resources) } else { Outcome::Absent }
        }
    }

    impl Peripheral for MotorFeatherWing {
        const METADATA: Metadata = MOTOR_FEATHERWING;
        const CLAIMS: &'static [Claim] = MOTOR_CLAIMS;
        const ELECTRICAL: Electrical = MOTOR_ELECTRICAL;

        type Resources = MotorResources;
        type Ready = MotorWing;
        type Fault = ();

        async fn initialize(resources: MotorResources) -> Outcome<MotorWing, ()> {
            match resources.connect().await {
                Ok(wing) => Outcome::Ready(wing),
                // A wing that does not answer is reported absent; its bus stays idle.
                Err(error) => {
                    defmt::warn!("motor wing unavailable: {:?}", Debug2Format(&error));
                    Outcome::Absent
                }
            }
        }
    }
}

/* === Public Functions === */

/* === Private Functions === */

/* === Tests === */

#[cfg(test)]
mod tests {
    use super::*;
    use helios_mesh_core::peripheral::{Declaration, verify};

    const fn declaration(metadata: Metadata, claims: &'static [Claim], electrical: Electrical) -> Declaration {
        Declaration {
            metadata,
            claims,
            electrical,
            required: false,
        }
    }

    fn check(declarations: &[Declaration]) {
        let board = FeatherRp2040Rfm95::PINS;
        verify(
            board,
            FeatherRp2040Rfm95::RESERVED_I2C,
            FeatherRp2040Rfm95::IO_VOLTAGE_MV,
            FeatherRp2040Rfm95::CURRENT_BUDGET_MA,
            declarations,
        );
    }

    const RADIO_DECLARATION: Declaration = declaration(RADIO, RADIO_CLAIMS, RADIO_ELECTRICAL);
    const TFT: Declaration = declaration(TFT_FEATHERWING_V2, TFT_CLAIMS, TFT_ELECTRICAL);
    const OLED: Declaration = declaration(OLED_FEATHERWING, OLED_CLAIMS, OLED_ELECTRICAL);
    const MOTOR: Declaration = declaration(MOTOR_FEATHERWING, MOTOR_CLAIMS, MOTOR_ELECTRICAL);

    #[test]
    fn built_in_images_verify() {
        check(&[RADIO_DECLARATION, TFT]);
        check(&[RADIO_DECLARATION, MOTOR]);
        check(&[RADIO_DECLARATION, OLED]);
        check(&[RADIO_DECLARATION, OLED, MOTOR]);
        check(&[RADIO_DECLARATION, TFT, MOTOR]);
    }

    #[test]
    #[should_panic(expected = "two peripherals claim the same pin")]
    fn tft_and_oled_conflict() {
        check(&[TFT, OLED]);
    }

    #[test]
    fn roles_map_to_gpio() {
        assert_eq!(FeatherRp2040Rfm95::gpio(Role::D9), Some(9));
        assert_eq!(FeatherRp2040Rfm95::gpio(Role::A0), Some(26));
        assert_eq!(FeatherRp2040Rfm95::gpio(Role::D4), None);
    }
}
