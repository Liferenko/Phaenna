//! Minimalist, Consumer-Friendly Scrollable Shortcut Guide (`?`) & Non-Blocking Toast.

use crate::state::{
    active_modal_rect, centered_rect, help_modal_rect, ActiveOverlay, AppState, HelpCategory,
    HelpHit,
};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};

struct ShortcutSection {
    category: HelpCategory,
    heading: &'static str,
    entries: &'static [(&'static str, &'static str)],
}

const SHORTCUT_SECTIONS: &[ShortcutSection] = &[
    ShortcutSection {
        category: HelpCategory::Browsing,
        heading: "BROWSING & FEEDS",
        entries: &[
            ("Arrows / h j k l", "Move around video grids, playlists, and menus"),
            ("Enter / Space", "Open video details (Enter) or play the video right away (Space)"),
            ("1 - 7 / Tab", "Switch top tabs (Continue Watching, Home, Shorts, Subscriptions, History, Watch Later, Music)"),
            ("PgDn / PgUp", "Scroll down a full page and automatically load more videos"),
            ("g / G", "Jump straight to the top (g) or bottom (G) of the current feed"),
            ("f", "Open Filter & Sort options (All, Longform, Shorts, newest, most viewed)"),
            ("S", "Switch Shorts between Algorithm Suggested and Subscribed channels"),
            ("r", "Refresh your feeds to check for newly uploaded videos"),
            ("a / w / D", "Add to Continue Watching (a), toggle Watch Later (w), or Download offline (D)"),
            ("v / x / X", "Toggle Queue Deck vs Grid (v), remove item (x), or clear finished items (X)"),
        ],
    },
    ShortcutSection {
        category: HelpCategory::Playback,
        heading: "VIDEO PLAYBACK & STUDIO (p)",
        entries: &[
            ("p", "Open Playback Studio to adjust quality, 4K shaders, speed, audio, and captions"),
            ("Space / k", "Play or pause video playback"),
            ("j / l", "Skip backward 10 seconds (j) or forward 10 seconds (l)"),
            ("Left / Right", "Step backward or forward 5 seconds inside the video player"),
            ("- / +", "Lower or raise playback volume in 5% steps"),
            ("d", "Switch between the creator's original voice and an AI-dubbed audio track"),
            ("c", "Toggle video subtitles / captions on or off"),
            ("f / Esc", "Toggle fullscreen video playback"),
            ("p / P (in mpv)", "Float video in Picture-in-Picture (p) or cycle corner & size (P)"),
            ("i / I (in mpv)", "Show the video info overlay for 6 seconds (i) or pin it live (I)"),
        ],
    },
    ShortcutSection {
        category: HelpCategory::Music,
        heading: "YOUTUBE MUSIC (Tab 7)",
        entries: &[
            ("Click / Double-Click", "Single-click previews a song or album; double-click (or Enter) plays or opens it"),
            ("Space", "Play or pause the current track"),
            ("< / >", "Jump to the previous or next song in your music queue"),
            ("K", "Send the selected song straight into your Karaoke playlist"),
            ("e", "Open the 10-Band Audio Equalizer with 18 curated sound profiles"),
            ("s / ,", "Open Music Settings (audio quality, loudness, stereo mode)"),
            ("d", "Show or hide the right-side Up Next & Synced Lyrics drawer"),
            ("/", "Search YouTube Music for songs, albums, artists, and playlists"),
        ],
    },
    ShortcutSection {
        category: HelpCategory::Karaoke,
        heading: "KARAOKE STAGE",
        entries: &[
            ("Enter / Click", "Start singing any song in your Karaoke queue immediately"),
            ("z", "Change lyric size between Normal (1x), Large (2x), and Jumbo (3x)"),
            ("w / W", "Slow down (w) or speed up (W) the green word-coloring sweep (saved per song)"),
            ("[ / ]", "Nudge lyric timing earlier ([) or later (]) if lyrics feel slightly off-beat"),
            ("v", "Cycle vocal reduction mode (Original, Reduced Vocals, Instrumental)"),
            ("F / f", "Toggle Fullscreen Karaoke Stage for maximum lyric space"),
            ("Tab", "Show or hide the floating song queue while in Fullscreen"),
            ("Left / Right", "Highlight the 4 stage controls with brackets and press Enter to adjust"),
            ("/ / d", "Search and add a song to Karaoke (/) or remove the selected song (d)"),
        ],
    },
    ShortcutSection {
        category: HelpCategory::Detail,
        heading: "VIDEO DETAILS & COMMENTS",
        entries: &[
            ("Tab / Shift+Tab", "Switch focus between Video Info, Chapters, and Comments"),
            ("u / v", "Like (u) or Dislike (v) the current video"),
            ("c", "Open the creator's full Channel page"),
            ("Enter / h / l", "Expand or collapse a comment thread and jump between replies"),
            ("m / r", "Write a new comment (m) or reply directly to the selected comment (r)"),
            ("t / T / g", "Translate a comment (t), an entire thread (T), or pick target language (g)"),
        ],
    },
    ShortcutSection {
        category: HelpCategory::Tools,
        heading: "SEARCH, PULSE, SYSTEM & MOUSE",
        entries: &[
            ("/", "Open Search Studio (paste any YouTube link or search with live suggestions)"),
            ("A", "Open Phaenna Pulse (your watch stats, time saved, top creators & unfinished videos)"),
            ("c", "Open the 7-Day Upload Radar calendar for your subscribed channels"),
            ("s / ,", "Open the Settings & Command Hub"),
            ("L / T / U", "Manage Google Sign-In (L), switch color theme (T), or check for updates (U)"),
            ("m / C", "Open the Mobile Phone QR Remote (m) or Cast to a Smart TV (C)"),
            ("Left-Click", "Click any tab, button, video card, progress bar, or queue item"),
            ("Right-Click", "Close the open popup or step back to the previous screen"),
            ("Mouse Wheel", "Scroll smoothly through feeds, playlists, comments, and this guide"),
        ],
    },
];

