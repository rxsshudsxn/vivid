//! A probe opens and releases the attachment. Transmission revalidates the same registry ID.
use super::{Proof, Task, task};
use crate::VectorcraftApp;
use egui::Ui;
use vectorcraft_cutter::{MockTransport, transmit};
use vectorcraft_doc::cancel::CancelToken;
use vectorcraft_engine::cmd::cutter::Settings;

#[derive(Clone, Copy, PartialEq)]
enum Device {
    Mock,
    Usb(u64),
}
impl Device {
    fn name(self) -> String {
        match self {
            Self::Mock => tl!("Mock cutter").to_string(),
            Self::Usb(id) => format!("Roland GS-24 · {id}"),
        }
    }
}
enum Pending {
    Discover(Task<Vec<u64>>),
    Probe(Device, Task<()>),
    #[cfg(target_os = "macos")]
    Limits(Task<[f64; 2]>),
    Send(Task<usize>, CancelToken),
}

#[derive(Default)]
pub(super) struct Panel {
    ids: Vec<u64>,
    selected: Option<Device>,
    ready: bool,
    limits: Option<[f64; 2]>,
    pending: Option<Pending>,
    confirm: bool,
    cleared: bool,
    consumed: bool,
    status: String,
}
impl Panel {
    pub(super) fn sending(&self) -> bool {
        matches!(self.pending, Some(Pending::Send(..)))
    }
    pub(super) fn consumed(&self) -> bool {
        self.consumed
    }
    pub(super) fn disarm(&mut self) {
        self.confirm = false;
        self.cleared = false;
        self.consumed = false;
    }

    pub(super) fn poll(&mut self, app: &mut VectorcraftApp) {
        let Some(pending) = &self.pending else { return };
        let message = match pending {
            Pending::Discover(t) => match t.get() {
                None => return,
                Some(Ok(ids)) => {
                    self.ids = ids.clone();
                    self.selected = self.ids.first().map(|&id| Device::Usb(id));
                    if ids.is_empty() { tl!("No GS-24 found.").to_string() } else { tl!("Select Connect to check USB access.").to_string() }
                }
                Some(Err(e)) => e.clone(),
            },
            Pending::Probe(device, t) => match t.get() {
                None => return,
                Some(Ok(())) => {
                    self.ready = Some(*device) == self.selected;
                    tl!("Connection verified").to_string()
                }
                Some(Err(e)) => e.clone(),
            },
            #[cfg(target_os = "macos")]
            Pending::Limits(t) => match t.get() {
                None => return,
                Some(Ok(size)) => {
                    self.limits = Some(*size);
                    format!(
                        "{} · {} × {} mm. {}",
                        tl!("Reported cutting limits"),
                        size[0],
                        size[1],
                        tl!("Check usable feed and origin on the cutter.")
                    )
                }
                Some(Err(e)) => e.clone(),
            },
            Pending::Send(t, _) => match t.get() {
                None => return,
                Some(Ok(bytes)) if self.selected == Some(Device::Mock) => format!("{} · {bytes} bytes", tl!("Mock received the job")),
                Some(Ok(bytes)) => format!("{} · {bytes} bytes. {}", tl!("Transferred to USB"), tl!("Check completion on the cutter.")),
                Some(Err(e)) => {
                    self.ready = false;
                    e.clone()
                }
            },
        };
        self.pending = None;
        self.status = message;
        app.status(self.status.clone());
    }

