//! The formatting bar over the composer: buttons that put the Markdown it takes
//! around what's selected (bold, italic, strike, code), before its lines (a quote,
//! a list) or in its place (a link), and the same as keys while typing.

use crate::ui::style::icons::Icon;
use crate::ui::style::{colors, metrics, typography as ty};
use crate::ui::widgets;
use eframe::egui::{self, Align, CornerRadius, Layout, Rect, Sense, Ui, vec2};

/// The bar's height, above the box.
pub const BAR: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Bold,
    Italic,
    Strike,
    Code,
    CodeBlock,
    Quote,
    Bullets,
    Numbers,
}

/// What `style` makes of `text` with the characters `from..to` selected: the new
/// text and what's selected in it after (in characters). Done again, it's undone.
pub fn apply(text: &str, from: usize, to: usize, style: Style) -> (String, usize, usize) {
    let (from, to) = (from.min(to), from.max(to));
    match style {
        Style::Bold => wrap(text, from, to, "**"),
        Style::Italic => wrap(text, from, to, "*"),
        Style::Strike => wrap(text, from, to, "~~"),
        Style::Code if selected(text, from, to).contains('\n') => block(text, from, to),
        Style::Code => wrap(text, from, to, "`"),
        Style::CodeBlock => block(text, from, to),
        Style::Quote | Style::Bullets | Style::Numbers => lines(text, from, to, style),
    }
}

/// `text` with the characters `from..to` swapped for a link to `url` reading
/// `label` (just the address, when there's no label or it's the address), and where
/// the cursor goes: after it.
pub fn link(text: &str, from: usize, to: usize, label: &str, url: &str) -> (String, usize) {
    let (from, to) = (from.min(to), from.max(to));
    let url = url.trim();
    let url = if url.contains("://") || url.starts_with("mailto:") {
        url.to_string()
    } else if url.contains('@') && !url.contains('/') {
        format!("mailto:{url}")
    } else {
        format!("https://{url}")
    };
    // Parentheses in the address would end the link early.
    let url = url.replace('(', "%28").replace(')', "%29").replace(' ', "%20");
    let label = label.trim().replace(['[', ']'], "");
    let put = if label.is_empty() || label == url { url } else { format!("[{label}]({url})") };
    let (a, b) = (byte(text, from), byte(text, to));
    let out = format!("{}{put}{}", &text[..a], &text[b..]);
    (out, from + put.chars().count())
}

fn byte(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |(at, _)| at)
}

fn chars(text: &str) -> usize {
    text.chars().count()
}

pub fn selected(text: &str, from: usize, to: usize) -> &str {
    let (from, to) = (from.min(to), from.max(to));
    &text[byte(text, from)..byte(text, to)]
}

/// Whether `text` has `marker` at `at` (a byte offset) on its own, not as part of a
/// longer run of its character (`*` in `**`).
fn marker_at(text: &str, at: usize, marker: &str) -> bool {
    if !text.get(at..).is_some_and(|t| t.starts_with(marker)) {
        return false;
    }
    let c = marker.chars().next().unwrap_or(' ');
    let before = text[..at].chars().last();
    let after = text[at + marker.len()..].chars().next();
    before != Some(c) && after != Some(c)
}

