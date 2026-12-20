//! The left sidebar on the Simple screens: New project (make something, or just look inside
//! something), pinned builds (`crate::pins`), your projects, and Settings. Chrome background, quiet section captions, rounded rows with a soft
//! fill on the one that's open.

use crate::i18n::tr;
use crate::make::{ago, status_shown};
use crate::state::Screen;
use crate::theme::{self, Tokens};
use crate::{CraftApp, icons, widgets};
use egui::{RichText, Sense, Ui, Vec2};

pub const WIDTH: f32 = 248.0;
/// Folded to icons.
pub const FOLDED: f32 = 56.0;
/// Below this window width the sidebar folds by itself, leaving the room to the screen.
const FOLD_BELOW: f32 = 900.0;

/// Folded: by the person, or because the window is narrow.
pub fn folded(app: &CraftApp, ctx: &egui::Context) -> bool {
    app.state.sidebar_folded || ctx.content_rect().width() < FOLD_BELOW
}

pub fn width(app: &CraftApp, ctx: &egui::Context) -> f32 {
    if folded(app, ctx) { FOLDED } else { WIDTH }
}
const ROW_H: f32 = 34.0;
/// Compact height for the AI session usage row in the OpenHarmony sidebar footer.
#[cfg(any(target_env = "ohos", test))]
const USAGE_ROW_H: f32 = 28.0;
/// Room above the first row and below Settings.
const EDGE: f32 = 14.0;

pub fn show(app: &mut CraftApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let fold = folded(app, ui.ctx());
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("sidebar-folded"), fold));
    let w = ui.available_width();
    // Settings sits at the bottom under a rule, as far from the window's edge as New project is
    // from the title bar; everything else scrolls above it.
    let gap = ui.spacing().item_spacing.y;
    #[cfg(target_env = "ohos")]
    let download = crate::engine_ui::global_download(app);
    #[cfg(target_env = "ohos")]
    let footer_h = ohos_footer_height(gap, download.is_some(), app.session_usage.used_anything());
    #[cfg(not(target_env = "ohos"))]
    let footer_h = gap + 10.0 + ROW_H + EDGE;
    let top_h = (ui.available_height() - footer_h).max(120.0);
    ui.allocate_ui_with_layout(Vec2::new(w, top_h), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_height(top_h);
        ui.add_space(EDGE);
        // Fold to icons, or open again (a narrow window keeps it folded).
        let narrow = ui.ctx().content_rect().width() < FOLD_BELOW;
        if !narrow {
            let (icon, tip) = if fold { ("chevron-right", "Show the sidebar") } else { ("chevron-left", "Fold the sidebar") };
            // Over the row icons when folded, in the corner when open.
            let layout = if fold { egui::Layout::top_down(egui::Align::Center) } else { egui::Layout::right_to_left(egui::Align::Min) };
            ui.with_layout(layout, |ui| {
                if icons::button(ui, icon, theme::ControlSize::Small, false, tip).clicked() {
                    app.state.sidebar_folded = !fold;
                }
            });
        }
        let home = app.state.screen == Screen::Home;
        if row(ui, "plus", "New project", None, home).clicked() {
            app.state.screen = Screen::Home;
        }
        // Advanced mode's workbench sits beside the projects, so builds stay in sight.
        if !app.beginner() && row(ui, "microscope", "Workbench", None, false).clicked() {
            app.state.screen = Screen::Workbench;
            app.ensure_rail_loaded();
        }
        section_gap(ui, fold, 18.0);
        // Pinned builds, between the screens and the projects, to open in one click.
        crate::pins::section(app, ui, fold);
        // Folded, the heading's words don't fit: the rule and the icon stay, on the same line, so
        // nothing moves when the sidebar folds.
        let refresh = |ui: &mut Ui| icons::button(ui, "refresh-cw", theme::ControlSize::Small, false, "Look for projects again").clicked();
        let again = if fold {
            centred_row(ui, 22.0, refresh)
        } else {
            ui.horizontal(|ui| {
                ui.add_space(theme::space::MD);
                widgets::caption(ui, "Projects");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), refresh).inner
            })
            .inner
        };
        if again {
            app.refresh_projects();
        }
        ui.add_space(theme::space::XS);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if app.projects.is_empty() && !fold {
                egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 8, top: 2, bottom: 2 }).show(ui, |ui| {
                    ui.label(RichText::new(tr("Nothing made yet. What you make shows up here.")).color(t.text_faint).size(theme::SMALL));
                });
                return;
            }
            let open_root = (app.state.screen == Screen::Project).then(|| app.workspace.as_ref().map(|w| w.root.clone())).flatten();
            let mut open = None;
            for ws in app.projects.clone().iter() {
                let m = &ws.manifest;
                let (label, fg, _) = status_shown(app, ws, &t);
                // What needs the person is said in words, not only a dot.
                let urgent = matches!(label, "Needs you" | "Interrupted");
                let r = row(ui, crate::make::project_icon(m), &m.name, Some((fg, label, urgent)), open_root.as_ref() == Some(&ws.root)).on_hover_text(format!(
                    "{} · {}",
                    m.request,
                    ago(m.updated_ms)
                ));
                // Right-click: rename, duplicate or delete it.
                r.context_menu(|ui| crate::manage::menu(app, ui, ws));
                if r.clicked() {
                    open = Some(ws.clone());
                }
            }
            if let Some(ws) = open {
                app.open_workspace(ws);
            }
        });
    });
    ui.painter().hline(ui.max_rect().x_range(), ui.cursor().top() + 1.0, egui::Stroke::new(1.0, t.separator));
    ui.add_space(theme::space::MD);
    #[cfg(target_env = "ohos")]
    ohos_footer(app, ui, fold, download);
    if row(ui, "settings", "Settings", None, app.state.settings_open).clicked() {
        app.state.settings_open = !app.state.settings_open;
    }
}