    pub(super) fn controls(&mut self, app: &VectorcraftApp, ui: &mut Ui, settings: &mut Settings) {
        ui.strong(tl!("Device"));
        let prev = self.selected;
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            let mut devices = vec![super::Entry::new(None, tl!("Select device"))];
            devices.extend(self.ids.iter().map(|&id| {
                let d = Device::Usb(id);
                super::Entry::new(Some(d), d.name())
            }));
            devices.push(super::Entry::new(Some(Device::Mock), tl!("Mock cutter")));
            super::select(ui, tl!("Cutter"), &mut self.selected, &devices);
            if prev != self.selected {
                self.limits = None;
                self.ready = false;
                self.confirm = false;
                self.cleared = false;
                self.status.clear();
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(tl!("Refresh devices")).clicked() {
                    self.limits = None;
                    self.ready = false;
                    self.confirm = false;
                    self.cleared = false;
                    self.selected = None;
                    self.ids.clear();
                    self.status = tl!("Looking for a GS-24…").to_string();
                    self.pending = Some(Pending::Discover(task(app, ui.ctx(), "cutter-discovery", discover)));
                }
                if ui.add_enabled(self.selected.is_some() && !self.ready, egui::Button::new(tl!("Connect"))).clicked()
                    && let Some(d) = self.selected
                {
                    self.status = tl!("Checking connection…").to_string();
                    self.pending = Some(Pending::Probe(d, task(app, ui.ctx(), "cutter-probe", move || probe(d))));
                }
                #[cfg(target_os = "macos")]
                if ui
                    .add_enabled(self.ready && matches!(self.selected, Some(Device::Usb(_))), egui::Button::new(tl!("Read cutting limits")))
                    .clicked()
                    && let Some(Device::Usb(id)) = self.selected
                {
                    self.limits = None;
                    self.confirm = false;
                    self.cleared = false;
                    self.status = tl!("Reading cutting limits…").to_string();
                    self.pending = Some(Pending::Limits(task(app, ui.ctx(), "cutter-media", move || vectorcraft_cutter::usb::read_limits(id))));
                }
            });
        });
        if !self.status.is_empty() {
            ui.label(&self.status);
        }
        if let Some([width, length]) = self.limits
            && ui.button(tl!("Use checked dimensions")).clicked()
        {
            settings.width_mm = width;
            settings.length_mm = length;
            self.limits = None;
            self.confirm = false;
            self.cleared = false;
        }
    }

    pub(super) fn actions(&mut self, app: &VectorcraftApp, ui: &mut Ui, proof: Option<&Proof>, s: &Settings, test: bool) {
        if let Some(Pending::Send(_, token)) = &self.pending {
            if ui.button(tl!("Cancel transmission")).clicked() {
                token.cancel();
            }
            ui.label(tl!("To stop buffered movement, use the cutter’s physical controls."));
            return;
        }
        let Some(device) = self.selected else {
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled(false, egui::Button::new(tl!("Review transmission…")));
                ui.weak(tl!("Choose a device to send this job."));
            });
            return;
        };
        let local = !app.automation_asked();
        let enabled = self.ready && self.pending.is_none() && proof.is_some() && !self.consumed && (device == Device::Mock || local);
        if !self.confirm {
            let title = if device == Device::Mock { tl!("Review mock transmission…") } else { tl!("Review transmission…") };
            if ui.add_enabled(enabled, egui::Button::new(title)).clicked() {
                self.confirm = true;
                self.limits = None;
                self.cleared = false;
            }
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.strong(if test { tl!("Confirm calibration job") } else { tl!("Confirm cutting job") });
            if let Some(report) = proof.and_then(|p| p.plan.stock.as_ref()) {
                ui.label(format!("{} {} / {}", tl!("Sheet"), report.sheet, report.sheet_counts.len()));
            }
            ui.label(format!("{} · {:.2} × {:.2} mm · {}", device.name(), s.width_mm, s.length_mm, tl!("machine speed and force")));
        });
        if device != Device::Mock {
            ui.checkbox(&mut self.cleared, tl!("Material, origin and ROTATE 0° checked. The cutter is clear to move."));
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button(tl!("Back")).clicked() {
                self.confirm = false;
                self.cleared = false;
            }
            let send = if device == Device::Mock { tl!("Send to mock") } else { tl!("Confirm and send once") };
            if ui.add_enabled(self.confirm && enabled && (device == Device::Mock || self.cleared), egui::Button::new(send)).clicked()
                && let Some(p) = proof
            {
                let bytes = p.bytes.clone();
                let token = CancelToken::new();
                let cancel = token.clone();
                self.confirm = false;
                self.cleared = false;
                self.consumed = true;
                self.status = tl!("Transmitting…").to_string();
                self.pending = Some(Pending::Send(task(app, ui.ctx(), "cutter-transfer", move || send_once(device, &bytes, cancel)), token));
            }
        });
    }
}
fn discover() -> Result<Vec<u64>, String> {
    #[cfg(target_os = "macos")]
    {
        vectorcraft_cutter::usb::attachments()
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(Vec::new())
    }
}
fn probe(device: Device) -> Result<(), String> {
    match device {
        Device::Mock => Ok(()),
        #[cfg(target_os = "macos")]
        Device::Usb(id) => vectorcraft_cutter::usb::connect(id).map(drop),
        #[cfg(not(target_os = "macos"))]
        Device::Usb(_) => Err("USB cutting requires macOS.".into()),
    }
}
fn send_once(device: Device, bytes: &[u8], token: CancelToken) -> Result<usize, String> {
    match device {
        Device::Mock => transmit(bytes, &mut MockTransport::default(), || token.is_cancelled()),
        #[cfg(target_os = "macos")]
        Device::Usb(id) => {
            let mut connection = vectorcraft_cutter::usb::connect(id)?;
            transmit(bytes, &mut connection, || token.is_cancelled())
        }
        #[cfg(not(target_os = "macos"))]
        Device::Usb(_) => Err("USB cutting requires macOS.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};
    use vectorcraft_cutter::calibration;
    use vectorcraft_engine::{Session, cmd::cutter::Plan};

    #[test]
    fn a_reviewed_mock_job_requires_confirmation_and_cannot_be_submitted_twice() {
        let job = calibration().unwrap();
        let proof = Proof {
            bytes: job.encode().into(),
            plan: Plan { stock: None, job, warnings: vec![], removed: 0, dimensions: [50., 50.], colours: vec![] },
        };
        let panel = Panel { selected: Some(Device::Mock), ready: true, ..Default::default() };
        let app = VectorcraftApp::new(Session::new(), Default::default());
        let mut h = egui_kittest::Harness::builder().build_ui_state(
            move |ui, (app, panel): &mut (VectorcraftApp, Panel)| {
                panel.poll(app);
                panel.actions(app, ui, Some(&proof), &Settings::default(), true);
            },
            (app, panel),
        );
        h.get_by_label("Review mock transmission…").click();
        h.run();
        assert!(h.state().1.confirm && !h.state().1.consumed && !h.state().1.sending());
        h.get_by_label("Back").click();
        h.run();
        assert!(!h.state().1.confirm && !h.state().1.consumed);
        h.get_by_label("Review mock transmission…").click();
        h.run();
        h.get_by_label("Send to mock").click();
        h.run();
        assert!(h.state().1.consumed && !h.state().1.confirm);
        assert!(h.query_by_label("Send to mock").is_none());
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn material_readback_needs_explicit_application_and_failure_preserves_manual_stock() {
        let app = VectorcraftApp::new(Session::new(), Default::default());
        let panel = Panel { selected: Some(Device::Usb(1)), ready: true, ..Default::default() };
        let manual = Settings::default();
        let mut h = egui_kittest::Harness::builder().build_ui_state(
            move |ui, (app, panel, settings): &mut (VectorcraftApp, Panel, Settings)| {
                panel.poll(app);
                panel.controls(app, ui, settings);
            },
            (app, panel, manual.clone()),
        );
        let pending = Task::default();
        pending.set(Err("No cutting-area reply".into())).unwrap();
        h.state_mut().1.pending = Some(Pending::Limits(pending));
        h.step();
        assert!(h.query_by_label("Use checked dimensions").is_none());
        assert_eq!(h.state().2.width_mm, manual.width_mm);
        assert_eq!(h.state().2.length_mm, manual.length_mm);
        let pending = Task::default();
        pending.set(Ok([523., 877.])).unwrap();
        h.state_mut().1.pending = Some(Pending::Limits(pending));
        h.step();
        assert_eq!(h.state().2.width_mm, manual.width_mm);
        h.get_by_label("Use checked dimensions").click();
        h.run();
        assert_eq!([h.state().2.width_mm, h.state().2.length_mm], [523., 877.]);
        assert!(!h.state().1.confirm && !h.state().1.cleared);
    }

    #[test]
    fn physical_submission_needs_a_local_operator_and_material_confirmation() {
        let job = calibration().unwrap();
        let proof = Proof {
            bytes: job.encode().into(),
            plan: Plan { stock: None, job, warnings: vec![], removed: 0, dimensions: [50., 50.], colours: vec![] },
        };
        let panel = Panel { selected: Some(Device::Usb(0)), ready: true, confirm: true, ..Default::default() };
        let app = VectorcraftApp::new(Session::new(), Default::default());
        let mut h = egui_kittest::Harness::builder().build_ui_state(
            move |ui, (app, panel): &mut (VectorcraftApp, Panel)| {
                panel.actions(app, ui, Some(&proof), &Settings::default(), true);
            },
            (app, panel),
        );
        assert!(h.get_by_label("Confirm and send once").accesskit_node().is_disabled());
        h.state_mut().1.cleared = true;
        h.step();
        assert!(!h.get_by_label("Confirm and send once").accesskit_node().is_disabled());
        h.state_mut().0.ui.answering_control = true;
        h.step();
        assert!(h.get_by_label("Confirm and send once").accesskit_node().is_disabled());
        assert!(!h.state().1.sending() && !h.state().1.consumed());
    }
}