/// Put `marker` on both sides of the selection, less the spaces at its ends (each
/// line on its own, as the Markdown takes it), or take it off if it's there.
fn wrap(text: &str, from: usize, to: usize, marker: &str) -> (String, usize, usize) {
    let (a, b) = (byte(text, from), byte(text, to));
    let sel = &text[a..b];
    let m = marker.len();
    if sel.contains('\n') {
        let each: Vec<String> = sel
            .split('\n')
            .map(|line| {
                let t = line.trim();
                if t.is_empty() {
                    return line.to_string();
                }
                let lead = &line[..line.len() - line.trim_start().len()];
                let trail = &line[line.trim_end().len()..];
                format!("{lead}{marker}{t}{marker}{trail}")
            })
            .collect();
        let joined = each.join("\n");
        let out = format!("{}{joined}{}", &text[..a], &text[b..]);
        return (out, from, from + chars(&joined));
    }
    let lead = sel.len() - sel.trim_start().len();
    let trail = sel.len() - sel.trim_end().len();
    let (a, b) = (a + lead, b - trail);
    let from = chars(&text[..a]);
    if a >= b {
        // Nothing selected: the markers, with the cursor between them.
        let out = format!("{}{marker}{marker}{}", &text[..a], &text[a..]);
        let at = from + chars(marker);
        return (out, at, at);
    }
    let inner = &text[a..b];
    // Selected with its markers: they come off.
    if inner.len() > 2 * m && marker_at(text, a, marker) && marker_at(text, b - m, marker) {
        let bare = &inner[m..inner.len() - m];
        let out = format!("{}{bare}{}", &text[..a], &text[b..]);
        return (out, from, from + chars(bare));
    }
    // Its markers just outside it: they come off.
    if a >= m && marker_at(text, a - m, marker) && marker_at(text, b, marker) {
        let out = format!("{}{inner}{}", &text[..a - m], &text[b + m..]);
        let from = from - chars(marker);
        return (out, from, from + chars(inner));
    }
    let out = format!("{}{marker}{inner}{marker}{}", &text[..a], &text[b..]);
    let from = from + chars(marker);
    (out, from, from + chars(inner))
}

/// The byte range of the whole lines the selection touches (a selection ending at a
/// line's start leaves that line out).
fn line_span(text: &str, a: usize, b: usize) -> (usize, usize) {
    let start = text[..a].rfind('\n').map_or(0, |i| i + 1);
    let b = if b > a && text[..b].ends_with('\n') { b - 1 } else { b };
    let end = text[b..].find('\n').map_or(text.len(), |i| b + i);
    (start, end.max(start))
}

/// A list item's marker at the start of `line` (after its indent): its length in bytes
/// and whether it's numbered.
fn list_marker(line: &str) -> Option<(usize, bool)> {
    let t = line.trim_start();
    let indent = line.len() - t.len();
    if t.starts_with("- ") || t.starts_with("* ") || t.starts_with("• ") {
        return Some((indent + t.chars().next().map_or(1, char::len_utf8) + 1, false));
    }
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    (digits > 0 && t[digits..].starts_with(". ")).then_some((indent + digits + 2, true))
}

fn quote_marker(line: &str) -> Option<usize> {
    let t = line.trim_start();
    let indent = line.len() - t.len();
    let rest = t.strip_prefix('>')?;
    Some(indent + 1 + usize::from(rest.starts_with(' ')))
}

/// A quote or a list: each line the selection touches gets its marker, or loses it
/// when they all have it.
fn lines(text: &str, from: usize, to: usize, style: Style) -> (String, usize, usize) {
    let (a, b) = (byte(text, from), byte(text, to));
    let (start, end) = line_span(text, a, b);
    let block: Vec<&str> = text[start..end].split('\n').collect();
    let has = |line: &str| match style {
        Style::Quote => quote_marker(line).is_some(),
        Style::Bullets => list_marker(line).is_some_and(|(_, numbered)| !numbered),
        _ => list_marker(line).is_some_and(|(_, numbered)| numbered),
    };
    let filled: Vec<&&str> = block.iter().filter(|l| !l.trim().is_empty()).collect();
    let undo = !filled.is_empty() && filled.iter().all(|l| has(l));
    let single = block.len() == 1;
    let mut n = 0;
    let new: Vec<String> = block
        .iter()
        .map(|line| {
            if undo {
                let cut = match style {
                    Style::Quote => quote_marker(line),
                    _ => list_marker(line).map(|(len, _)| len),
                };
                return cut.map_or_else(|| line.to_string(), |len| line[len..].to_string());
            }
            // Empty lines stay empty (a quote keeps them in it), but for the one the cursor is on.
            if line.trim().is_empty() && !single {
                return if style == Style::Quote { ">".into() } else { line.to_string() };
            }
            match style {
                Style::Quote => format!("> {line}"),
                _ => {
                    // Another kind of list (or the same, renumbered) gives way.
                    let bare = list_marker(line).map_or(*line, |(len, _)| &line[len..]);
                    n += 1;
                    if style == Style::Bullets { format!("- {bare}") } else { format!("{n}. {bare}") }
                }
            }
        })
        .collect();
    let joined = new.join("\n");
    let out = format!("{}{joined}{}", &text[..start], &text[end..]);
    let first = chars(&text[..start]);
    if from == to && single {
        // The cursor stays where it was in the line's text.
        let moved = chars(&joined) as isize - chars(&text[start..end]) as isize;
        let at = (from as isize + moved).max(first as isize) as usize;
        let at = at.min(first + chars(&joined));
        return (out, at, at);
    }
    (out, first, first + chars(&joined))
}