/// Total height reserved below the scrolling section on OpenHarmony, where Simple/sidebar screens
/// hide the top title bar and fold its status/mode controls above Settings.
#[cfg(any(target_env = "ohos", test))]
fn ohos_footer_height(gap: f32, has_download: bool, has_usage: bool) -> f32 {
    let mut h = gap + theme::space::MD + ROW_H + EDGE;
    h += ROW_H + gap;
    if has_download {
        h += ROW_H + gap;
    }
    if has_usage {
        h += USAGE_ROW_H + gap;
    }
    h
}

/// Status and mode controls that live in the top bar on desktop, folded above Settings on
/// OpenHarmony when the top bar is hidden.
#[cfg(any(target_env = "ohos", test))]
fn ohos_footer(app: &mut CraftApp, ui: &mut Ui, fold: bool, download: Option<(String, Option<f32>, String)>) {
    if let Some((title, fraction, message)) = download {
        download_row(app, ui, fold, title, fraction, message);
    }
    usage_row(app, ui, fold);
    deep_row(app, ui, fold);
}

#[cfg(any(target_env = "ohos", test))]
fn download_row(app: &mut CraftApp, ui: &mut Ui, fold: bool, title: String, fraction: Option<f32>, message: String) {
    let t = Tokens::get(ui.ctx());
    let text = match fraction {
        Some(f) => format!("{title} · {:.0}%", f * 100.0),
        None => title,
    };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
    let h = widgets::hover_t(ui, &resp);
    ui.painter().rect(rect, t.radius, theme::mix(t.raised, t.hover, h), egui::Stroke::new(1.0, t.card_border), egui::StrokeKind::Inside);
    let icon_x = if fold { rect.center().x } else { rect.left() + 22.0 };
    let icon_y = if fold { rect.center().y - 2.0 } else { rect.center().y };
    icons::paint(ui, egui::Rect::from_center_size(egui::pos2(icon_x, icon_y), Vec2::splat(16.0)), "download", theme::icon::SM, t.accent);
    let f = fraction.unwrap_or_else(|| (ui.input(|i| i.time) * 0.6).fract() as f32).clamp(0.0, 1.0);
    if fold {
        let track = egui::Rect::from_min_size(egui::pos2(rect.left() + 6.0, rect.bottom() - 5.5), Vec2::new((rect.width() - 12.0).max(8.0), 2.5));
        ui.painter().rect_filled(track, 1.25, t.separator);
        ui.painter().rect_filled(egui::Rect::from_min_size(track.min, Vec2::new(track.width() * f, track.height())), 1.25, t.accent);
    } else {
        let max_w = (rect.width() - 48.0).max(20.0);
        let mut job = egui::text::LayoutJob::simple_singleline(text.clone(), egui::FontId::proportional(theme::CAPTION), t.text);
        job.wrap = egui::text::TextWrapping::truncate_at_width(max_w);
        let g = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(rect.left() + 38.0, rect.top() + 5.0), g, t.text);
        let track = egui::Rect::from_min_size(egui::pos2(rect.left() + 38.0, rect.bottom() - 7.0), Vec2::new(max_w, 3.0));
        ui.painter().rect_filled(track, 1.5, t.separator);
        ui.painter().rect_filled(egui::Rect::from_min_size(track.min, Vec2::new(track.width() * f, track.height())), 1.5, t.accent);
    }
    widgets::focus_ring(ui, &resp, rect);
    widgets::animate(ui, std::time::Duration::from_millis(250));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text.clone()));
    let tip = match (fold, message.is_empty()) {
        (true, false) => format!("{text}\n{message}"),
        (false, false) => message,
        (_, true) => text,
    };
    if resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        app.state.modal = Some(match app.engine_flow.job {
            Some((b, _)) => crate::state::Modal::Engine(b),
            None => crate::state::Modal::Ghidra,
        });
    }
}

