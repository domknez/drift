//! The list as a rail: the chats' pictures alone, pinned first, with a dot for
//! something new. A click opens one; its name shows under the pointer.

use crate::model::{Conversation, Directory, Kind};
use crate::ui::style::colors;
use crate::ui::style::icons::Icon;
use crate::ui::widgets;
use crate::ui::workspace::Workspace;
use eframe::egui::{self, Align, CornerRadius, Layout, Rect, Sense, Ui, pos2, vec2};

const CELL: f32 = 48.0;
const PICTURE: f32 = 36.0;

pub fn show(ui: &mut Ui, ws: &mut Workspace) {
    let p = colors();
    let full = ui.max_rect();
    let Some(d) = ws.directory.clone() else {
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(full.shrink(8.0)));
        c.add_space(20.0);
        c.vertical_centered(|ui| ui.spinner());
        return;
    };
    let at = Rect::from_center_size(pos2(full.center().x, full.top() + 28.0), vec2(30.0, 30.0));
    let mut c = ui.new_child(egui::UiBuilder::new().max_rect(at));
    let keys = ui.ctx().format_shortcut(&egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::N));
    if widgets::icon_button(&mut c, Icon::Compose, &format!("New chat ({keys})")).clicked() {
        ws.new_chat();
    }
    let (pinned, recent) = shown(ws, &d);
    let area = Rect::from_min_max(pos2(full.left(), at.bottom() + 10.0), pos2(full.right(), full.bottom() - 6.0));
    let mut body = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Center)));
    egui::ScrollArea::vertical()
        .id_salt("rail")
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(&mut body, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for c in &pinned {
                cell(ui, ws, c);
            }
            if !pinned.is_empty() && !recent.is_empty() {
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 12.0), Sense::hover());
                ui.painter().hline(rect.center().x - 12.0..=rect.center().x + 12.0, rect.center().y, egui::Stroke::new(1.0, p.line));
            }
            for c in &recent {
                cell(ui, ws, c);
            }
            ui.add_space(8.0);
        });
}

/// The chats the rail shows, as the list shows them under All: message requests and
/// those pinned, then the rest newest first (channels are under Teams).
fn shown(ws: &Workspace, d: &Directory) -> (Vec<Conversation>, Vec<Conversation>) {
    let listed = |c: &&Conversation| matches!(c.kind, Kind::Chat | Kind::Meeting) && !c.request && !ws.is_hidden(c);
    // Message requests first, as in the list.
    let pinned = d
        .conversations
        .iter()
        .filter(|c| c.request && c.kind != Kind::Channel)
        .chain(d.conversations.iter().filter(|c| c.pinned).filter(listed))
        .cloned()
        .collect();
    let mut meetings = 0;
    let recent = d
        .conversations
        .iter()
        .filter(|c| !c.pinned)
        .filter(listed)
        .filter(|c| {
            if c.kind != Kind::Meeting {
                return true;
            }
            meetings += 1;
            meetings <= super::list::MEETINGS_IN_RECENT || c.unread
        })
        .cloned()
        .collect();
    (pinned, recent)
}

fn cell(ui: &mut Ui, ws: &mut Workspace, c: &Conversation) {
    let p = colors();
    let selected = ws.open.as_deref() == Some(c.id.as_str());
    let (outer, response) = ui.allocate_exact_size(vec2(ui.available_width(), CELL), Sense::click());
    let unread = c.unread && !c.muted;
    widgets::control(ui, &response, egui::Role::ListItem, &format!("{}{}", c.title, if unread { ", unread" } else { "" }));
    let rect = Rect::from_center_size(outer.center(), vec2(CELL, CELL));
    let behind = if selected {
        p.selected
    } else if response.hovered() {
        p.hover
    } else {
        p.panel
    };
    if selected || response.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(12), behind);
    }
    let pic = Rect::from_center_size(rect.center(), vec2(PICTURE, PICTURE));
    let mut faded = ui.new_child(egui::UiBuilder::new().max_rect(outer));
    if c.muted {
        faded.multiply_opacity(0.55);
    }
    super::list::lead_with(&mut faded, ws, c, pic, behind, false);
    if unread {
        let dot = pic.right_top() + vec2(-3.0, 3.0);
        ui.painter().circle_filled(dot, 5.5, behind);
        ui.painter().circle_filled(dot, 4.0, p.accent_fill);
    }
    let own_tab = response.double_clicked() || response.middle_clicked() || (response.clicked() && ui.input(|i| i.modifiers.command));
    if own_tab {
        ws.open_in_tab(&c.id);
    } else if response.clicked() {
        ws.open(&c.id);
    }
    let hint = match ws.presence_of(c) {
        Some(presence) => format!("{} · {}", c.title, presence.label()),
        None => c.title.clone(),
    };
    let response = response.on_hover_text(hint);
    response.context_menu(|ui| super::list::conversation_menu(ui, ws, c));
}