/// The lines touched between ``` fences, each on its own line; on an empty line, the
/// fences with the cursor between them.
fn block(text: &str, from: usize, to: usize) -> (String, usize, usize) {
    let (a, b) = (byte(text, from), byte(text, to));
    let (start, end) = line_span(text, a, b);
    let inner = &text[start..end];
    let out = format!("{}```\n{inner}\n```{}", &text[..start], &text[end..]);
    let first = chars(&text[..start]) + 4;
    if inner.trim().is_empty() {
        return (out, first, first);
    }
    (out, first, first + chars(inner))
}

/// The selection in the box `id` (in characters, in order), or its end.
fn selection(ctx: &egui::Context, id: egui::Id, text: &str) -> (usize, usize) {
    let range = egui::TextEdit::load_state(ctx, id).and_then(|s| s.cursor.char_range());
    let end = chars(text);
    range.map_or((end, end), |r| {
        let (p, s): (usize, usize) = (usize::from(r.primary.index).min(end), usize::from(r.secondary.index).min(end));
        (p.min(s), p.max(s))
    })
}

fn select(ctx: &egui::Context, id: egui::Id, from: usize, to: usize) {
    let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(from), egui::text::CCursor::new(to))));
    state.store(ctx, id);
    ctx.memory_mut(|m| m.request_focus(id));
}

/// Apply `style` to the selection in the box `id`, whose text is `draft`.
pub fn style(ctx: &egui::Context, id: egui::Id, draft: &mut String, style: Style) {
    let (from, to) = selection(ctx, id, draft);
    let (out, a, b) = apply(draft, from, to, style);
    *draft = out;
    select(ctx, id, a, b);
}

/// The keys for it while typing in the box `id`: ⌘B, ⌘I, ⌘⇧X. True when one was used.
pub fn keys(ui: &Ui, id: egui::Id, draft: &mut String) -> bool {
    let cmd = egui::Modifiers::COMMAND;
    let picked = ui.input_mut(|i| {
        if i.consume_key(cmd, egui::Key::B) {
            Some(Style::Bold)
        } else if i.consume_key(cmd, egui::Key::I) {
            Some(Style::Italic)
        } else if i.consume_key(cmd | egui::Modifiers::SHIFT, egui::Key::X) {
            Some(Style::Strike)
        } else {
            None
        }
    });
    picked.is_some_and(|s| {
        style(ui.ctx(), id, draft, s);
        true
    })
}

/// A link being made: what it reads, where it goes and what it replaces.
#[derive(Clone, Default)]
struct LinkForm {
    label: String,
    url: String,
    from: usize,
    to: usize,
    fresh: bool,
}

fn looks_like_url(s: &str) -> bool {
    let s = s.trim();
    !s.is_empty() && !s.contains(char::is_whitespace) && (s.contains("://") || s.starts_with("www.") || s.starts_with("mailto:"))
}