#[cfg(any(target_env = "ohos", test))]
fn usage_row(app: &CraftApp, ui: &mut Ui, fold: bool) {
    let u = &app.session_usage;
    if !u.used_anything() {
        return;
    }
    let t = Tokens::get(ui.ctx());
    let text = if u.priced { crate::usage::cost_short(u) } else { crate::usage::token_total(u, true) };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), USAGE_ROW_H), Sense::hover());
    ui.painter().rect_filled(rect, t.radius, t.raised);
    let icon_x = if fold { rect.center().x } else { rect.left() + 22.0 };
    icons::paint(ui, egui::Rect::from_center_size(egui::pos2(icon_x, rect.center().y), Vec2::splat(14.0)), "gauge", theme::icon::SM, t.text_dim);
    if !fold {
        let max_w = (rect.width() - 48.0).max(20.0);
        let mut job = egui::text::LayoutJob::simple_singleline(text.clone(), egui::FontId::proportional(theme::CAPTION), t.text_dim);
        job.wrap = egui::text::TextWrapping::truncate_at_width(max_w);
        let g = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(rect.left() + 38.0, rect.center().y - g.size().y / 2.0), g, t.text_dim);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
    resp.on_hover_ui(|ui| {
        ui.label(RichText::new(tr("AI use this session")).font(theme::semibold(theme::SMALL)));
        if fold {
            ui.label(RichText::new(&text).font(theme::semibold(theme::CAPTION)).color(t.text));
        }
        ui.label(crate::usage::explain(u, "Since Craft Anything opened."));
    });
}

