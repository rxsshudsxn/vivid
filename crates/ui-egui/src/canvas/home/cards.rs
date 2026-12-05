//! File cards share the engine's first-page preview and the bounded, background thumbnail store.
use super::{Ui, folders::Entry};
use craft::behavior::IconId;
use craft::ui::buttons::Button;
use craft::ui::contract::{Props as _, Show as _, Sizing};
use craft::ui::list::ThumbAspect;
use craft::ui::primitives::HAlign;
use craft::ui::primitives::textures::{LoadedPicture, Priority, Revision, ThumbRender, ThumbRequest, ThumbSource, ThumbnailOptions, Thumbnails};
use craft::ui::tile_grid::Tile;
use std::path::{Path, PathBuf};
use vectorcraft_engine::{cmd::place, file_access};

struct Preview(Option<std::time::SystemTime>);

impl ThumbSource<PathBuf> for Preview {
    fn revision(&self, _: &PathBuf, _: &ThumbRequest) -> Revision {
        Revision::of(&self.0)
    }
    fn render(&self, path: &PathBuf, request: &ThumbRequest) -> ThumbRender {
        let path = path.clone();
        let size = request.side;
        let scope = file_access::ScopeHandle::capture();
        ThumbRender::Later(Box::new(move |cancel| {
            if cancel.is_cancelled() {
                return Ok(LoadedPicture::Blank);
            }
            let image = scope.run(|| {
                let info = place::read_info(&serde_json::json!({"path": path, "thumbnail": size})).ok()?;
                let png = vectorcraft_format::base64_decode(info["thumbnailBase64"].as_str()?)?;
                let image = craft_image_codecs::decode_as(craft_image_codecs::Format::Png, &png).ok()?;
                Some(egui::ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], &image.to_rgba8()))
            });
            Ok(image.map_or(LoadedPicture::Blank, LoadedPicture::Image))
        }))
    }
}

pub(super) fn name(path: &Path) -> std::borrow::Cow<'_, str> {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy()
}

pub(super) fn item(ui: &mut Ui, entry: &Entry, grid: bool, height: f32) -> egui::Response {
    let path = &entry.path;
    let name = name(path).into_owned();
    let detail = if entry.folder { tl!("Folder").to_string() } else { path.extension().unwrap_or_default().to_string_lossy().to_uppercase() };
    let (_, rect) = ui.allocate_space(egui::vec2(ui.available_width(), height));
    let icon = IconId::new(if entry.folder { "folder" } else { "file" });
    if !grid {
        return Button::new(name)
            .id_salt(path)
            .icon(icon)
            .tooltip(path.display().to_string())
            .align(HAlign::Start)
            .sizing(Sizing::FillWidth)
            .show_at(ui, rect)
            .response;
    }
    let mut tile = Tile::new(name.clone()).accessible_name(name.clone()).id_salt(path).card().detail(detail).tooltip(path.display().to_string());
    if entry.folder || !ui.is_rect_visible(rect) {
        tile = tile.icon(icon);
    } else {
        let thumbs = Thumbnails::in_context(ui.ctx(), "vivid-home-artwork", ThumbnailOptions::new().max_side(320));
        let request = ThumbRequest::for_cell(rect.width(), ui.ctx().pixels_per_point());
        let state = thumbs.state(ui.ctx(), &Preview(entry.modified), path, &request, Priority::VISIBLE);
        if state.shown().is_some() {
            tile = tile.thumb(ThumbAspect::new(4, 3), move |cx, rect| {
                thumbs.paint(cx, rect, &state, &Default::default());
            });
        } else {
            tile = tile.icon(icon);
        }
    }
    let response = tile.show_at(ui, rect).response;
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, response.enabled(), &name));
    response
}
