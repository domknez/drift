//! The tabs over the conversation: each conversation open in one, with its name,
//! a dot when something new came, and a × to close it. Shown with two or more.

use crate::model::Conversation;
use crate::ui::style::icons::{self, Icon};
use crate::ui::style::{colors, typography as ty};
use crate::ui::workspace::Workspace;
use eframe::egui::{self, CornerRadius, Rect, Sense, Ui, pos2, vec2};

/// How tall the strip is.
pub const HEIGHT: f32 = 34.0;
const WIDEST: f32 = 220.0;
const NARROWEST: f32 = 90.0;
const PICTURE: f32 = 18.0;

pub fn show(ui: &mut Ui, ws: &mut Workspace, strip: Rect) {
    let p = colors();
    let tabs = ws.chat_tabs.clone();
    let gap = 4.0;
    let width = ((strip.width() - gap * (tabs.len() as f32 - 1.0)) / tabs.len() as f32).clamp(NARROWEST, WIDEST);
    let mut close = None;
    let mut open = None;
    let mut x = strip.left();
    let mut clip = ui.new_child(egui::UiBuilder::new().max_rect(strip));
    clip.set_clip_rect(strip);
    let ui = &mut clip;
    for id in &tabs {
        let rect = Rect::from_min_size(pos2(x, strip.top()), vec2(width, strip.height() - 4.0));
        x += width + gap;
        let c: Option<Conversation> = ws.directory.as_ref().and_then(|d| d.conversation(id)).cloned();
        let title = c.as_ref().map_or_else(|| "Chat".to_string(), |c| c.title.clone());
        let on = ws.open.as_deref() == Some(id.as_str());
        let response = ui.interact(rect, ui.scope_id().with(("chat-tab", id)), Sense::click());
        crate::ui::widgets::control(ui, &response, egui::Role::Tab, &title);
        let hovered = response.hovered();
        let fill = if on {
            p.panel
        } else if hovered {
            p.hover
        } else {
            egui::Color32::TRANSPARENT
        };
        // The open one runs into the conversation under it.
        let (shape, corners) = if on {
            (Rect::from_min_max(rect.min, pos2(rect.right(), strip.bottom())), CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 })
        } else {
            (rect, CornerRadius::same(10))
        };
        ui.painter().rect_filled(shape, corners, fill);
        let mut left = rect.left() + 10.0;
        if let Some(c) = &c {
            let pic = Rect::from_min_size(pos2(left, rect.center().y - PICTURE / 2.0), vec2(PICTURE, PICTURE));
            super::list::lead(ui, ws, c, pic, fill);
            left = pic.right() + 8.0;
        }
        // The × on the open tab and under the pointer; a dot for something new elsewhere.
        let cross = Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), vec2(20.0, 20.0));
        let unread = !on && c.as_ref().is_some_and(|c| c.unread && !c.muted);
        let right = if on || hovered || unread { cross.left() - 4.0 } else { rect.right() - 10.0 };
        let color = if on { p.text } else { p.dim };
        let font = if unread { ty::item_unread() } else { ty::small_strong() };
        let mut job = egui::text::LayoutJob::simple_singleline(title.clone(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width((right - left).max(0.0));
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(pos2(left, rect.center().y - galley.size().y / 2.0), galley, color);
        if on || hovered {
            let x = ui.interact(cross, ui.scope_id().with(("chat-tab-close", id)), Sense::click());
            if x.hovered() {
                ui.painter().rect_filled(cross, CornerRadius::same(6), p.hover);
            }
            icons::paint(ui.painter(), Rect::from_center_size(cross.center(), vec2(11.0, 11.0)), Icon::Close, p.dim);
            if x.on_hover_text("Close the tab").clicked() {
                close = Some(id.clone());
            }
        } else if unread {
            ui.painter().circle_filled(cross.center(), 4.0, p.accent_fill);
        }
        if response.middle_clicked() {
            close = Some(id.clone());
        } else if response.clicked() && close.is_none() {
            open = Some(id.clone());
        }
        response.on_hover_text(&title).context_menu(|ui| {
            if ui.button("Close the tab").clicked() {
                close = Some(id.clone());
                ui.close();
            }
            if ui.button("Close the other tabs").clicked() {
                ws.chat_tabs.retain(|t| t == id);
                open = Some(id.clone());
                ui.close();
            }
        });
    }
    if let Some(id) = close {
        ws.close_tab(&id);
    } else if let Some(id) = open {
        ws.open(&id);
    }
}