#[cfg(any(target_env = "ohos", test))]
fn deep_row(app: &mut CraftApp, ui: &mut Ui, fold: bool) {
    let t = Tokens::get(ui.ctx());
    let deep = app.settings.deep_mode;
    let missing = app.ghidra_missing();
    let label = tr(if deep { "Deep" } else { "Clean room" });
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
    let h = widgets::hover_t(ui, &resp);
    ui.painter().rect_filled(rect, t.radius, theme::mix(egui::Color32::TRANSPARENT, t.hover, h));
    let (icon, col) = if deep { ("microscope", t.accent) } else { ("shield-check", t.success) };
    let icon_x = if fold { rect.center().x } else { rect.left() + 22.0 };
    icons::paint(ui, egui::Rect::from_center_size(egui::pos2(icon_x, rect.center().y), Vec2::splat(16.0)), icon, theme::icon::MD, col);
    if !fold {
        let ink = theme::mix(t.text_dim, t.text, h);
        let max_w = (rect.width() - 38.0 - 40.0).max(20.0);
        let mut job = egui::text::LayoutJob::simple_singleline(label.clone(), egui::FontId::proportional(theme::SMALL), ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width(max_w);
        let g = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(rect.left() + 38.0, rect.center().y - g.size().y / 2.0), g, ink);
        let sw = egui::Rect::from_center_size(egui::pos2(rect.right() - 21.0, rect.center().y), Vec2::new(22.0, 12.0));
        let how = ui.ctx().animate_bool(resp.id, deep);
        ui.painter().rect_filled(sw, 6.0, if deep { t.accent } else { t.pressed });
        let knob_x = egui::lerp(sw.left() + 6.0..=sw.right() - 6.0, how);
        ui.painter().circle_filled(egui::pos2(knob_x, sw.center().y), 4.5, t.on_accent);
    }
    widgets::focus_ring(ui, &resp, rect);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, !deep, tr("Clean room")));
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_ui(|ui| {
        let heading = if fold { format!("{} · {label}", tr("Clean room or Deep")) } else { tr("Clean room or Deep") };
        ui.label(RichText::new(heading).font(theme::semibold(theme::SMALL)));
        ui.label(tr(
            "Clean room: nothing inside the original is read. We work from what you can see: pictures, the page as a visitor sees it, and watching it run.",
        ));
        ui.label(tr("Deep: we read its code, files and page source with every tool we have, and with Ghidra when it's installed. Click to switch."));
        if missing {
            ui.label(RichText::new(tr("Ghidra isn't installed, so the built-in decompiler stands in. Get it in Settings → Engines.")).color(t.warning));
        }
    });
    if resp.clicked() {
        app.set_deep(!deep);
    }
}

/// A folded section's heading: a row as tall as the open one, with something `width` wide centred.
pub(crate) fn centred_row<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.horizontal(|ui| {
        ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
        add(ui)
    })
    .inner
}

/// The space before a section. Folded, a rule across it takes the place of the section's name.
pub(crate) fn section_gap(ui: &mut Ui, fold: bool, height: f32) {
    let y = ui.cursor().top() + height / 2.0;
    ui.add_space(height);
    if fold {
        let t = Tokens::get(ui.ctx());
        ui.painter().hline(ui.max_rect().shrink2(Vec2::new(12.0, 0.0)).x_range(), y, egui::Stroke::new(1.0, t.separator));
    }
}

