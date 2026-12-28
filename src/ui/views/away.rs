//! What the user says of themselves, in sheets over the window, from their menu:
//! their status message (and when it clears), and out of office (Outlook's automatic
//! replies, which Teams shows): on now or for a while, with what it replies inside
//! the organisation and out.

use super::topbar::{segments, switch_row};
use crate::model::{AutoReplies, time};
use crate::ui::style::{colors, typography as ty};
use crate::ui::workspace::Workspace;
use eframe::egui::{self, CornerRadius, Frame, Margin, RichText, Stroke, Ui, vec2};

/// Teams takes status messages up to this long.
const NOTE_MAX: usize = 280;
/// How far back and ahead a day of out of office may be stepped to.
const DAYS_BACK: i64 = 60;
const DAYS_AHEAD: i64 = 365;

/// An open sheet.
pub enum Sheet {
    Note(NoteForm),
    OutOfOffice(Box<AwayForm>),
}

impl Sheet {
    /// The status message sheet, starting from the one set.
    pub fn note(ws: &Workspace) -> Sheet {
        Sheet::Note(NoteForm { text: ws.my_note.message.clone(), clear: Clear::Never, focused: false })
    }

    /// The out-of-office sheet: Outlook's replies are read again for it.
    pub fn out_of_office(ctx: &egui::Context, ws: &mut Workspace) -> Sheet {
        ws.read_auto_replies(ctx);
        Sheet::OutOfOffice(Box::default())
    }
}

/// When a status message clears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clear {
    Never,
    Hour,
    FourHours,
    Today,
    Week,
}

impl Clear {
    const ALL: [(Clear, &'static str); 5] = [
        (Clear::Never, "Never"),
        (Clear::Hour, "1 hour"),
        (Clear::FourHours, "4 hours"),
        (Clear::Today, "Today"),
        (Clear::Week, "This week"),
    ];

    fn until(self, now: i64) -> Option<i64> {
        match self {
            Clear::Never => None,
            Clear::Hour => Some(now + 3_600_000),
            Clear::FourHours => Some(now + 4 * 3_600_000),
            Clear::Today => Some(time::local_at(now, 1, 0)),
            // The end of Sunday.
            Clear::Week => Some(time::local_at(now, 7 - time::weekday_number(now) % 7, 0)),
        }
    }
}

pub struct NoteForm {
    text: String,
    clear: Clear,
    focused: bool,
}

/// Out of office as edited: filled from Outlook's once they're read.
#[derive(Default)]
pub struct AwayForm {
    filled: bool,
    on: bool,
    reply: String,
    outside: bool,
    outside_reply: String,
    contacts_only: bool,
    scheduled: bool,
    /// From and until: days from today, and the time as typed.
    start: (i64, String),
    end: (i64, String),
}

impl AwayForm {
    fn fill(&mut self, r: &AutoReplies, now: i64) {
        self.filled = true;
        self.on = r.on;
        self.reply = r.reply.clone();
        self.outside = r.outside.is_some();
        self.outside_reply = r.outside.clone().unwrap_or_default();
        self.contacts_only = r.contacts_only;
        self.scheduled = r.between.is_some();
        // Unscheduled: from the next full hour until the same time a week on.
        let (start, end) = r.between.unwrap_or_else(|| {
            let hour = time::local_at(now, 0, (time::minutes_of_day(now) / 60 + 1) * 60);
            (hour, hour + 7 * 86_400_000)
        });
        let day_clock = |at: i64| ((time::day_number(at) - time::day_number(now)).clamp(-DAYS_BACK, DAYS_AHEAD), time::clock(at));
        self.start = day_clock(start);
        self.end = day_clock(end);
    }

    /// The replies as saved, or why they can't be.
    fn replies(&self, now: i64) -> Result<AutoReplies, &'static str> {
        if self.on && self.reply.trim().is_empty() {
            return Err("Write the reply people get");
        }
        let between = if self.on && self.scheduled {
            let at = |(day, clock): &(i64, String)| time::parse_clock(clock).map(|m| time::local_at(now, *day, m));
            let start = at(&self.start).ok_or("Type the start time like 08:00")?;
            let end = at(&self.end).ok_or("Type the end time like 17:00")?;
            if end <= start {
                return Err("The end is before the start");
            }
            if end <= now {
                return Err("That time has passed");
            }
            Some((start, end))
        } else {
            None
        };
        Ok(AutoReplies {
            on: self.on,
            between,
            reply: self.reply.trim().to_string(),
            outside: self.outside.then(|| self.outside_reply.trim().to_string()),
            contacts_only: self.contacts_only,
        })
    }
}

