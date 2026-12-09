//! Read-only discovery followed by an optional non-seizing claim of a USB printer interface.
use super::Transport;
use nusb::descriptors::TransferType;
use nusb::{
    DeviceInfo, Endpoint, MaybeFuture,
    transfer::{Bulk, Direction, In, Out},
};
use std::time::Duration;

fn devices() -> Result<impl Iterator<Item = DeviceInfo>, String> {
    nusb::list_devices().wait().map_err(|e| format!("USB enumeration failed: {e}"))
}

fn is_model(info: &DeviceInfo) -> bool {
    let name = info.product_string().unwrap_or_default().to_ascii_uppercase();
    let manufacturer = info.manufacturer_string().unwrap_or_default().to_ascii_uppercase();
    (manufacturer.contains("ROLAND") || name.contains("ROLAND"))
        && name.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').any(|word| word == "GS-24")
}

/// Registry IDs belong to the current USB attachment and expire on disconnect.
pub fn attachments() -> Result<Vec<u64>, String> {
    Ok(devices()?.filter(is_model).map(|info| info.registry_entry_id()).collect())
}

/// Only hardware identifying itself as the requested model is opened. Omit serial numbers.
pub fn discover() -> Result<Vec<String>, String> {
    let mut rows = Vec::new();
    for info in devices()?.filter(is_model) {
        rows.push(format!("GS-24 registry {} · USB {:04x}:{:04x}", info.registry_entry_id(), info.vendor_id(), info.product_id()));
        let device = info.open().wait().map_err(|e| format!("Reading descriptors for the GS-24 failed: {e}"))?;
        let config = device.active_configuration().map_err(|e| e.to_string())?;
        rows.push(format!("Active configuration {}", config.configuration_value()));
        for i in config.interface_alt_settings() {
            rows.push(format!(
                "Interface {} alternate {} class {:02x}/{:02x}/{:02x}",
                i.interface_number(),
                i.alternate_setting(),
                i.class(),
                i.subclass(),
                i.protocol()
            ));
            for ep in i.endpoints() {
                rows.push(format!(
                    "  Endpoint {:02x} {:?} {:?}, {} byte packets",
                    ep.address(),
                    ep.direction(),
                    ep.transfer_type(),
                    ep.max_packet_size()
                ));
            }
        }
    }
    Ok(rows)
}

pub struct Connection(Endpoint<Bulk, Out>);

/// The registry entry id identifies this attachment. Reconnecting requires a fresh discovery.
fn claim(id: u64) -> Result<(nusb::Interface, u8, Option<u8>), String> {
    let info = devices()?.find(|i| i.registry_entry_id() == id && is_model(i)).ok_or("The selected GS-24 is no longer present.")?;
    let device = info.open().wait().map_err(|e| format!("Open failed: {e}"))?;
    let config = device.active_configuration().map_err(|e| e.to_string())?;
    let mut candidates = Vec::new();
    for i in
        config.interface_alt_settings().filter(|i| i.alternate_setting() == 0 && i.class() == 7 && i.subclass() == 1 && matches!(i.protocol(), 1 | 2))
    {
        for e in i.endpoints().filter(|e| e.transfer_type() == TransferType::Bulk && e.direction() == Direction::Out) {
            let mut inputs = i.endpoints().filter(|ep| ep.transfer_type() == TransferType::Bulk && ep.direction() == Direction::In);
            let input = inputs.next().map(|ep| ep.address()).filter(|_| i.protocol() == 2 && inputs.next().is_none());
            candidates.push((i.interface_number(), e.address(), input));
        }
    }
    let [(number, address, input)] = candidates.as_slice() else {
        return Err("Expected one USB printer-class bulk OUT endpoint on alternate zero. Record the descriptors for review.".into());
    };
    let interface = device
        .claim_interface(*number)
        .wait()
        .map_err(|e| format!("Interface claim failed: {e}. Check whether a printer queue or another application owns it."))?;
    if interface.get_alt_setting() != 0 {
        return Err("Unexpected active alternate setting.".into());
    }
    Ok((interface, *address, *input))
}