/// One sidebar row: icon, label, and for projects a status dot, or the status in words when it
/// needs the person (`urgent`). `on` = the open one.
pub(crate) fn row(ui: &mut Ui, icon: &str, label: &str, status: Option<(egui::Color32, &str, bool)>, on: bool) -> egui::Response {
    let t = Tokens::get(ui.ctx());
    let fold = ui.data(|d| d.get_temp::<bool>(egui::Id::unique("sidebar-folded")).unwrap_or(false));
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
    let h = widgets::hover_t(ui, &resp);
    let fill = if on { t.pressed } else { theme::mix(egui::Color32::TRANSPARENT, t.hover, h) };
    ui.painter().rect_filled(rect, t.radius, fill);
    let ink = if on { t.text } else { theme::mix(t.text_dim, t.text, h) };
    // Project names are shown as written; the app's own rows are translated.
    let text = if status.is_some() { label.to_string() } else { tr(label) };
    let icon_x = if fold { rect.center().x } else { rect.left() + 22.0 };
    icons::paint(
        ui,
        egui::Rect::from_center_size(egui::pos2(icon_x, rect.center().y), Vec2::splat(16.0)),
        icon,
        theme::icon::MD,
        if on { t.text } else { t.icon },
    );
    let name = match status {
        Some((_, s, _)) => format!("{text}, {}", tr(s)),
        None => text.clone(),
    };
    // Folded: the icon, a dot for a project that needs the person, and the name on hover.
    if fold {
        if let Some((color, _, urgent)) = status
            && urgent
        {
            ui.painter().circle_filled(egui::pos2(rect.right() - 10.0, rect.top() + 9.0), 4.0, color);
        }
        widgets::focus_ring(ui, &resp, rect);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &name));
        return resp.on_hover_text(name).on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    // An urgent status is a small pill on the right; the name gives way to it.
    let pill = status.filter(|s| s.2).map(|(color, s, _)| (color, ui.painter().layout_no_wrap(tr(s), theme::semibold(theme::CAPTION), color)));
    let right = match (&pill, status) {
        (Some((_, g)), _) => g.size().x + 26.0,
        (None, Some(_)) => 26.0,
        (None, None) => 10.0,
    };
    let max_w = (rect.width() - 40.0 - right).max(20.0);
    let mut job = egui::text::LayoutJob::simple_singleline(text.clone(), egui::FontId::proportional(theme::SMALL), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_w);
    let g = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(rect.left() + 38.0, rect.center().y - g.size().y / 2.0), g, ink);
    match (pill, status) {
        (Some((color, g)), _) => {
            let r = egui::Rect::from_min_size(egui::pos2(rect.right() - 10.0 - g.size().x - 12.0, rect.center().y - 10.0), Vec2::new(g.size().x + 12.0, 20.0));
            ui.painter().rect_filled(r, r.height() / 2.0, color.gamma_multiply(0.16));
            ui.painter().galley(r.center() - g.size() / 2.0, g, color);
        }
        (None, Some((color, _, _))) => {
            ui.painter().circle_filled(egui::pos2(rect.right() - 16.0, rect.center().y), 3.5, color);
        }
        (None, None) => {}
    }
    widgets::focus_ring(ui, &resp, rect);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &name));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft_anything_engine::Mode;

    #[test]
    fn ohos_footer_fits_both_expanded_and_folded_sidebars() {
        let ctx = egui::Context::default();
        CraftApp::setup_context(&ctx);
        let mut app = crate::demo::app(crate::demo::engine(Mode::Beginner, true));
        app.session_usage.input_tokens = 12_500;
        app.session_usage.output_tokens = 3_200;

        for (fold, panel_w) in [(false, WIDTH), (true, FOLDED)] {
            let mut inner_w = 0.0_f32;
            let mut used_w = 0.0_f32;
            let mut panel_bottom = 0.0_f32;
            let mut settings_bottom = 0.0_f32;
            let mut out = ctx.run_ui(
                egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(panel_w, 600.0))), ..Default::default() },
                |ui| {
                    egui::Panel::left(egui::Id::unique(("ohos-footer-test", fold)))
                        .exact_size(panel_w)
                        .resizable(false)
                        .frame(egui::Frame::new().inner_margin(theme::pad::GUTTER))
                        .show(ui, |ui| {
                            ui.data_mut(|d| d.insert_temp(egui::Id::unique("sidebar-folded"), fold));
                            inner_w = ui.available_width();
                            panel_bottom = ui.max_rect().bottom();
                            let gap = ui.spacing().item_spacing.y;
                            let footer_h = ohos_footer_height(gap, true, app.session_usage.used_anything());
                            let top_h = (ui.available_height() - footer_h).max(120.0);
                            ui.allocate_exact_size(Vec2::new(inner_w, top_h), Sense::hover());
                            ui.add_space(theme::space::MD);
                            ohos_footer(&mut app, ui, fold, Some(("Getting Godot".into(), Some(0.42), "Downloading archive".into())));
                            let settings = row(ui, "settings", "Settings", None, false);
                            used_w = ui.min_rect().width();
                            settings_bottom = settings.rect.bottom();
                        });
                },
            );
            out.textures_delta.clear();
            assert!(used_w <= inner_w + 0.5, "footer overflowed horizontally (fold={fold}): used={used_w}, avail={inner_w}");
            let margin_bottom = panel_bottom - settings_bottom;
            assert!((margin_bottom - EDGE).abs() <= 1.0, "footer bottom margin mismatch (fold={fold}): got={margin_bottom}, expected={EDGE}");
        }
    }
}