pub fn show(ctx: &egui::Context, ws: &mut Workspace) {
    let mut away = ws.away.take();
    let open = match &mut away {
        Some(Sheet::Note(form)) => note(ctx, ws, form),
        Some(Sheet::OutOfOffice(form)) => out_of_office(ctx, ws, form),
        None => return,
    };
    // A sheet set meanwhile (out of office from the status message one) wins.
    if ws.away.is_none() && open {
        ws.away = away;
    }
}

fn frame() -> Frame {
    Frame::new().fill(colors().panel).corner_radius(CornerRadius::same(16)).inner_margin(Margin::same(20))
}

/// The status message sheet; false once it's closed.
fn note(ctx: &egui::Context, ws: &mut Workspace, form: &mut NoteForm) -> bool {
    let p = colors();
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("status-message")).frame(frame()).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(RichText::new("Status message").font(ty::title()).color(p.text));
        ui.label(RichText::new("Shown with your name in Teams.").font(ty::small()).color(p.faint));
        ui.add_space(8.0);
        let field = ui.add(
            egui::TextEdit::multiline(&mut form.text)
                .char_limit(NOTE_MAX)
                .hint_text("What's going on?")
                .font(ty::body())
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 8)),
        );
        if !form.focused {
            form.focused = true;
            field.request_focus();
        }
        let left = NOTE_MAX - form.text.chars().count();
        ui.label(RichText::new(format!("{left} left")).font(ty::meta()).color(p.faint));
        ui.add_space(4.0);
        ui.label(RichText::new("CLEAR AFTER").font(ty::section()).color(p.faint));
        if let Some(clear) = segments(ui, "note-clear", &Clear::ALL, form.clear) {
            form.clear = clear;
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if ui.link(RichText::new("Schedule out of office…").font(ty::small())).clicked() {
                ws.away = Some(Sheet::out_of_office(ui.ctx(), ws));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if primary(ui, "Done", true).clicked() {
                    let text = form.text.trim().to_string();
                    let until = (!text.is_empty()).then(|| form.clear.until(time::now_ms())).flatten();
                    if text != ws.my_note.message || until.is_some() {
                        ws.set_note(ui.ctx(), text, until);
                    }
                    close = true;
                }
                if !ws.my_note.message.is_empty() && secondary(ui, "Clear message").clicked() {
                    ws.set_note(ui.ctx(), String::new(), None);
                    close = true;
                }
                if secondary(ui, "Cancel").clicked() {
                    close = true;
                }
            });
        });
    });
    !(close || modal.should_close())
}