/// A button drawn by `paint` (a letter, say) rather than an icon.
fn glyph_button(ui: &mut Ui, hint: &str, paint: impl FnOnce(&egui::Painter, Rect, egui::Color32)) -> egui::Response {
    let p = colors();
    let (rect, response) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
    widgets::control(ui, &response, egui::Role::Button, hint);
    if response.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(metrics::RADIUS), p.hover);
    }
    let color = if response.hovered() { p.text } else { p.dim };
    paint(ui.painter(), rect, color);
    response.on_hover_text(hint)
}

fn letter(painter: &egui::Painter, rect: Rect, text: &str, color: egui::Color32, format: impl FnOnce(&mut egui::TextFormat)) {
    let mut f = egui::TextFormat::simple(egui::FontId::new(16.0, ty::bold()), color);
    format(&mut f);
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, f);
    let galley = painter.layout_job(job);
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
}

fn gap(ui: &mut Ui) {
    let p = colors();
    let (r, _) = ui.allocate_exact_size(vec2(9.0, 30.0), Sense::hover());
    ui.painter().vline(r.center().x, r.center().y - 8.0..=r.center().y + 8.0, egui::Stroke::new(1.0, p.line));
}

/// A labelled one-line field in a box of its own, lit while it's being typed in.
fn field(ui: &mut Ui, label: &str, value: &mut String, hint: &str) -> egui::Response {
    let p = colors();
    ui.label(egui::RichText::new(label).font(ty::small_strong()).color(p.dim));
    let id = ui.next_auto_id();
    let focused = ui.memory(|m| m.has_focus(id));
    egui::Frame::new()
        .fill(p.surface)
        .stroke(egui::Stroke::new(1.0, if focused { p.accent } else { p.border }))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::singleline(value)
                    .id(id)
                    .hint_text(egui::RichText::new(hint).color(p.faint))
                    .frame(egui::Frame::NONE)
                    .margin(egui::Margin::ZERO)
                    .desired_width(f32::INFINITY)
                    .font(ty::small())
                    .text_color(p.text),
            )
        })
        .inner
}

