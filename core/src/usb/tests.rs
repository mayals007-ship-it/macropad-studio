use super::*;

struct RecordingWriter {
    packets: Vec<Vec<u8>>,
}

impl DeviceWriter for RecordingWriter {
    fn write_packet(&mut self, p: &Packet) -> Result<(), UsbError> {
        self.packets.push(p.to_vec());
        Ok(())
    }

    fn read_timeout(&mut self, _ms: i32) -> Result<Option<Vec<u8>>, UsbError> {
        Ok(None)
    }
}

#[test]
fn write_all_preserves_order_and_rejects_forbidden() {
    let mut w = RecordingWriter { packets: vec![] };
    let packets = vec![[3u8; 64], [4u8; 64]];
    write_all(&mut w, &packets).unwrap();
    assert_eq!(w.packets.len(), 2);
    assert_eq!(w.packets[0][0], 3);
    assert_eq!(w.packets[1][0], 4);

    let mut bad = [0u8; 64];
    bad[1] = 0xef;
    assert!(matches!(
        write_all_checked(&mut w, &[bad]),
        Err(UsbError::Forbidden(0xef))
    ));
}