/// The out-of-office sheet; false once it's closed (or saved).
fn out_of_office(ctx: &egui::Context, ws: &mut Workspace, form: &mut AwayForm) -> bool {
    let p = colors();
    let now = time::now_ms();
    if !form.filled
        && let Some(replies) = &ws.auto_replies
    {
        form.fill(replies, now);
    }
    let mut close = false;
    let modal = egui::Modal::new(egui::Id::unique("out-of-office")).frame(frame()).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(RichText::new("Out of office").font(ty::title()).color(p.text));
        ui.add(
            egui::Label::new(
                RichText::new("Automatic replies to the mail you get, in Outlook. Teams shows you out of office while they're on.")
                    .font(ty::small())
                    .color(p.faint),
            )
            .wrap(),
        );
        ui.add_space(6.0);
        if !form.filled {
            match &ws.auto_replies_error {
                Some(error) => {
                    ui.add(egui::Label::new(RichText::new(error).font(ty::small()).color(p.danger)).wrap());
                }
                None => {
                    ui.vertical_centered(|ui| ui.spinner());
                }
            }
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary(ui, "Close").clicked() {
                    close = true;
                }
            });
            return;
        }
        let saving = ws.saving_auto_replies();
        ui.add_enabled_ui(!saving, |ui| {
            if switch_row(ui, "Turn on automatic replies", "And show as out of office in Teams", form.on) {
                form.on = !form.on;
            }
            if form.on {
                ui.label(RichText::new("REPLY").font(ty::section()).color(p.faint));
                text_box(ui, &mut form.reply, "I'm out of office until … For anything urgent, reach …");
                if switch_row(ui, "Only for a while", "From and until a day and time", form.scheduled) {
                    form.scheduled = !form.scheduled;
                }
                if form.scheduled {
                    when(ui, "From", "away-start", &mut form.start, now);
                    when(ui, "Until", "away-end", &mut form.end, now);
                }
                if switch_row(ui, "Reply outside my organisation", "To mail from other companies", form.outside) {
                    form.outside = !form.outside;
                }
                if form.outside {
                    let audience = [(true, "My contacts only"), (false, "Everyone outside")];
                    if let Some(only) = segments(ui, "away-audience", &audience, form.contacts_only) {
                        form.contacts_only = only;
                    }
                    text_box(ui, &mut form.outside_reply, "The reply people outside get");
                }
            }
        });
        ui.add_space(4.0);
        let replies = form.replies(now);
        let (line, color) = match (&replies, &ws.auto_replies_error) {
            (_, Some(error)) => (error.clone(), p.danger),
            (Err(why), _) => (why.to_string(), p.danger),
            (Ok(r), _) => (spoken(r, now), p.dim),
        };
        ui.add(egui::Label::new(RichText::new(line).font(ty::small()).color(color)).wrap());
        ui.add_space(8.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if saving {
                ui.spinner();
            } else if primary(ui, "Save", replies.is_ok()).clicked()
                && let Ok(r) = replies
            {
                ws.save_auto_replies(ui.ctx(), r);
            }
            if secondary(ui, "Cancel").clicked() {
                close = true;
            }
        });
    });
    // Once saved, the workspace closes it; while saving, it stays.
    !(close || (modal.should_close() && !ws.saving_auto_replies()))
}

/// What saving would do, in words.
fn spoken(r: &AutoReplies, now: i64) -> String {
    let at = |t: i64| time::ahead(t, now).replacen("Today", "today", 1).replacen("Tomorrow", "tomorrow", 1);
    match (r.on, r.between) {
        (false, _) => "Automatic replies off".into(),
        (true, None) => "Out of office from now until you turn it off".into(),
        (true, Some((start, end))) if start <= now => format!("Out of office from now until {}", at(end)),
        (true, Some((start, end))) => format!("Out of office from {} until {}", at(start), at(end)),
    }
}

/// A day stepped through with ‹ › and a time as typed, on one line.
fn when(ui: &mut Ui, label: &str, salt: &str, at: &mut (i64, String), now: i64) {
    let p = colors();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.add_sized(vec2(44.0, 30.0), egui::Label::new(RichText::new(label).font(ty::small()).color(p.dim)));
        let step = |ui: &mut Ui, text: &str, enabled: bool| {
            ui.add_enabled(enabled, egui::Button::new(RichText::new(text).font(ty::body_strong())).min_size(vec2(30.0, 30.0))).clicked()
        };
        if step(ui, "‹", at.0 > -DAYS_BACK) {
            at.0 -= 1;
        }
        let (rect, field) = ui.allocate_exact_size(vec2(220.0, 30.0), egui::Sense::click());
        let border = if field.hovered() { p.accent } else { p.border };
        ui.painter().rect(rect, CornerRadius::same(8), p.surface, Stroke::new(1.0, border), egui::StrokeKind::Inside);
        let day = if at.0 < 0 { format!("{} days ago", -at.0) } else { time::day_ahead(now, at.0) };
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, day, ty::small(), p.text);
        let field = field.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Pick a day");
        calendar(ui, &field, salt, &mut at.0, now);
        if step(ui, "›", at.0 < DAYS_AHEAD) {
            at.0 += 1;
        }
        ui.add(
            egui::TextEdit::singleline(&mut at.1)
                .id_salt(salt)
                .font(ty::body())
                .hint_text("08:00")
                .desired_width(64.0)
                .margin(Margin::symmetric(8, 6)),
        );
    });
}