/// A button as a pill: filled with the accent when it's the one to press.
fn pill(ui: &mut Ui, text: &str, enabled: bool, primary: bool) -> egui::Response {
    let p = colors();
    let galley = ui.painter().layout_no_wrap(text.to_string(), ty::small_strong(), p.text);
    let size = vec2(galley.size().x + 28.0, 30.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    widgets::control(ui, &response, egui::Role::Button, text);
    let (fill, color) = match (primary, enabled) {
        (true, true) => (if response.hovered() { p.accent } else { p.accent_fill }, p.on_accent),
        (true, false) => (p.border, p.faint),
        (false, _) => (if response.hovered() { p.hover } else { p.surface }, p.text),
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, text, ty::small_strong(), color);
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// The bar in `rect`, for the box `id` whose text is `draft`.
pub fn bar(ui: &mut Ui, rect: Rect, id: egui::Id, draft: &mut String) {
    let p = colors();
    let ctx = ui.ctx().clone();
    let shortcut = |modifiers, key| ctx.format_shortcut(&egui::KeyboardShortcut::new(modifiers, key));
    let cmd = egui::Modifiers::COMMAND;
    let mut row = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(Layout::left_to_right(Align::Center)));
    row.spacing_mut().item_spacing.x = 2.0;
    let mut picked = None;
    let bold = format!("Bold ({})", shortcut(cmd, egui::Key::B));
    if glyph_button(&mut row, &bold, |pt, r, c| letter(pt, r, "B", c, |_| {})).clicked() {
        picked = Some(Style::Bold);
    }
    let italic = format!("Italic ({})", shortcut(cmd, egui::Key::I));
    if glyph_button(&mut row, &italic, |pt, r, c| {
        letter(pt, r, "I", c, |f| {
            f.italics = true;
            f.font_id.family = egui::FontFamily::Proportional;
        });
    })
    .clicked()
    {
        picked = Some(Style::Italic);
    }
    let strike = format!("Strikethrough ({})", shortcut(cmd | egui::Modifiers::SHIFT, egui::Key::X));
    if glyph_button(&mut row, &strike, |pt, r, c| letter(pt, r, "S", c, |f| f.strikethrough = egui::Stroke::new(1.5, c))).clicked() {
        picked = Some(Style::Strike);
    }
    gap(&mut row);
    let link = widgets::icon_button(&mut row, Icon::Link, "Link");
    if widgets::icon_button(&mut row, Icon::Quote, "Quote").clicked() {
        picked = Some(Style::Quote);
    }
    if glyph_button(&mut row, "Code", |pt, r, c| {
        letter(pt, r, "</>", c, |f| f.font_id = egui::FontId::monospace(12.0));
    })
    .clicked()
    {
        picked = Some(Style::Code);
    }
    if glyph_button(&mut row, "Code block", |pt, r, c| {
        pt.rect_stroke(r.shrink(7.0), CornerRadius::same(3), egui::Stroke::new(1.4, c), egui::StrokeKind::Middle);
        letter(pt, r, "{}", c, |f| f.font_id = egui::FontId::monospace(10.0));
    })
    .clicked()
    {
        picked = Some(Style::CodeBlock);
    }
    gap(&mut row);
    if widgets::icon_button(&mut row, Icon::Bullets, "Bulleted list").clicked() {
        picked = Some(Style::Bullets);
    }
    if widgets::icon_button(&mut row, Icon::Numbers, "Numbered list").clicked() {
        picked = Some(Style::Numbers);
    }
    if let Some(s) = picked {
        style(&ctx, id, draft, s);
    }

    // The link: what it reads and where it goes, filled from what's selected.
    let form_id = id.with("link");
    if link.clicked() {
        let (from, to) = selection(&ctx, id, draft);
        let sel = selected(draft, from, to).trim().to_string();
        let form = if looks_like_url(&sel) {
            LinkForm { url: sel, from, to, fresh: true, ..Default::default() }
        } else {
            LinkForm { label: sel, from, to, fresh: true, ..Default::default() }
        };
        ctx.data_mut(|d| d.insert_temp(form_id, form));
    }
    let mut done = None;
    let frame = egui::Frame::new()
        .fill(p.panel)
        .stroke(egui::Stroke::new(1.0, p.line))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .shadow(ui.style().visuals.popup_shadow);
    let mut popup = egui::Popup::menu(&link);
    // DRIFT_DEMO_LINK: the link's form open. (Only then: setting it replaces the click that opens it.)
    if std::env::var_os("DRIFT_DEMO_LINK").is_some() {
        popup = popup.open_memory(egui::SetOpenCommand::Bool(true));
        if !ctx.data(|d| d.get_temp::<LinkForm>(form_id).is_some()) {
            ctx.data_mut(|d| d.insert_temp(form_id, LinkForm { label: "the docs".into(), fresh: true, ..Default::default() }));
        }
    }
    popup.align(egui::RectAlign::TOP_START).gap(8.0).frame(frame).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(
        |ui| {
            let mut form: LinkForm = ctx.data(|d| d.get_temp(form_id)).unwrap_or_default();
            ui.set_width(300.0);
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(egui::RichText::new("Insert a link").font(ty::body_strong()).color(p.text));
            ui.add_space(6.0);
            let text = field(ui, "Text", &mut form.label, "What it reads (the address if empty)");
            ui.add_space(6.0);
            let address = field(ui, "Address", &mut form.url, "https://");
            // The one still empty (the address, when neither is filled) takes the keys, asked
            // until it has them: the composer may have them for the frame the form opens.
            if form.fresh {
                let to = if form.url.is_empty() { &address } else { &text };
                if to.has_focus() {
                    form.fresh = false;
                } else {
                    to.request_focus();
                    ui.ctx().request_repaint();
                }
            }
            let ready = !form.url.trim().is_empty();
            let entered = (address.lost_focus() || text.lost_focus()) && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.add_space(10.0);
            let (insert, cancel) = ui
                .with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    (pill(ui, "Insert", ready, true), pill(ui, "Cancel", true, false))
                })
                .inner;
            if ready && (insert.clicked() || entered) {
                done = Some(form.clone());
                ui.close();
            } else if cancel.clicked() {
                ui.close();
            }
            ctx.data_mut(|d| d.insert_temp(form_id, form));
        },
    );
    if let Some(form) = done {
        let (out, at) = self::link(draft, form.from, form.to, &form.label, &form.url);
        *draft = out;
        select(&ctx, id, at, at);
        ctx.data_mut(|d| d.remove::<LinkForm>(form_id));
    }
}

