//! Local operator diagnostics. Sending requires a distinct interactive confirmation at the machine.
use std::{fs::OpenOptions, io::Write, path::Path};
use vectorcraft_cutter::{MockTransport, calibration, transmit};

const HELP: &str = "vivid-cli cutter discover
vivid-cli cutter probe REGISTRY_ID
vivid-cli cutter dry-run
vivid-cli cutter export-test NEW_FILE.plt
vivid-cli cutter preview-test NEW_FILE.svg
vivid-cli cutter send-test REGISTRY_ID USABLE_WIDTH_MM AVAILABLE_LENGTH_MM";

fn create_file(path: &str, bytes: &[u8]) -> Result<(), String> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(Path::new(path)).map_err(|e| format!("Create new file: {e}"))?;
    file.write_all(bytes).and_then(|()| file.sync_all()).map_err(|e| format!("Export failed; the file may be incomplete: {e}"))
}

pub(super) fn run(args: &[String]) -> Result<(), String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] | ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            Ok(())
        }
        ["dry-run"] => {
            let mut mock = MockTransport::default();
            let bytes = calibration()?.encode();
            let n = transmit(&bytes, &mut mock, || false)?;
            if mock.0 != bytes {
                return Err("Mock receiver differs from the encoded job".into());
            }
            println!("Mock received {n} identical bytes. Inner circle Ø25 mm, outer square 50 × 50 mm, origin inset 5 mm. No hardware accessed.");
            Ok(())
        }
        ["export-test", path] => create_file(path, &calibration()?.encode()),
        ["preview-test", path] => {
            use std::fmt::Write as _;
            let mut svg = String::from(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="60mm" height="60mm" viewBox="0 0 2400 2400"><g transform="translate(0 2400) scale(1 -1)" fill="none" stroke="black" stroke-width="4">"#,
            );
            for line in calibration()?.paths() {
                svg.push_str("<polyline points=\"");
                for (x, y) in line {
                    let _ = write!(svg, "{x},{y} ");
                }
                svg.push_str("\"/>");
            }
            svg.push_str("</g></svg>");
            create_file(path, svg.as_bytes())
        }
        #[cfg(target_os = "macos")]
        ["discover"] => {
            let rows = vectorcraft_cutter::usb::discover()?;
            if rows.is_empty() {
                println!("No USB device identifying itself as a Roland GS-24 was found.");
            }
            for row in rows {
                println!("{row}");
            }
            Ok(())
        }
        #[cfg(target_os = "macos")]
        ["probe", id] => {
            let _connection = vectorcraft_cutter::usb::connect(id.parse().map_err(|_| "Invalid registry id")?)?;
            println!("Claimed the printer interface and opened its bulk OUT endpoint. Disconnecting without a write.");
            Ok(())
        }
        #[cfg(target_os = "macos")]
        ["send-test", id, w, h] => {
            use std::io::{self, IsTerminal};
            let id: u64 = id.parse().map_err(|_| "Invalid registry id")?;
            let width: f64 = w.parse().map_err(|_| "Enter usable width in mm")?;
            let height: f64 = h.parse().map_err(|_| "Enter available length in mm")?;
            let job = vectorcraft_cutter::Job::new(calibration()?.paths().to_vec(), width, height)?;
            if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
                return Err("Confirm the physical test at an interactive terminal.".into());
            }
            let mut link = vectorcraft_cutter::usb::connect(id)?;
            println!(
                "Experimental GS-24 test on attachment {id}. Circle first, then square. Both axes span 5–55 mm from your origin. Reported usable area {width} × {height} mm. Check ROTATE 0°, pen or scrap, settings and clearance at the machine. The panel stop is needed for buffered movement. Type SEND {id} to transmit once:"
            );
            io::stdout().flush().map_err(|e| e.to_string())?;
            let mut confirm = String::new();
            io::stdin().read_line(&mut confirm).map_err(|e| e.to_string())?;
            if confirm.trim() != format!("SEND {id}") {
                return Err("Cancelled before transmission.".into());
            }
            let n = transmit(&job.encode(), &mut link, || false)?;
            println!("{n} bytes transferred. Device acceptance and physical completion require observation at the cutter.");
            Ok(())
        }
        _ => Err(format!("Unsupported cutter command or platform. USB access requires macOS.\n{HELP}")),
    }
}