/// A month to pick a day from, under the day clicked: ‹ › through the months,
/// today marked, the day chosen filled, days out of reach greyed.
fn calendar(ui: &mut Ui, field: &egui::Response, salt: &str, day: &mut i64, now: i64) {
    let p = colors();
    let today = time::day_number(now);
    let shown_id = field.id.with(("away-month", salt));
    // The month shown starts as the chosen day's, each time it opens.
    if field.clicked() {
        let (year, month, _) = time::date_of(today + *day);
        ui.ctx().data_mut(|d| d.insert_temp(shown_id, (year, month)));
    }
    let frame = Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(12))
        .shadow(ui.style().visuals.popup_shadow);
    let mut popup = egui::Popup::menu(field);
    if salt == "away-end" && std::env::var("DRIFT_DEMO_AWAY").as_deref() == Ok("calendar") {
        popup = popup.open_memory(egui::SetOpenCommand::Bool(true));
    }
    popup.align(egui::RectAlign::BOTTOM_START).gap(4.0).frame(frame).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(
        |ui| {
            let (mut year, mut month) = ui.ctx().data(|d| d.get_temp::<(i64, u32)>(shown_id)).unwrap_or_else(|| {
                let (y, m, _) = time::date_of(today + *day);
                (y, m)
            });
            let first = time::date_number(year, month, 1);
            let next = if month == 12 { time::date_number(year + 1, 1, 1) } else { time::date_number(year, month + 1, 1) };
            let (low, high) = (today - DAYS_BACK, today + DAYS_AHEAD);
            const CELL: egui::Vec2 = vec2(36.0, 30.0);
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            ui.horizontal(|ui| {
                ui.set_width(CELL.x * 7.0 + 12.0);
                let arrow = |ui: &mut Ui, text: &str, enabled: bool| {
                    ui.add_enabled(enabled, egui::Button::new(RichText::new(text).font(ty::body_strong())).frame(false).min_size(CELL))
                        .clicked()
                };
                if arrow(ui, "‹", first > low) {
                    (year, month) = if month == 1 { (year - 1, 12) } else { (year, month - 1) };
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if arrow(ui, "›", next <= high) {
                        (year, month) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
                    }
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new(time::month_title(year, month)).font(ty::body_strong()).color(p.text));
                    });
                });
            });
            ui.ctx().data_mut(|d| d.insert_temp(shown_id, (year, month)));
            ui.horizontal(|ui| {
                for name in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                    ui.add_sized(CELL, egui::Label::new(RichText::new(name).font(ty::small()).color(p.faint)));
                }
            });
            // Monday first: 1970-01-01, day 0, was a Thursday.
            let lead = (first + 3).rem_euclid(7);
            let mut d = first - lead;
            while d < next {
                ui.horizontal(|ui| {
                    for _ in 0..7 {
                        if d < first || d >= next {
                            ui.allocate_exact_size(CELL, egui::Sense::hover());
                        } else {
                            let chosen = d == today + *day;
                            let color = if chosen {
                                p.on_accent
                            } else if d == today {
                                p.accent
                            } else {
                                p.text
                            };
                            let font = if chosen || d == today { ty::small_strong() } else { ty::small() };
                            let label = RichText::new(time::date_of(d).2.to_string()).font(font).color(color);
                            let button = egui::Button::new(label)
                                .min_size(CELL)
                                .corner_radius(CornerRadius::same(8))
                                .frame_when_inactive(chosen)
                                .fill(if chosen { p.accent_fill } else { egui::Color32::TRANSPARENT });
                            if ui.add_enabled((low..=high).contains(&d), button).clicked() {
                                *day = d - today;
                                ui.close();
                            }
                        }
                        d += 1;
                    }
                });
            }
        },
    );
}

fn text_box(ui: &mut Ui, text: &mut String, hint: &str) {
    ui.add(
        egui::TextEdit::multiline(text)
            .hint_text(hint)
            .font(ty::small())
            .desired_rows(3)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(10, 8)),
    );
}

fn primary(ui: &mut Ui, label: &str, enabled: bool) -> egui::Response {
    let p = colors();
    let button = egui::Button::new(RichText::new(label).font(ty::small_strong()).color(p.on_accent))
        .fill(p.accent_fill)
        .corner_radius(CornerRadius::same(8))
        .min_size(vec2(0.0, 32.0));
    ui.add_enabled(enabled, button)
}

fn secondary(ui: &mut Ui, label: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(label).font(ty::small())).min_size(vec2(0.0, 32.0)))
}