#[cfg(test)]
mod tests {
    use super::{Style, apply, link};

    fn run(text: &str, from: usize, to: usize, style: Style) -> (String, usize, usize) {
        apply(text, from, to, style)
    }

    #[test]
    fn emphasis_wraps_the_selection_and_comes_off_again() {
        assert_eq!(run("say hello now", 4, 9, Style::Bold), ("say **hello** now".into(), 6, 11));
        assert_eq!(run("say **hello** now", 6, 11, Style::Bold), ("say hello now".into(), 4, 9));
        assert_eq!(run("say **hello** now", 4, 13, Style::Bold), ("say hello now".into(), 4, 9));
        // The spaces at its ends stay outside.
        assert_eq!(run("say hello now", 3, 10, Style::Italic), ("say *hello* now".into(), 5, 10));
        // Italic isn't taken for half of bold.
        assert_eq!(run("**hello**", 2, 7, Style::Italic), ("***hello***".into(), 3, 8));
        // Nothing selected: the markers, the cursor between.
        assert_eq!(run("a ", 2, 2, Style::Strike), ("a ~~~~".into(), 4, 4));
        // Over lines, each on its own.
        assert_eq!(run("one\ntwo", 0, 7, Style::Bold).0, "**one**\n**two**");
        // Code over lines is a block.
        assert_eq!(run("one\ntwo", 0, 7, Style::Code).0, "```\none\ntwo\n```");
        assert_eq!(run("čćž x", 0, 3, Style::Code), ("`čćž` x".into(), 1, 4));
    }

    #[test]
    fn quotes_and_lists_go_before_each_line() {
        assert_eq!(run("a\nb", 0, 3, Style::Quote).0, "> a\n> b");
        assert_eq!(run("> a\n> b", 0, 7, Style::Quote).0, "a\nb");
        assert_eq!(run("x\na\n\nb\ny", 2, 6, Style::Bullets).0, "x\n- a\n\n- b\ny");
        assert_eq!(run("- a\n- b", 0, 7, Style::Numbers).0, "1. a\n2. b");
        assert_eq!(run("1. a\n2. b", 0, 9, Style::Numbers).0, "a\nb");
        // The cursor in a line keeps its place in its text.
        assert_eq!(run("hello", 2, 2, Style::Bullets), ("- hello".into(), 4, 4));
        assert_eq!(run("", 0, 0, Style::Quote), ("> ".into(), 2, 2));
        assert_eq!(run("x\n", 2, 2, Style::Numbers), ("x\n1. ".into(), 5, 5));
    }

    #[test]
    fn a_link_replaces_the_selection() {
        assert_eq!(link("see docs here", 4, 8, "docs", "example.com/a(b)"), ("see [docs](https://example.com/a%28b%29) here".into(), 40));
        assert_eq!(link("", 0, 0, "", "https://x.io"), ("https://x.io".into(), 12));
        assert_eq!(link("", 0, 0, "", "me@x.io"), ("mailto:me@x.io".into(), 14));
    }
}
