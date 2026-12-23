//! A second conversation beside the open one (split view). It shows its messages as
//! last fetched, kept up to date; a click in it makes it the open one, to write in,
//! and the open one comes here in its place.

use super::{conversation, list};
use crate::model::Kind;
use crate::ui::style::icons::{self, Icon};
use crate::ui::style::{colors, metrics, typography as ty};
use crate::ui::workspace::Workspace;
use eframe::egui::{self, Align, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};

/// The box at the bottom standing for the composer, as tall as an empty one.
const COMPOSER: f32 = conversation::IDLE_COMPOSER;

pub fn show(ui: &mut Ui, ws: &mut Workspace) {
    let p = colors();
    let full = ui.max_rect();
    let Some(id) = ws.beside.clone() else { return };
    let directory = ws.directory.clone().unwrap_or_default();
    let conversation = directory.conversation(&id).cloned();
    let title = conversation.as_ref().map_or(String::new(), |c| c.title.clone());
    let channel = conversation.as_ref().is_some_and(|c| c.kind == Kind::Channel) || directory.channel(&id).is_some();

    // The header: its picture, name and where it is, and a button to close the split.
    let header = Rect::from_min_size(full.min, vec2(full.width(), metrics::HEADER));
    let inner = header.shrink2(vec2(metrics::PAGE_PAD, 0.0));
    let pic = Rect::from_min_size(pos2(inner.left(), header.center().y - 18.0), vec2(36.0, 36.0));
    if let Some(c) = &conversation {
        list::lead_with(ui, ws, c, pic, p.panel, false);
    }
    let sub = match directory.channel(&id) {
        Some((team, _)) => team.name.clone(),
        None if conversation.as_ref().is_some_and(|c| c.kind == Kind::Meeting) => "Meeting chat".into(),
        None => String::new(),
    };
    let text = Rect::from_min_max(pos2(pic.right() + 12.0, header.top()), pos2(inner.right() - 46.0, header.bottom()));
    let mut t = ui.new_child(egui::UiBuilder::new().max_rect(text).layout(Layout::top_down(Align::Min)));
    t.add_space(if sub.is_empty() { 22.0 } else { 13.0 });
    t.spacing_mut().item_spacing.y = 1.0;
    t.add(egui::Label::new(RichText::new(&title).font(ty::title()).color(p.text)).truncate().selectable(false));
    if !sub.is_empty() {
        t.label(RichText::new(sub).font(ty::small()).color(p.faint));
    }
    ui.painter().hline(full.x_range(), header.bottom() - 0.5, Stroke::new(1.0, p.line));

    // The messages, to read; a click anywhere in them brings the conversation to the front.
    let bottom = full.bottom() - COMPOSER;
    // Its newest pin, as the open conversation shows it, so nothing moves when they swap.
    let pinned = ws.pinned_of(&id).to_vec();
    let mut top = header.bottom();
    if !pinned.is_empty() {
        let strip = Rect::from_min_size(pos2(full.left(), top), vec2(full.width(), conversation::PINNED_STRIP));
        conversation::still_pin_strip(ui, strip, &pinned);
        top = strip.bottom();
    }
    let body = Rect::from_min_max(pos2(full.left(), top), pos2(full.right(), bottom));
    let mut page = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
    match ws.beside_messages() {
        None => {
            page.add_space(40.0);
            page.vertical_centered(|ui| ui.spinner());
        }
        Some(messages) => {
            let me = ws.me_id.clone();
            let read_by = ws.read_cache.get(&id).cloned().unwrap_or_default();
            let is_chat = conversation.as_ref().is_some_and(|c| matches!(c.kind, Kind::Chat | Kind::Meeting));
            let members = conversation.as_ref().map(|c| c.members.clone()).unwrap_or_default();
            let names = ws.names();
            let authors = ws.authors();
            let private = ws.private_chats();
            let reminders = ws.reminders_here();
            let saved = ws.saved_ids();
            let custom_emoji = ws.custom_emoji.clone();
            let recent_emoji = ws.recent_emoji.clone().unwrap_or_default();
            let previews = std::mem::take(&mut ws.previews);
            let mut view = conversation::View {
                me: &me,
                read_by: &read_by,
                seen_pending: read_by.is_empty() && is_chat,
                channel,
                meeting: conversation.as_ref().is_some_and(|c| c.kind == Kind::Meeting),
                open: None,
                focus: None,
                scrolled: true,
                newest: crate::ui::workspace::NEWEST,
                conversation: &id,
                top_at: None,
                day_in_view: false,
                custom_emoji: &custom_emoji,
                recent_emoji: &recent_emoji,
                new_after: conversation.as_ref().and_then(|c| c.read_up_to.filter(|_| c.unread)),
                new_scrolled: true,
                members: &members,
                names: &names,
                authors: &authors,
                private: &private,
                reminders: &reminders,
                saved: &saved,
                compact: ws.options.compact,
                pins: None,
                previews: ws.options.link_previews.then_some(&previews),
                wanted: Vec::new(),
            };
            egui::ScrollArea::vertical().id_salt(("beside", &id)).stick_to_bottom(true).auto_shrink([false, false]).show(&mut page, |ui| {
                Frame::new().inner_margin(Margin::symmetric(metrics::PAGE_PAD as i8, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if messages.is_empty() {
                        ui.add_space(30.0);
                        ui.vertical_centered(|ui| ui.label(RichText::new("No messages yet.").font(ty::body()).color(p.faint)));
                    } else {
                        // What's clicked here only brings it to the front (the click
                        // below is over everything).
                        let _ = conversation::at_width(ui, |ui| conversation::list(ui, &mut ws.pictures, &messages, &mut view));
                    }
                });
            });
            let wanted = view.wanted;
            conversation::want_previews(ws, previews, wanted);
        }
    }

    // In place of the composer: a box that brings the conversation to the front to write in.
    let hint = if title.is_empty() {
        "Click to write here".to_string()
    } else if channel {
        format!("Message #{title}")
    } else {
        format!("Message {title}")
    };
    conversation::idle_composer(ui, Rect::from_min_max(pos2(full.left(), bottom), full.max), &hint);

    // Over everything but the close button: a click brings it to the front.
    let close = Rect::from_min_size(pos2(header.right() - metrics::PAGE_PAD - 34.0, header.center().y - 17.0), vec2(34.0, 34.0));
    let front =
        ui.interact(Rect::from_min_max(pos2(full.left(), header.top()), full.max), ui.scope_id().with("beside-front"), Sense::click());
    let to_composer = front.clicked() && front.interact_pointer_pos().is_some_and(|at| at.y >= bottom);
    let close_response = ui.interact(close, ui.scope_id().with("close-beside"), Sense::click()).on_hover_text("Close the split");
    ui.painter().rect_filled(close, CornerRadius::same(10), if close_response.hovered() { p.hover } else { p.surface });
    icons::paint(ui.painter(), Rect::from_center_size(close.center(), vec2(15.0, 15.0)), Icon::Close, p.dim);
    if close_response.clicked() {
        ws.beside = None;
    } else if front.clicked() {
        ws.open(&id);
        if to_composer {
            conversation::focus_composer(ui, false);
        }
    }
}
