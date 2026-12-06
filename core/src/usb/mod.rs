pub mod error;
pub mod hid;

#[cfg(test)]
mod tests;

pub use error::UsbError;
pub use hid::{find_device, DeviceInfo, HidDevice};

use crate::protocol::{is_forbidden, Packet};

pub trait DeviceWriter {
    fn write_packet(&mut self, packet: &Packet) -> Result<(), UsbError>;
    fn read_timeout(&mut self, timeout_ms: i32) -> Result<Option<Vec<u8>>, UsbError>;
}

pub fn write_all(writer: &mut dyn DeviceWriter, packets: &[Packet]) -> Result<(), UsbError> {
    for packet in packets {
        writer.write_packet(packet)?;
        std::thread::sleep(std::time::Duration::from_millis(4));
    }
    Ok(())
}

pub fn write_all_checked(writer: &mut dyn DeviceWriter, packets: &[Packet]) -> Result<(), UsbError> {
    for packet in packets {
        if is_forbidden(packet[1]) {
            return Err(UsbError::Forbidden(packet[1]));
        }
    }
    write_all(writer, packets)
}
