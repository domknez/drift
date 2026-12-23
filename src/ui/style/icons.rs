//! Small line icons painted with egui shapes, drawn on a 24-unit grid scaled into
//! the icon's rect.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    /// A channel.
    Hash,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    /// A calendar page: meetings.
    Calendar,
    /// A pull request's branches: cards from code hosts.
    Card,
    /// A paper plane: send.
    Send,
    /// An at sign: activity and mentions.
    At,
    /// A camera: a meeting / join.
    Video,
    /// A bell with a slash: muted.
    Mute,
    /// Two people: members.
    Members,
    /// A magnifier: search.
    Search,
    /// A speech bubble: chats.
    Chat,
    /// A bell: activity.
    Bell,
    /// A cross: close.
    Close,
    /// A tick: save, or sent.
    Check,
    /// Two ticks: seen.
    Seen,
    /// A smiling face: emoji.
    Smile,
    /// A paperclip: attach.
    Clip,
    /// A picture: an attached image.
    Image,
    /// An arrow down into a tray: a new version.
    Download,
    /// A page with a folded corner: a shared file.
    File,
    /// A handset: a call.
    Phone,
    /// A push pin: a pinned message.
    Pin,
    /// An arrow to the left: back.
    Back,
    /// A magnifier with a plus: zoom in.
    ZoomIn,
    /// A magnifier with a minus: zoom out.
    ZoomOut,
    /// Four corners: fit to the window.
    Fit,
    /// A pencil over a page: a new chat.
    Compose,
    /// A window with a panel down its left: the list beside the conversation.
    Sidebar,
    /// An underlined A: the formatting bar.
    Format,
    /// Two links of a chain: a link.
    Link,
    /// A bar beside lines: a quote.
    Quote,
    /// A ribbon with a notch: a saved message.
    Bookmark,
    /// Dots before lines: a bulleted list.
    Bullets,
    /// Numbers before lines: a numbered list.
    Numbers,
}

