//! Runs the demo node on this computer behind a pseudo-terminal and prints its port, for example
//! `helios-mesh --port /dev/pts/3 call {{identifier}}.echo '{"value": 41}'`.

use {{crate}}_nodes::Demo;
use helios_mesh_core::simulator::Simulator;

fn main() -> std::io::Result<()> {
    let simulator = Simulator::new(Demo::new()).open()?;
    println!("{}", simulator.port());
    simulator.run()
}