pub fn connect(id: u64) -> Result<Connection, String> {
    let (interface, address, _) = claim(id)?;
    interface.endpoint::<Bulk, Out>(address).map(Connection).map_err(|e| e.to_string())
}

/// Request CAMM-GL hard-clip limits. This command neither moves the tool nor initiates sensing.
pub fn read_limits(id: u64) -> Result<[f64; 2], String> {
    let (interface, out, input) = claim(id)?;
    let input = input.ok_or("The selected printer interface has no unique bidirectional reply endpoint.")?;
    let mut rx = interface.endpoint::<Bulk, In>(input).map_err(|e| e.to_string())?;
    let mut tx = Connection(interface.endpoint::<Bulk, Out>(out).map_err(|e| e.to_string())?);
    rx.submit(rx.allocate(rx.max_packet_size()));
    let query = b"OH;";
    if tx.write_chunk(query)? != query.len() {
        return Err("Incomplete cutting-area request.".into());
    }
    let until = std::time::Instant::now() + Duration::from_secs(3);
    let mut reply = Vec::new();
    loop {
        let left = until.saturating_duration_since(std::time::Instant::now());
        let Some(packet) = rx.wait_next_complete(left) else {
            return Err("No cutting-area reply. Enter width and feed from the cutter display.".into());
        };
        packet.status.map_err(|e| format!("Could not read cutting area: {e}"))?;
        let data = &packet.buffer[..packet.actual_len];
        if data.is_empty() || reply.len() + data.len() > 64 {
            return Err("Unexpected cutting-area reply.".into());
        }
        reply.extend_from_slice(data);
        if reply.iter().any(|b| matches!(b, b'\r' | b'\n')) {
            return parse_limits(&reply);
        }
        rx.submit(rx.allocate(rx.max_packet_size()));
    }
}

fn parse_limits(reply: &[u8]) -> Result<[f64; 2], String> {
    let text = std::str::from_utf8(reply).map_err(|_| "Invalid cutting-area reply.")?;
    let values = text
        .trim_end_matches(['\r', '\n'])
        .split(',')
        .map(|n| n.trim_matches(' ').parse::<i32>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "Expected four integer cutting limits.")?;
    let [0, 0, right, top] = values.as_slice() else {
        return Err("Unrecognised or shifted cutting area. Confirm the origin and enter the usable dimensions manually.".into());
    };
    let width = f64::from(*right) / super::UNITS_PER_MM;
    let length = f64::from(*top) / super::UNITS_PER_MM;
    if width <= 0. || width > super::MAX_WIDTH_MM || length <= 0. || length > super::MAX_LENGTH_MM {
        return Err("Reported cutting limits are outside the GS-24 range.".into());
    }
    Ok([width, length])
}

impl Transport for Connection {
    fn write_chunk(&mut self, bytes: &[u8]) -> Result<usize, String> {
        self.0.submit(bytes.to_vec().into());
        let Some(done) = self.0.wait_next_complete(Duration::from_secs(3)) else {
            self.0.cancel_all();
            return Err("USB transfer timed out".into());
        };
        done.status.map_err(|e| format!("USB transfer failed: {e}"))?;
        Ok(done.actual_len)
    }
}

#[cfg(test)]
mod tests {
    use super::parse_limits;

    #[test]
    fn reads_both_axis_limits_in_mm_and_rejects_ambiguous_replies() {
        assert_eq!(parse_limits(b"0,0,20920,35080\r\n").unwrap(), [523., 877.]);
        for invalid in
            [b"0,0,25000,10\r".as_slice(), b"-120,0,1000,800\r", b"0,0,100,0\r", b"0,0,12\r", b"0,0,1200,800\r1,2,3,4\r", b"0,0,10,2000000\r"]
        {
            assert!(parse_limits(invalid).is_err());
        }
    }
}
