pub mod error;
pub mod keycodes;
pub mod packets;

#[cfg(test)]
mod tests;

pub use error::ProtocolError;
pub use keycodes::{key_name, media_name, media_usage, modifier_bits, parse_key};
pub use packets::{
    encode_binding, encode_led, finish_binding, identify_packet, is_forbidden, key_id, parse_identify,
    parse_record, read_layer_packet, DeviceLayout, Packet, ReadKind, ReadRecord,
};
