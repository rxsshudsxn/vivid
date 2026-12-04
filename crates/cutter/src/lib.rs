//! GS-24 calibration and cutting jobs. Distances in the public settings are millimetres.
//! See docs/vivid/CUTTING_IMPLEMENTATION.md for the protocol evidence and physical acceptance gate.

use std::fmt::Write as _;

#[cfg(target_os = "macos")]
pub mod usb;

pub const UNITS_PER_MM: f64 = 40.0;
pub const MAX_WIDTH_MM: f64 = 584.0;
pub const MAX_LENGTH_MM: f64 = 25_000.0;
pub const DEFAULT_TOLERANCE_MM: f64 = 0.05;

/// Integer machine coordinates. The preview and encoder consume the same vertices.
pub type Vertex = (i32, i32);

#[derive(Debug, Clone)]
pub struct Job {
    paths: Vec<Vec<Vertex>>,
    material_mm: [f64; 2],
}

impl Job {
    pub fn new(paths: Vec<Vec<Vertex>>, width_mm: f64, length_mm: f64) -> Result<Self, String> {
        if !(width_mm > 0.0 && width_mm <= MAX_WIDTH_MM && length_mm > 0.0 && length_mm <= MAX_LENGTH_MM) {
            return Err("Usable material dimensions must be positive and within 584 × 25000 mm.".into());
        }
        if paths.is_empty() || paths.iter().any(|p| p.len() < 2 || p.windows(2).any(|v| v[0] == v[1])) {
            return Err("A cutting job requires nonempty paths with distinct consecutive points.".into());
        }
        if paths.iter().flatten().any(|&(x, y)| x < 0 || y < 0 || f64::from(x) > width_mm * UNITS_PER_MM || f64::from(y) > length_mm * UNITS_PER_MM) {
            return Err("At least one cutting coordinate lies outside the usable material.".into());
        }
        Ok(Self { paths, material_mm: [width_mm, length_mm] })
    }

    pub fn paths(&self) -> &[Vec<Vertex>] {
        &self.paths
    }

    /// A full-size proof of the reviewed material in the same coordinate grid as the device.
    pub fn preview_svg(&self) -> String {
        let [width, height] = self.material_mm;
        let (w, h) = (width * UNITS_PER_MM, height * UNITS_PER_MM);
        let mut svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}mm" height="{height}mm" viewBox="0 0 {w} {h}"><title>Cutter toolpaths</title><g transform="translate(0 {h}) scale(1 -1)" fill="none" stroke="black" stroke-width="4">"#
        );
        for path in &self.paths {
            svg.push_str(r#"<polyline points=""#);
            for (x, y) in path {
                let _ = write!(svg, "{x},{y} ");
            }
            svg.push_str(r#""/>"#);
        }
        svg.push_str("</g></svg>");
        svg
    }

    /// Absolute pen moves only. Preserve the operator's origin, force, velocity and tool selection.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = String::from("PU;PA;");
        for path in &self.paths {
            let (x, y) = path[0];
            let _ = write!(out, "PU{x},{y};");
            for (x, y) in &path[1..] {
                let _ = write!(out, "PD{x},{y};");
            }
            out.push_str("PU;");
        }
        out.into_bytes()
    }
}

/// Origin inset 5 mm. The inscribed polygon's chord error plus device rounding is under 0.05 mm.
pub fn calibration() -> Result<Job, String> {
    let mut circle = Vec::new();
    for step in 0..64 {
        let angle = std::f64::consts::TAU * f64::from(step) / 64.0;
        circle.push(((1200.0 + 500.0 * angle.cos()).round() as i32, (1200.0 + 500.0 * angle.sin()).round() as i32));
    }
    circle.push(circle[0]);
    Job::new(vec![circle, vec![(200, 200), (2200, 200), (2200, 2200), (200, 2200), (200, 200)]], 60., 60.)
}

pub trait Transport {
    /// Submit one chunk once. Any short or failed write ends this job with uncertain machine state.
    fn write_chunk(&mut self, bytes: &[u8]) -> Result<usize, String>;
}

