//! Read-only discovery followed by an optional non-seizing claim of a USB printer interface.
use super::Transport;
use nusb::descriptors::TransferType;
use nusb::{
    DeviceInfo, Endpoint, MaybeFuture,
    transfer::{Bulk, Direction, Out},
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
pub fn connect(id: u64) -> Result<Connection, String> {
    let info = devices()?.find(|i| i.registry_entry_id() == id && is_model(i)).ok_or("The selected GS-24 is no longer present.")?;
    let device = info.open().wait().map_err(|e| format!("Open failed: {e}"))?;
    let config = device.active_configuration().map_err(|e| e.to_string())?;
    let mut candidates = Vec::new();
    for i in
        config.interface_alt_settings().filter(|i| i.alternate_setting() == 0 && i.class() == 7 && i.subclass() == 1 && matches!(i.protocol(), 1 | 2))
    {
        for e in i.endpoints().filter(|e| e.transfer_type() == TransferType::Bulk && e.direction() == Direction::Out) {
            candidates.push((i.interface_number(), e.address()));
        }
    }
    let [(number, address)] = candidates.as_slice() else {
        return Err("Expected one USB printer-class bulk OUT endpoint on alternate zero. Record the descriptors for review.".into());
    };
    let interface = device
        .claim_interface(*number)
        .wait()
        .map_err(|e| format!("Interface claim failed: {e}. Check whether a printer queue or another application owns it."))?;
    if interface.get_alt_setting() != 0 {
        return Err("Unexpected active alternate setting.".into());
    }
    interface.endpoint::<Bulk, Out>(*address).map(Connection).map_err(|e| e.to_string())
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