enum GuideRow {
    Heading(&'static str),
    Entry(&'static str, &'static str),
    Spacer,
}

fn build_guide_rows(category: HelpCategory) -> Vec<GuideRow> {
    let mut rows = Vec::new();
    for sec in SHORTCUT_SECTIONS {
        if category != HelpCategory::All && sec.category != category {
            continue;
        }
        if !rows.is_empty() {
            rows.push(GuideRow::Spacer);
        }
        rows.push(GuideRow::Heading(sec.heading));
        for &(k, desc) in sec.entries {
            rows.push(GuideRow::Entry(k, desc));
        }
    }
    rows
}

fn wrap_description(text: &str, max_w: usize) -> Vec<String> {
    let w = max_w.max(16);
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let wlen = word.chars().count();
        let clen = cur.chars().count();
        if cur.is_empty() {
            cur.push_str(word);
        } else if clen + 1 + wlen <= w {
            cur.push(' ');
            cur.push_str(word);
        } else {
            out.push(cur);
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

pub fn render_help_modal(frame: &mut Frame, state: &mut AppState) {
    state.help_hitboxes.clear();
    let theme = state.base_theme();
    let area = active_modal_rect(frame.area(), ActiveOverlay::Help)
        .unwrap_or_else(|| help_modal_rect(frame.area()));
    frame.render_widget(Clear, area);

    let inner_w_est = area.width.saturating_sub(4) as usize;
    let key_col_w: usize = if inner_w_est >= 84 { 21 } else { 17 };
    let desc_col_w = inner_w_est.saturating_sub(key_col_w + 6).max(20);

    // Pre-build rendered lines so we know exact total height for clean scrollbar + header counter
    let raw_rows = build_guide_rows(state.help_category);
    let mut rendered_lines: Vec<Line<'static>> = Vec::new();
    for row in raw_rows {
        match row {
            GuideRow::Spacer => rendered_lines.push(Line::raw("")),
            GuideRow::Heading(h) => {
                rendered_lines.push(Line::from(Span::styled(
                    format!(" {h}"),
                    Style::default()
                        .fg(theme.secondary)
                        .add_modifier(Modifier::BOLD),
                )));
            }
            GuideRow::Entry(k, desc) => {
                let wrapped = wrap_description(desc, desc_col_w);
                for (wi, seg) in wrapped.into_iter().enumerate() {
                    let key_txt = if wi == 0 {
                        format!("  {k:<w$} ", w = key_col_w)
                    } else {
                        format!("  {:<w$} ", "", w = key_col_w)
                    };
                    rendered_lines.push(Line::from(vec![
                        Span::styled(
                            key_txt,
                            Style::default()
                                .fg(theme.accent)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Span::styled("│ ", Style::default().fg(theme.divider)),
                        Span::styled(seg, Style::default().fg(theme.text)),
                    ]));
                }
            }
        }
    }

    let list_h = area.height.saturating_sub(7) as usize;
    let total_lines = rendered_lines.len();
    let max_scroll = total_lines.saturating_sub(list_h.max(1));
    state.help_max_scroll = max_scroll;
    state.help_scroll = state.help_scroll.min(max_scroll);

    let title_right = if total_lines > list_h.max(1) {
        let start = state.help_scroll + 1;
        let end = (state.help_scroll + list_h).min(total_lines);
        format!(" {start}-{end} of {total_lines} · Scroll ↑/↓ ")
    } else {
        format!(" {total_lines} shortcuts ")
    };

    let outer = Block::default()
        .title(Line::from(vec![
            Span::styled(
                " ◈ PHAENNA SHORTCUT GUIDE ",
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("·", Style::default().fg(theme.divider)),
            Span::styled(title_right, Style::default().fg(theme.text_dim)),
        ]))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary));

    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    if inner.width < 34 || inner.height < 10 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .horizontal_margin(1)
        .constraints([
            Constraint::Length(1), // 0: Category Filter Tabs
            Constraint::Length(1), // 1: Thin horizontal divider
            Constraint::Min(4),    // 2: Scrollable Shortcut List + Scrollbar
            Constraint::Length(1), // 3: Thin horizontal divider
            Constraint::Length(1), // 4: Quick Open bar
        ])
        .split(inner);

    // 0. Category Filter Tabs (clickable, transparent Ink & Frame with `[ ... ]` on active)
    let mut tab_spans: Vec<Span> = Vec::new();
    let mut tx = chunks[0].x;
    let max_tx = chunks[0].x + chunks[0].width;
    for cat in HelpCategory::ALL {
        let active = state.help_category == cat;
        let label = if active {
            format!("[ {} ]", cat.label())
        } else {
            format!("  {}  ", cat.label())
        };
        let w = label.chars().count() as u16;
        if tx + w > max_tx {
            break;
        }
        state
            .help_hitboxes
            .push((Rect::new(tx, chunks[0].y, w, 1), HelpHit::SelectCategory(cat)));
        tab_spans.push(Span::styled(
            label,
            if active {
                Style::default()
                    .fg(theme.primary)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.text_dim)
            },
        ));
        tx += w;
        if tx + 1 <= max_tx {
            tab_spans.push(Span::raw(" "));
            tx += 1;
        }
    }
    frame.render_widget(Paragraph::new(Line::from(tab_spans)), chunks[0]);

    // 1. Divider
    let div_str = "─".repeat(chunks[1].width as usize);
    frame.render_widget(
        Paragraph::new(Span::styled(div_str.clone(), Style::default().fg(theme.divider))),
        chunks[1],
    );

    // 2. Scrollable Shortcut List + right-edge Scrollbar
    let list_area = chunks[2];
    let has_sb = total_lines > list_area.height as usize && list_area.width >= 20;
    let text_area = Rect::new(
        list_area.x,
        list_area.y,
        list_area.width.saturating_sub(if has_sb { 2 } else { 0 }),
        list_area.height,
    );
    let visible: Vec<Line> = rendered_lines
        .into_iter()
        .skip(state.help_scroll)
        .take(list_area.height as usize)
        .collect();
    frame.render_widget(Paragraph::new(visible), text_area);

    if has_sb && list_area.height >= 2 {
        let sb_x = list_area.x + list_area.width - 1;
        let sb_h = list_area.height as usize;
        let thumb_h = ((sb_h * sb_h) / total_lines.max(1)).clamp(1, sb_h);
        let max_top = sb_h.saturating_sub(thumb_h);
        let thumb_top = if max_scroll > 0 {
            (state.help_scroll * max_top) / max_scroll
        } else {
            0
        };
        let mut sb_lines = Vec::with_capacity(sb_h);
        for row in 0..sb_h {
            if row >= thumb_top && row < thumb_top + thumb_h {
                sb_lines.push(Line::from(Span::styled("█", Style::default().fg(theme.primary))));
            } else {
                sb_lines.push(Line::from(Span::styled("│", Style::default().fg(theme.divider))));
            }
        }
        frame.render_widget(
            Paragraph::new(sb_lines),
            Rect::new(sb_x, list_area.y, 1, list_area.height),
        );
    }

    // 3. Divider
    frame.render_widget(
        Paragraph::new(Span::styled(div_str, Style::default().fg(theme.divider))),
        chunks[3],
    );

    // 4. Clean Clickable Quick Open Bar
    let footer_actions = [
        ("Settings (s)", HelpHit::OpenSettings, theme.primary),
        ("Search (/)", HelpHit::OpenSearch, theme.primary),
        ("Studio (p)", HelpHit::OpenStudio, theme.primary),
        ("Pulse (A)", HelpHit::OpenAnalytics, theme.secondary),
        ("Radar (c)", HelpHit::OpenCalendar, theme.secondary),
        ("Account (L)", HelpHit::OpenLogin, theme.accent),
        ("Theme (T)", HelpHit::CycleTheme, theme.accent),
        ("Close (Esc)", HelpHit::Close, theme.text_dim),
    ];
    let mut f_spans = vec![Span::styled(" Quick Open:  ", Style::default().fg(theme.text_dim))];
    let mut fx = chunks[4].x + 14;
    let max_fx = chunks[4].x + chunks[4].width;
    for (lbl, hit, col) in footer_actions {
        let w = lbl.chars().count() as u16;
        if fx + w > max_fx {
            break;
        }
        state
            .help_hitboxes
            .push((Rect::new(fx, chunks[4].y, w, 1), hit));
        f_spans.push(Span::styled(
            lbl,
            Style::default().fg(col).add_modifier(Modifier::BOLD),
        ));
        fx += w;
        if fx + 3 <= max_fx {
            f_spans.push(Span::raw("   "));
            fx += 3;
        }
    }
    frame.render_widget(Paragraph::new(Line::from(f_spans)), chunks[4]);
}

pub fn render_toast(frame: &mut Frame, msg: &str, state: &AppState) {
    let theme = state.base_theme();
    let area = frame.area();
    let max_w = area.width.saturating_sub(4).max(20);
    let toast_w = (msg.chars().count() as u16 + 6).clamp(28, max_w.min(64));
    let toast_h = 3;
    let rect = Rect {
        x: area.width.saturating_sub(toast_w + 2),
        y: area.height.saturating_sub(toast_h + 1),
        width: toast_w,
        height: toast_h,
    };
    frame.render_widget(Clear, rect);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary));
    let p = Paragraph::new(msg)
        .alignment(Alignment::Center)
        .block(block)
        .style(Style::default().fg(theme.text).add_modifier(Modifier::BOLD));
    frame.render_widget(p, rect);
}

