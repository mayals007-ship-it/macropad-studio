use anyhow::{anyhow, Result};

use macropad_core::config::{LedConfig, NativeAction};
use macropad_core::device::read_snapshot;
use macropad_core::protocol::{
    encode_binding, encode_led, finish_binding, identify_packet, read_layer_packet,
};
use macropad_core::usb::{find_device, write_all_checked, DeviceWriter, HidDevice};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("list") => list(),
        Some("identify") => identify(),
        Some("read") => {
            let keys = parse_u8(args.get(1), "keys")?;
            let knobs = parse_u8(args.get(2), "knobs")?;
            let layer = parse_u8(args.get(3), "layer")?;
            read(keys, knobs, layer)
        }
        Some("snapshot") => {
            let keys = parse_u8(args.get(1), "keys")?;
            let knobs = parse_u8(args.get(2), "knobs")?;
            snapshot(keys, knobs)
        }
        Some("led") => {
            let mode = args.get(1).cloned().unwrap_or_else(|| "backlight".into());
            let color = args.get(2).cloned().unwrap_or_else(|| "cyan".into());
            led(mode, color)
        }
        Some("bind") => {
            let key_id = parse_u8(args.get(1), "key_id")?;
            let layer = parse_u8(args.get(2), "layer")?;
            let key = args
                .get(3)
                .cloned()
                .ok_or_else(|| anyhow!("usage: hid_probe bind <key_id> <layer> <key> [mods...]"))?;
            let modifiers = args.iter().skip(4).cloned().collect();
            bind(key_id, layer, key, modifiers)
        }
        _ => {
            println!("usage:");
            println!("  hid_probe list");
            println!("  hid_probe identify");
            println!("  hid_probe read <keys> <knobs> <layer>");
            println!("  hid_probe snapshot <keys> <knobs>");
            println!("  hid_probe led <mode> <color>");
            println!("  hid_probe bind <key_id> <layer> <key> [mods...]");
            Ok(())
        }
    }
}

fn list() -> Result<()> {
    match find_device()? {
        Some(info) => {
            println!(
                "found {:04x}:{:04x} product={:?} usage_page=0x{:04x} usage=0x{:02x} interface={}",
                info.vendor_id,
                info.product_id,
                info.product,
                info.usage_page,
                info.usage,
                info.interface_number
            );
        }
        None => println!("1189:8840 not found"),
    }
    Ok(())
}

fn identify() -> Result<()> {
    let mut device = HidDevice::open()?;
    write_all_checked(&mut device, &[identify_packet()])?;
    match device.read_timeout(700)? {
        Some(reply) => println!("identify: {}", hex(&reply)),
        None => println!("identify: no reply (readback is not supported)"),
    }
    Ok(())
}

fn read(keys: u8, knobs: u8, layer: u8) -> Result<()> {
    let mut device = HidDevice::open()?;
    write_all_checked(&mut device, &[read_layer_packet(keys, knobs, layer)])?;
    let mut count = 0;
    while let Some(reply) = device.read_timeout(300)? {
        println!("record {}: {}", count, hex(&reply));
        count += 1;
    }
    if count == 0 {
        println!("no reply (readback is not supported)");
    }
    Ok(())
}

fn snapshot(keys: u8, knobs: u8) -> Result<()> {
    let mut device = HidDevice::open()?;
    match read_snapshot(&mut device, keys, knobs)? {
        Some(snapshot) => println!("{snapshot:#?}"),
        None => println!("no reply (readback is not supported)"),
    }
    Ok(())
}

fn led(mode: String, color: String) -> Result<()> {
    let packets = encode_led(
        1,
        &LedConfig {
            mode,
            color,
        },
    )?;
    let mut device = HidDevice::open()?;
    write_all_checked(&mut device, &packets)?;
    println!("led packet sent");
    Ok(())
}

fn bind(key_id: u8, layer: u8, key: String, modifiers: Vec<String>) -> Result<()> {
    let mut packets = encode_binding(
        key_id,
        layer,
        &NativeAction::Key {
            key,
            modifiers,
        },
    )?;
    packets.extend(finish_binding());
    let mut device = HidDevice::open()?;
    write_all_checked(&mut device, &packets)?;
    println!("binding sent");
    Ok(())
}

fn parse_u8(value: Option<&String>, name: &str) -> Result<u8> {
    value
        .ok_or_else(|| anyhow!("missing {name}"))?
        .parse::<u8>()
        .map_err(|_| anyhow!("{name} must be a number"))
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