/// One in-flight chunk. Report only bytes the host confirmed; the device may have buffered more.
pub fn transmit(bytes: &[u8], transport: &mut impl Transport, cancelled: impl Fn() -> bool) -> Result<usize, String> {
    let mut confirmed = 0;
    for chunk in bytes.chunks(256) {
        let result = if cancelled() { Err("Cancelled before the next transfer".into()) } else { transport.write_chunk(chunk) };
        match result {
            Ok(n) if n == chunk.len() => confirmed += n,
            other => {
                let detail = match other {
                    Ok(n) => format!("Short write ({n} of {} bytes)", chunk.len()),
                    Err(e) => e,
                };
                return Err(format!(
                    "{detail}. {confirmed} bytes confirmed before this chunk. Stop the cutter at its panel if it is moving; check buffered data before another job."
                ));
            }
        }
    }
    Ok(confirmed)
}

/// In-memory receiver for the diagnostic dry run. No USB access.
#[derive(Default)]
pub struct MockTransport(pub Vec<u8>);

impl Transport for MockTransport {
    fn write_chunk(&mut self, bytes: &[u8]) -> Result<usize, String> {
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoded_calibration_replays_the_preview_exactly_and_at_size() {
        let job = calibration().unwrap();
        let mut mock = MockTransport::default();
        transmit(&job.encode(), &mut mock, || false).unwrap();
        let mut paths = Vec::new();
        for cmd in std::str::from_utf8(&mock.0).unwrap().split_terminator(';') {
            if matches!(cmd, "PU" | "PA") {
                continue;
            }
            let (x, y) = cmd[2..].split_once(',').unwrap();
            let p = (x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap());
            match &cmd[..2] {
                "PU" => paths.push(vec![p]),
                "PD" => paths.last_mut().unwrap().push(p),
                _ => panic!("Unexpected machine instruction"),
            }
        }
        assert_eq!(paths, job.paths());
        for (path, size) in paths.iter().zip([25., 50.]) {
            assert_eq!(path.first(), path.last());
            for axis in [0, 1] {
                let values = path.iter().map(|p| if axis == 0 { p.0 } else { p.1 });
                assert_eq!(f64::from(values.clone().max().unwrap() - values.min().unwrap()) / UNITS_PER_MM, size);
            }
        }
    }

    #[test]
    fn disconnect_and_cancellation_after_a_chunk_preserve_the_confirmed_prefix() {
        struct Disconnect(usize);
        impl Transport for Disconnect {
            fn write_chunk(&mut self, bytes: &[u8]) -> Result<usize, String> {
                self.0 += 1;
                if self.0 == 1 { Ok(bytes.len()) } else { Err("Disconnected".into()) }
            }
        }
        let bytes = calibration().unwrap().encode();
        let mut device = Disconnect(0);
        let error = transmit(&bytes, &mut device, || false).unwrap_err();
        assert!(error.contains("Disconnected") && error.contains("256 bytes confirmed"));
        assert_eq!(device.0, 2);
        let mut mock = MockTransport::default();
        let cancel = std::cell::Cell::new(false);
        assert!(transmit(&bytes, &mut mock, || cancel.replace(true)).is_err());
        assert_eq!(mock.0, bytes[..256]);
    }

    #[test]
    fn cancellation_and_short_writes_do_not_retry() {
        let mut mock = MockTransport::default();
        assert!(transmit(&[0; 600], &mut mock, || true).is_err());
        assert!(mock.0.is_empty());
        struct Fault(usize);
        impl Transport for Fault {
            fn write_chunk(&mut self, _: &[u8]) -> Result<usize, String> {
                self.0 += 1;
                Ok(1)
            }
        }
        let mut fault = Fault(0);
        assert!(transmit(&[0; 600], &mut fault, || false).is_err());
        assert_eq!(fault.0, 1);
        assert!(Job::new(vec![vec![(0, 0), (41, 40)]], 1., 1.).is_err());
    }
}
