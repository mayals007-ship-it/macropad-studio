use std::ffi::CString;

use crate::protocol::Packet;

use super::error::UsbError;
use super::DeviceWriter;

const VENDOR_ID: u16 = 0x1189;
const PRODUCT_ID: u16 = 0x8840;
const VENDOR_USAGE_PAGE: u16 = 0xFF00;

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub path: CString,
    pub vendor_id: u16,
    pub product_id: u16,
    pub product: Option<String>,
    pub usage_page: u16,
    pub usage: u16,
    pub interface_number: i32,
}

pub fn find_device() -> Result<Option<DeviceInfo>, UsbError> {
    let api = hidapi::HidApi::new().map_err(UsbError::from)?;
    let mut fallback = None;

    for info in api.device_list() {
        if info.vendor_id() != VENDOR_ID || info.product_id() != PRODUCT_ID {
            continue;
        }

        let device = DeviceInfo {
            path: info.path().to_owned(),
            vendor_id: info.vendor_id(),
            product_id: info.product_id(),
            product: info.product_string().map(str::to_string),
            usage_page: info.usage_page(),
            usage: info.usage(),
            interface_number: info.interface_number(),
        };

        if info.usage_page() >= VENDOR_USAGE_PAGE {
            return Ok(Some(device));
        }
        if info.interface_number() == 0 && fallback.is_none() {
            fallback = Some(device);
        }
    }

    Ok(fallback)
}

pub struct HidDevice {
    device: hidapi::HidDevice,
}

impl HidDevice {
    pub fn open() -> Result<Self, UsbError> {
        let info = find_device()?.ok_or(UsbError::NotFound)?;
        let api = hidapi::HidApi::new().map_err(UsbError::from)?;
        let device = api.open_path(info.path.as_c_str()).map_err(UsbError::from)?;
        Ok(Self { device })
    }
}

impl DeviceWriter for HidDevice {
    fn write_packet(&mut self, packet: &Packet) -> Result<(), UsbError> {
        // Packet byte 0 is the HID report id. The 64-byte report is
        // packet[1..] plus one trailing zero for the final data byte.
        let mut buffer = [0u8; 65];
        buffer[0] = packet[0];
        buffer[1..64].copy_from_slice(&packet[1..64]);
        buffer[64] = 0;

        let written = self.device.write(&buffer).map_err(UsbError::from)?;
        if written < 64 {
            return Err(UsbError::ShortWrite {
                written,
                expected: buffer.len(),
            });
        }
        Ok(())
    }

    fn read_timeout(&mut self, timeout_ms: i32) -> Result<Option<Vec<u8>>, UsbError> {
        let mut buffer = [0u8; 65];
        match self.device.read_timeout(&mut buffer, timeout_ms) {
            Ok(0) => Ok(None),
            Ok(n) => Ok(Some(buffer[..n].to_vec())),
            Err(error) => {
                let message = error.to_string().to_ascii_lowercase();
                if message.contains("timeout") || message.contains("timed out") {
                    Ok(None)
                } else {
                    Err(UsbError::Hid(message))
                }
            }
        }
    }
}
