use thiserror::Error;

#[derive(Debug, Error)]
pub enum UsbError {
    #[error("устройство 1189:8840 не найдено")]
    NotFound,
    #[error("hidapi: {0}")]
    Hid(String),
    #[error("неполная запись: {written} из {expected} байт")]
    ShortWrite { written: usize, expected: usize },
    #[error("запрещённая команда 0x{0:02x}")]
    Forbidden(u8),
    #[error("устройство отключено")]
    Disconnected,
    #[error("протокол: {0}")]
    Protocol(String),
}

impl From<hidapi::HidError> for UsbError {
    fn from(error: hidapi::HidError) -> Self {
        Self::Hid(error.to_string())
    }
}

impl From<crate::protocol::ProtocolError> for UsbError {
    fn from(error: crate::protocol::ProtocolError) -> Self {
        Self::Protocol(error.to_string())
    }
}
