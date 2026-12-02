//! The physical substrate in Output. Source artboards belong to Design.
use super::*;
use craft::behavior::{IconId, kurbo::Size};
use craft::ui::buttons::IconButton;
use craft::ui::canvas::{ViewCommands, ViewRequest};
use craft::ui::contract::Props as _;
use craft::ui::text::NumberField;
use vectorcraft_doc::Unit;
use vectorcraft_engine::cmd::production_nest as nest;

pub(crate) fn sheet_actions(app: &mut VectorcraftApp, ui: &mut Ui) {
    ui.vertical_centered(|ui| {
        if IconButton::new(IconId::new("scan")).label(tl!("Fit to view")).tooltip(tl!("Fit to view")).show(ui).clicked() {
            app.request_view(ViewRequest::Place(ViewCommands::FitArtboard), None);
        }
        if IconButton::new(IconId::new("artboard")).label(tl!("Sheet")).tooltip(tl!("Sheet size")).show(ui).clicked()
            && let Err(e) = crate::panel_docking::reveal_panel(app, "artboards")
        {
            app.status(e);
        }
    });
}

pub(crate) fn sheet_size(app: &VectorcraftApp, ctx: &Context) -> Result<Option<Size>, String> {
    let Some(st) = app.session.active() else { return Ok(None) };
    if prepared::present(&st.doc) {
        let job = preview(app, ctx, &st.doc);
        return match job.result.get() {
            Some(Ok(p)) => Ok(p.recipe.has_sheet().then(|| p.bounds.size())),
            Some(Err(e)) => Err(e.clone()),
            None => Err(tl!("Calculating sheet size…").into()),
        };
    }
    let mm = Unit::Millimeters.points();
    Ok(nest::settings(&st.doc).map_err(|e| e.to_string())?.map(|s| Size::new(s.stock.width_mm * mm, s.stock.height_mm * mm)))
}

fn display_mm(points: f64) -> String {
    format!("{:.2}", points / Unit::Millimeters.points()).trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub(crate) fn size_label(size: Size) -> String {
    format!("{} × {} mm", display_mm(size.width), display_mm(size.height))
}

pub(crate) fn sheet_panel(app: &mut VectorcraftApp, ui: &mut Ui) {
    let size = match sheet_size(app, ui.ctx()) {
        Ok(Some(size)) => size,
        Ok(None) => {
            Text::new(tl!("No sheet yet. Set up the stock in Nest.")).show(ui);
            return;
        }
        Err(e) => {
            Text::new(crate::i18n::msg(&e)).show(ui);
            return;
        }
    };
    Text::new(size_label(size)).show(ui);
    let Some(st) = app.session.active() else { return };
    if prepared::present(&st.doc) {
        let job = preview(app, ui.ctx(), &st.doc);
        if let Some(Ok(p)) = job.result.get()
            && let Some(roll) = &p.recipe.roll
        {
            ui.horizontal(|ui| {
                let label = tl!("Stock width");
                Text::new(label).show(ui);
                let field = NumberField::new(label, Bind::given(Some(roll.width_mm))).unit("mm").range(1.0..=100000.0).show(ui);
                if let Some(width) = field.events.committed().copied().flatten()
                    && width != roll.width_mm
                {
                    let mut resized = roll.clone();
                    resized.width_mm = width;
                    if let Err(e) = app.run("nest.repack", json!(resized)) {
                        app.status(e);
                    }
                }
            });
            Text::new(format!("{} · {} mm", tl!("Nested length"), display_mm(size.height))).show(ui);
        }
    } else if let Ok(Some(s)) = nest::settings(&st.doc) {
        crate::production_nest::stock_fields(app, ui, s.stock);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_size_tracks_stock_edits_and_undo_independently_of_design() {
        let doc = vectorcraft_format::load(include_bytes!("../../../../docs/vivid/media/m5-bleed-3mm.vivid")).unwrap();
        let board = doc.artboards[0].rect;
        let mut app = VectorcraftApp::new(vectorcraft_engine::Session::new(), Default::default());
        app.session.add_document(doc, None);
        let ctx = Context::default();
        assert_eq!(sheet_size(&app, &ctx).unwrap(), None);
        app.session.execute("nest.set", &json!({"widthMm":205.5,"heightMm":180.25})).unwrap();
        let size = sheet_size(&app, &ctx).unwrap().unwrap();
        assert_eq!(size_label(size), "205.5 × 180.25 mm");
        assert_ne!(size, board.size());
        assert_eq!(app.session.doc().unwrap().doc.artboards[0].rect, board);
        app.session.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(sheet_size(&app, &ctx).unwrap(), None);
    }
}