fn confirm_quit_rows(modal_area: Rect) -> [Rect; 3] {
    let inner = Rect::new(
        modal_area.x.saturating_add(1),
        modal_area.y.saturating_add(1),
        modal_area.width.saturating_sub(2),
        modal_area.height.saturating_sub(2),
    );
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Min(2),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(inner);
    [chunks[0], chunks[1], chunks[2]]
}

/// Deterministic hit-test rectangles `(exit_btn, cancel_btn)` for the quit confirmation modal.
pub fn confirm_quit_button_rects(frame_area: Rect) -> (Rect, Rect) {
    let modal = active_modal_rect(frame_area, ActiveOverlay::ConfirmQuit)
        .unwrap_or_else(|| centered_rect(50, 30, frame_area));
    let [_, btn_row, _] = confirm_quit_rows(modal);
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(8),
            Constraint::Percentage(39),
            Constraint::Percentage(6),
            Constraint::Percentage(39),
            Constraint::Percentage(8),
        ])
        .split(btn_row);
    (cols[1], cols[3])
}

pub fn render_confirm_quit_modal(frame: &mut Frame, state: &AppState) {
    let theme = state.base_theme();
    let area = active_modal_rect(frame.area(), ActiveOverlay::ConfirmQuit)
        .unwrap_or_else(|| centered_rect(50, 30, frame.area()));
    frame.render_widget(Clear, area);

    let outer = Block::default()
        .title(Span::styled(
            " CONFIRM EXIT ",
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary));
    frame.render_widget(outer, area);

    let [msg_row, _, hint_row] = confirm_quit_rows(area);
    let (exit_rect, cancel_rect) = confirm_quit_button_rects(frame.area());

    let prompt = Paragraph::new(vec![
        Line::from(Span::styled(
            "Do you want to exit Phaenna?",
            Style::default()
                .fg(theme.text)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "Press Enter on your selection, [y] to exit, or [n / Esc] to cancel.",
            Style::default().fg(theme.text_dim),
        )),
    ])
    .alignment(Alignment::Center)
    .wrap(Wrap { trim: true });
    frame.render_widget(prompt, msg_row);

    let exit_active = state.quit_confirm_yes;
    let exit_color = Color::Rgb(239, 68, 68);
    let exit_style = if exit_active {
        Style::default()
            .fg(exit_color)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(exit_color).add_modifier(Modifier::BOLD)
    };
    let exit_btn = Paragraph::new("Exit Phaenna (y)")
        .alignment(Alignment::Center)
        .style(exit_style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(if exit_active {
                    exit_color
                } else {
                    theme.border_idle
                })),
        );
    frame.render_widget(exit_btn, exit_rect);

    let cancel_active = !state.quit_confirm_yes;
    let cancel_style = if cancel_active {
        Style::default()
            .fg(theme.primary)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text)
    };
    let cancel_btn = Paragraph::new("Cancel (n)")
        .alignment(Alignment::Center)
        .style(cancel_style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(if cancel_active {
                    theme.primary
                } else {
                    theme.border_idle
                })),
        );
    frame.render_widget(cancel_btn, cancel_rect);

    frame.render_widget(
        Paragraph::new("[Left/Right] Select · [y] Exit · [n / Esc / q] Cancel")
            .alignment(Alignment::Center)
            .style(Style::default().fg(theme.text_dim)),
        hint_row,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn test_help_and_toast_render() {
        let mut st = AppState::new(Config::default());
        let backend = TestBackend::new(110, 34);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| {
            render_help_modal(f, &mut st);
            render_toast(f, "Loaded 24 videos from SQLite WAL", &st);
        })
        .unwrap();
    }

    #[test]
    fn test_help_modal_zero_dead_space_no_word_concat_and_hitboxes() {
        let mut st = AppState::new(Config::default());
        st.overlay = ActiveOverlay::Help;
        let full_area = Rect::new(0, 0, 170, 48);
        let modal = help_modal_rect(full_area);
        assert_eq!(modal.width, 126);
        assert_eq!(modal.height, 36);
        assert_eq!(active_modal_rect(full_area, ActiveOverlay::Help), Some(modal));

        let backend = TestBackend::new(170, 48);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| render_help_modal(f, &mut st)).unwrap();

        let buf = term.backend().buffer();
        let mut rows_text = Vec::new();
        for y in modal.y..modal.y + modal.height {
            let line: String = (modal.x..modal.x + modal.width)
                .map(|x| buf.cell((x, y)).map(|c| c.symbol()).unwrap_or(" "))
                .collect();
            rows_text.push(line);
        }
        // Strictly transparent Ink & Frame across entire Shortcut Guide
        for cell in buf.content() {
            assert_eq!(cell.bg, Color::Reset, "unexpected solid bg {:?} on '{}'", cell.bg, cell.symbol());
        }

        let joined = rows_text.join("\n");
        assert!(joined.contains("PHAENNA SHORTCUT GUIDE"));
        assert!(joined.contains("BROWSING & FEEDS"));
        assert!(st.help_max_scroll > 0, "All-category guide should be scrollable");
        assert!(st.help_hitboxes.iter().any(|(_, h)| *h == HelpHit::SelectCategory(HelpCategory::Karaoke)));
        assert!(st.help_hitboxes.iter().any(|(_, h)| *h == HelpHit::OpenSettings));

        // Filter to Karaoke category and verify plain-English Karaoke entries render cleanly
        st.help_category = HelpCategory::Karaoke;
        st.help_scroll = 0;
        term.draw(|f| render_help_modal(f, &mut st)).unwrap();
        let k_text: String = term
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(k_text.contains("KARAOKE STAGE"));
        assert!(k_text.contains("Normal (1x), Large (2x), and Jumbo (3x)"));

        // Verify compact terminal fallback fits cleanly without panicking
        st.help_category = HelpCategory::All;
        let compact_backend = TestBackend::new(96, 25);
        let mut compact_term = Terminal::new(compact_backend).unwrap();
        compact_term.draw(|f| render_help_modal(f, &mut st)).unwrap();
    }

    #[test]
    fn test_confirm_quit_modal_renders_and_exposes_buttons() {
        let mut st = AppState::new(Config::default());
        st.overlay = ActiveOverlay::ConfirmQuit;
        let area = Rect::new(0, 0, 120, 40);
        let (exit_r, cancel_r) = confirm_quit_button_rects(area);
        assert!(exit_r.width > 10 && cancel_r.width > 10);
        assert!(exit_r.x + exit_r.width < cancel_r.x);

        let backend = TestBackend::new(120, 40);
        let mut term = Terminal::new(backend).unwrap();
        term.draw(|f| render_confirm_quit_modal(f, &st)).unwrap();

        let text: String = term
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect::<Vec<_>>()
            .join("");
        assert!(text.contains("Do you want to exit Phaenna?"));
        assert!(text.contains("Exit Phaenna (y)"));
        assert!(text.contains("Cancel (n)"));
    }
}