/// Paint `icon` into the square `rect`.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width() / 24.0;
    let at = |x: f32, y: f32| pos2(rect.left() + x * s, rect.top() + y * s);
    let stroke = Stroke::new((1.7 * s).max(1.2), color);
    let line = |points: &[(f32, f32)]| painter.add(Shape::line(points.iter().map(|&(x, y)| at(x, y)).collect(), stroke));
    let circle = |x: f32, y: f32, r: f32| painter.circle_stroke(at(x, y), r * s, stroke);
    let arc = |x: f32, y: f32, r: f32, from: f32, to: f32| painter.add(Shape::line(arc_points(at(x, y), r * s, from, to), stroke));
    match icon {
        Icon::Hash => {
            line(&[(4.5, 9.0), (19.5, 9.0)]);
            line(&[(4.5, 15.0), (19.5, 15.0)]);
            line(&[(10.0, 3.5), (8.0, 20.5)]);
            line(&[(16.0, 3.5), (14.0, 20.5)]);
        }
        Icon::ChevronDown => {
            line(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]);
        }
        Icon::ChevronUp => {
            line(&[(7.0, 14.0), (12.0, 9.0), (17.0, 14.0)]);
        }
        Icon::ChevronRight => {
            line(&[(10.0, 7.0), (15.0, 12.0), (10.0, 17.0)]);
        }
        Icon::Calendar => {
            painter.rect_stroke(Rect::from_min_max(at(3.5, 5.0), at(20.5, 21.0)), 2.0 * s, stroke, eframe::egui::StrokeKind::Middle);
            line(&[(3.5, 10.0), (20.5, 10.0)]);
            line(&[(8.0, 3.0), (8.0, 7.0)]);
            line(&[(16.0, 3.0), (16.0, 7.0)]);
        }
        Icon::Card => {
            circle(6.0, 6.0, 2.6);
            circle(18.0, 18.0, 2.6);
            line(&[(6.0, 8.6), (6.0, 21.0)]);
            line(&[(13.0, 6.0), (16.0, 6.0), (18.0, 8.0), (18.0, 15.4)]);
        }
        Icon::Send => {
            line(&[(21.0, 3.0), (10.5, 13.5)]);
            line(&[(21.0, 3.0), (14.0, 21.0), (10.5, 13.5), (3.0, 10.0), (21.0, 3.0)]);
        }
        Icon::At => {
            circle(12.0, 12.0, 3.8);
            line(&[(15.8, 8.2), (15.8, 13.0)]);
            arc(18.8, 13.0, 3.0, PI, TAU);
            arc(12.0, 12.0, 9.0, 0.15 * PI, 1.8 * PI);
        }
        Icon::Video => {
            painter.rect_stroke(Rect::from_min_max(at(3.0, 7.0), at(15.0, 17.0)), 2.0 * s, stroke, eframe::egui::StrokeKind::Middle);
            line(&[(15.0, 10.5), (21.0, 7.5), (21.0, 16.5), (15.0, 13.5)]);
        }
        Icon::Mute => {
            arc(12.0, 11.0, 6.0, PI, TAU);
            line(&[(6.0, 11.0), (6.0, 16.0), (18.0, 16.0), (18.0, 11.0)]);
            line(&[(10.0, 19.0), (14.0, 19.0)]);
            line(&[(3.0, 4.0), (21.0, 21.0)]);
        }
        Icon::Members => {
            circle(9.0, 8.0, 3.2);
            arc(9.0, 20.0, 6.0, PI, TAU);
            circle(16.5, 8.5, 2.6);
            arc(17.5, 19.0, 4.5, 1.15 * PI, TAU);
        }
        Icon::Search => {
            circle(11.0, 11.0, 6.5);
            line(&[(16.0, 16.0), (20.5, 20.5)]);
        }
        Icon::Bell => {
            arc(12.0, 10.0, 6.0, PI, TAU);
            line(&[(6.0, 10.0), (6.0, 15.0), (4.0, 17.5), (20.0, 17.5), (18.0, 15.0), (18.0, 10.0)]);
            arc(12.0, 19.5, 2.0, 0.0, PI);
        }
        Icon::Chat => {
            line(&[(4.0, 5.0), (20.0, 5.0), (20.0, 16.0), (8.0, 16.0), (4.0, 20.0), (4.0, 5.0)]);
        }
        Icon::Check => {
            line(&[(5.0, 12.5), (10.0, 17.5), (19.0, 7.0)]);
        }
        Icon::Seen => {
            line(&[(2.0, 12.5), (7.0, 17.5), (16.0, 7.0)]);
            line(&[(11.5, 16.0), (13.0, 17.5), (22.0, 7.0)]);
        }
        Icon::Close => {
            line(&[(6.0, 6.0), (18.0, 18.0)]);
            line(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::Clip => {
            line(&[
                (16.5, 6.0),
                (8.0, 14.5),
                (8.0, 16.0),
                (9.5, 17.5),
                (11.0, 17.5),
                (19.0, 9.5),
                (19.0, 6.0),
                (16.5, 3.5),
                (13.0, 3.5),
                (5.0, 11.5),
                (5.0, 17.5),
                (8.5, 21.0),
                (13.5, 21.0),
                (20.0, 14.5),
            ]);
        }
        Icon::Download => {
            line(&[(12.0, 3.5), (12.0, 15.0)]);
            line(&[(7.0, 10.5), (12.0, 15.5), (17.0, 10.5)]);
            line(&[(4.0, 15.0), (4.0, 19.5), (20.0, 19.5), (20.0, 15.0)]);
        }
        Icon::Image => {
            painter.rect_stroke(Rect::from_min_max(at(3.5, 4.5), at(20.5, 19.5)), 2.0 * s, stroke, eframe::egui::StrokeKind::Middle);
            circle(9.0, 9.5, 1.6);
            line(&[(4.0, 17.5), (10.0, 12.5), (13.5, 15.5), (16.0, 13.5), (20.0, 17.0)]);
        }
        Icon::Phone => {
            // A handset, earpiece up left and mouthpiece down right.
            line(&[
                (5.0, 3.5),
                (8.5, 3.5),
                (10.5, 8.0),
                (8.5, 10.0),
                (14.0, 15.5),
                (16.0, 13.5),
                (20.5, 15.5),
                (20.5, 19.0),
                (18.5, 20.5),
                (14.0, 20.0),
                (9.0, 17.0),
                (6.0, 14.0),
                (4.0, 10.0),
                (3.5, 5.5),
                (5.0, 3.5),
            ]);
        }
        Icon::Pin => {
            // A push pin leaning right: head, collar, needle.
            line(&[(14.0, 3.0), (21.0, 10.0)]);
            line(&[(15.5, 4.5), (11.5, 8.5), (7.5, 9.0), (15.0, 16.5), (15.5, 12.5), (19.5, 8.5)]);
            line(&[(11.2, 12.8), (4.0, 20.0)]);
        }
        Icon::Back => {
            line(&[(20.0, 12.0), (4.5, 12.0)]);
            line(&[(10.5, 6.0), (4.5, 12.0), (10.5, 18.0)]);
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            circle(10.5, 10.5, 6.5);
            line(&[(15.5, 15.5), (20.5, 20.5)]);
            line(&[(7.5, 10.5), (13.5, 10.5)]);
            if icon == Icon::ZoomIn {
                line(&[(10.5, 7.5), (10.5, 13.5)]);
            }
        }
        Icon::Fit => {
            line(&[(4.0, 9.0), (4.0, 4.0), (9.0, 4.0)]);
            line(&[(15.0, 4.0), (20.0, 4.0), (20.0, 9.0)]);
            line(&[(20.0, 15.0), (20.0, 20.0), (15.0, 20.0)]);
            line(&[(9.0, 20.0), (4.0, 20.0), (4.0, 15.0)]);
        }
        Icon::Sidebar => {
            line(&[(5.5, 4.5), (18.5, 4.5), (20.0, 6.0), (20.0, 18.0), (18.5, 19.5), (5.5, 19.5), (4.0, 18.0), (4.0, 6.0), (5.5, 4.5)]);
            line(&[(9.5, 4.5), (9.5, 19.5)]);
        }
        Icon::Format => {
            line(&[(6.0, 17.0), (12.0, 3.5), (18.0, 17.0)]);
            line(&[(8.2, 12.0), (15.8, 12.0)]);
            line(&[(4.0, 21.0), (20.0, 21.0)]);
        }
        Icon::Link => {
            // Two capsules on the diagonal, joined.
            let capsule = |(x1, y1): (f32, f32), (x2, y2): (f32, f32), r: f32| {
                let (a, b) = (at(x1, y1), at(x2, y2));
                let angle = (b.y - a.y).atan2(b.x - a.x);
                let mut points = arc_points(a, r * s, angle + PI / 2.0, angle + 1.5 * PI);
                points.extend(arc_points(b, r * s, angle - PI / 2.0, angle + PI / 2.0));
                points.push(points[0]);
                painter.add(Shape::line(points, stroke));
            };
            capsule((6.0, 18.0), (10.0, 14.0), 3.4);
            capsule((14.0, 10.0), (18.0, 6.0), 3.4);
            line(&[(9.5, 14.5), (14.5, 9.5)]);
        }
        Icon::Bookmark => {
            line(&[(7.0, 20.0), (7.0, 5.0), (17.0, 5.0), (17.0, 20.0), (12.0, 15.5), (7.0, 20.0)]);
        }
        Icon::Quote => {
            line(&[(5.0, 5.0), (5.0, 19.0)]);
            line(&[(9.5, 7.0), (19.5, 7.0)]);
            line(&[(9.5, 12.0), (19.5, 12.0)]);
            line(&[(9.5, 17.0), (15.5, 17.0)]);
        }
        Icon::Bullets => {
            for y in [6.0, 12.0, 18.0] {
                painter.circle_filled(at(5.0, y), 1.5 * s, color);
                line(&[(9.5, y), (20.0, y)]);
            }
        }
        Icon::Numbers => {
            for (y, n) in [(6.0, "1"), (12.0, "2"), (18.0, "3")] {
                painter.text(at(5.0, y), eframe::egui::Align2::CENTER_CENTER, n, eframe::egui::FontId::proportional(7.0 * s), color);
                line(&[(9.5, y), (20.0, y)]);
            }
        }
        Icon::Compose => {
            line(&[(11.0, 4.5), (5.5, 4.5), (4.5, 5.5), (4.5, 18.5), (5.5, 19.5), (18.5, 19.5), (19.5, 18.5), (19.5, 13.0)]);
            line(&[(17.5, 3.5), (20.5, 6.5), (12.5, 14.5), (9.0, 15.0), (9.5, 11.5), (17.5, 3.5)]);
        }
        Icon::File => {
            line(&[(14.0, 3.0), (6.0, 3.0), (6.0, 21.0), (19.0, 21.0), (19.0, 8.0), (14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]);
        }
        Icon::Smile => {
            circle(12.0, 12.0, 9.0);
            arc(12.0, 12.0, 5.0, 0.2 * PI, 0.8 * PI);
            painter.circle_filled(at(9.0, 9.5), 1.1 * s, color);
            painter.circle_filled(at(15.0, 9.5), 1.1 * s, color);
        }
    }
}

fn arc_points(center: Pos2, r: f32, from: f32, to: f32) -> Vec<Pos2> {
    let steps = 24;
    (0..=steps)
        .map(|i| {
            let a = from + (to - from) * i as f32 / steps as f32;
            pos2(center.x + r * a.cos(), center.y + r * a.sin())
        })
        .collect()
}
