//! Page 5 — `[5] Ad-Block & Subs`: Consumer-first Subtitles & Style Studio (45%)
//! and intuitive Ad & Sponsor Skipper (55%).

use crate::api::sponsorblock::category_label;
use crate::api::subtitles::{filter_subtitle_languages, subtitle_language_name};
use crate::config::{SponsorBlockMode, SponsorCategoryPolicy};
use crate::services::substyler::SubtitlePreset;
use crate::state::{AppState, PlayOptionsHit};
use crate::ui::studio::widgets::{
    format_hms, push_line_hit, push_pane_hit, render_inline_pills, section_block, sponsor_color,
    sponsor_timeline_with_chapters_spans, truncate_words,
};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_captions_page(frame: &mut Frame, area: Rect, state: &mut AppState) {
    if area.width < 34 || area.height < 12 {
        return;
    }
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(area);

    render_subtitles_pane(frame, cols[0], state);
    render_adblock_pane(frame, cols[1], state);

    if state.studio.sub_lang_dropdown_open {
        render_sub_lang_dropdown(frame, cols[0], state);
    }
}

fn parse_hex_color(hex: &str, fallback: Color) -> Color {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return Color::Rgb(r, g, b);
        }
    }
    fallback
}

fn pill_style(active: bool, accent: Color, idle_fg: Color) -> Style {
    if active {
        Style::default()
            .fg(accent)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(idle_fg)
    }
}

fn render_subtitles_pane(frame: &mut Frame, area: Rect, state: &mut AppState) {
    let theme = *state.base_theme();
    let focused = state.studio.pane_focus == 0;
    let blk = section_block(" Subtitles ", focused, &theme);
    let inner = blk.inner(area);
    frame.render_widget(blk, area);
    if inner.width < 22 || inner.height < 10 {
        return;
    }

    let live = state.has_live_ipc();
    let sub_on = if live {
        state.live_playback.sub_visible
    } else {
        state.config.subtitles_enabled
    };
    let sub_delay_ms = state.live_playback.sub_delay_ms;
    let def_lang = state.config.default_sub_lang.clone();
    let st_cfg = state.config.subtitle_style.clone();
    let sub_tracks = state.live_playback.sub_tracks.clone();
    let active_sid = state.live_playback.active_sid;
    let sub_scroll = state.studio.sub_track_scroll;

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // 0: Subtitles ON / OFF
            Constraint::Length(1), // 1: Language picker
            Constraint::Length(1), // 2: Spacer
            Constraint::Length(1), // 3: Look & Style header
            Constraint::Length(1), // 4: 1-click Style presets
            Constraint::Length(1), // 5: Text Size [-] Medium [+]
            Constraint::Length(1), // 6: Timing nudge
            Constraint::Length(1), // 7: Spacer
            Constraint::Length(5), // 8: Live Subtitle Preview box
            Constraint::Length(1), // 9: Available Tracks + [Reload]
            Constraint::Min(2),    // 10: Track list
        ])
        .split(inner);

    let hits = &mut state.live_playback.play_hitboxes;
    let green = Color::Rgb(52, 211, 153);

    // 0: Subtitles ON / OFF
    let toggle_pills = vec![
        (
            if sub_on { "[ ON ]".to_string() } else { "  ON  ".to_string() },
            pill_style(sub_on, green, theme.text_dim),
            PlayOptionsHit::ToggleSubtitles,
        ),
        (
            if !sub_on { "[ OFF ]".to_string() } else { "  OFF  ".to_string() },
            pill_style(!sub_on, Color::Rgb(248, 113, 113), theme.text_dim),
            PlayOptionsHit::ToggleSubtitles,
        ),
    ];
    render_inline_pills(
        frame,
        rows[0],
        Some((" Subtitles: ", Style::default().fg(theme.text).add_modifier(Modifier::BOLD))),
        &toggle_pills,
        hits,
    );

    // 1: Searchable Language Dropdown Trigger
    let lang_display = subtitle_language_name(&def_lang);
    let lang_code_up = crate::api::translate::normalize_target_lang(&def_lang).to_uppercase();
    let dropdown_open = state.studio.sub_lang_dropdown_open;
    let loading_lang = state.live_playback.sub_loading_lang.clone();
    let trigger_lbl = if let Some(ref loading) = loading_lang {
        format!("[ Loading {loading}... ]")
    } else {
        let arrow = if dropdown_open { "▴" } else { "▾" };
        format!("[ {lang_display} ({lang_code_up}) {arrow} ]")
    };
    let trigger_style = if loading_lang.is_some() {
        Style::default()
            .fg(Color::Rgb(251, 191, 36))
            .add_modifier(Modifier::BOLD)
    } else {
        pill_style(true, theme.accent, theme.text_dim)
    };
    render_inline_pills(
        frame,
        rows[1],
        Some((" Language:  ", Style::default().fg(theme.text_dim))),
        &[(trigger_lbl, trigger_style, PlayOptionsHit::ToggleSubLangDropdown)],
        hits,
    );

    // 3: Style Presets Header
    frame.render_widget(
        Paragraph::new(Span::styled(
            " Look & Style (1-Click Presets)",
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )),
        rows[3],
    );

    // 4: Preset pills
    let presets = [
        SubtitlePreset::StudioMinimal,
        SubtitlePreset::NetflixClean,
        SubtitlePreset::CinemaGold,
        SubtitlePreset::OledPlate,
    ];
    let preset_pills = presets
        .iter()
        .map(|p| {
            let active = *p == st_cfg.preset;
            (
                if active {
                    format!("[{}]", p.label())
                } else {
                    format!(" {} ", p.label())
                },
                pill_style(active, theme.primary, theme.text_dim),
                PlayOptionsHit::SelectSubPreset(*p),
            )
        })
        .collect::<Vec<_>>();
    render_inline_pills(frame, rows[4], Some((" ", Style::default())), &preset_pills, hits);

    // 5: Text Size
    let size_label = match st_cfg.font_size {
        0..=38 => "Small",
        39..=52 => "Medium",
        53..=66 => "Large",
        _ => "Extra Large",
    };
    let size_prefix = format!(" Text Size: {size_label} ({}) ", st_cfg.font_size);
    render_inline_pills(
        frame,
        rows[5],
        Some((&size_prefix, Style::default().fg(theme.text))),
        &[
            ("[-]".to_string(), Style::default().fg(theme.secondary).add_modifier(Modifier::BOLD), PlayOptionsHit::SubFontSizeDelta(-4)),
            ("[+]".to_string(), Style::default().fg(theme.secondary).add_modifier(Modifier::BOLD), PlayOptionsHit::SubFontSizeDelta(4)),
        ],
        hits,
    );

    // 6: Timing Nudge
    let timing_sec = (sub_delay_ms as f64) / 1000.0;
    let timing_prefix = format!(" Timing:    {:+.1}s ", timing_sec);
    render_inline_pills(
        frame,
        rows[6],
        Some((&timing_prefix, Style::default().fg(theme.text))),
        &[
            ("[-0.5s]".to_string(), Style::default().fg(theme.secondary), PlayOptionsHit::SubDelayDelta(-500)),
            ("[0.0s]".to_string(), pill_style(sub_delay_ms == 0, theme.primary, theme.text_dim), PlayOptionsHit::SetSubDelay(0)),
            ("[+0.5s]".to_string(), Style::default().fg(theme.secondary), PlayOptionsHit::SubDelayDelta(500)),
        ],
        hits,
    );

    // 8: Clean Live Preview Box
    let preview_blk = Block::default()
        .title(Span::styled(
            " Live Preview ",
            Style::default().fg(theme.text_dim),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border_idle));
    let prev_inner = preview_blk.inner(rows[8]);
    frame.render_widget(preview_blk, rows[8]);
    let fg_col = parse_hex_color(&st_cfg.primary_color, Color::White);
    let sample = if sub_on {
        "\"This is how your subtitles will look.\""
    } else {
        "(Subtitles are currently turned off)"
    };
    let prev_style = if sub_on {
        Style::default().fg(fg_col).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_dim)
    };
    let mut prev_lines = Vec::new();
    if prev_inner.height >= 3 {
        prev_lines.push(Line::from(""));
    }
    prev_lines.push(Line::from(Span::styled(sample, prev_style)));
    frame.render_widget(
        Paragraph::new(prev_lines).alignment(Alignment::Center),
        prev_inner,
    );

    // 9 & 10: Subtitle Tracks
    let hdr_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(14), Constraint::Length(12)])
        .split(rows[9]);
    frame.render_widget(
        Paragraph::new(Span::styled(
            if sub_tracks.is_empty() {
                " Tracks (loads when video plays)".to_string()
            } else {
                format!(" Available Tracks ({})", sub_tracks.len())
            },
            Style::default().fg(theme.text_dim),
        )),
        hdr_cols[0],
    );
    render_inline_pills(
        frame,
        hdr_cols[1],
        None,
        &[(
            "[Reload]".to_string(),
            Style::default().fg(theme.secondary),
            PlayOptionsHit::ReloadSubtitles,
        )],
        hits,
    );

    let tr_area = rows[10];
    let mut tr_lines = Vec::new();
    if sub_tracks.is_empty() {
        tr_lines.push(Line::from(Span::styled(
            format!("   Default language: {}", def_lang.to_uppercase()),
            Style::default().fg(theme.text_dim),
        )));
    } else {
        let cap = tr_area.height as usize;
        let scroll = sub_scroll.min(sub_tracks.len().saturating_sub(cap));
        for tr in sub_tracks.iter().skip(scroll).take(cap) {
            let active = active_sid == Some(tr.id) || tr.selected;
            let row = tr_lines.len() as u16;
            let max_w = tr_area.width.saturating_sub(5) as usize;
            let lbl = truncate_words(&tr.display_label(), max_w);
            tr_lines.push(Line::from(Span::styled(
                format!(" {} {lbl}", if active { "●" } else { " " }),
                if active {
                    Style::default().fg(green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.text)
                },
            )));
            push_line_hit(hits, tr_area, row, PlayOptionsHit::SelectSubTrack(tr.id));
        }
    }
    frame.render_widget(Paragraph::new(tr_lines), tr_area);
    push_pane_hit(hits, area, 0);
}

fn render_adblock_pane(frame: &mut Frame, area: Rect, state: &mut AppState) {
    let theme = *state.base_theme();
    let focused = state.studio.pane_focus == 1;
    let blk = section_block(" Ad & Sponsor Skipper ", focused, &theme);
    let inner = blk.inner(area);
    frame.render_widget(blk, area);
    if inner.width < 24 || inner.height < 10 {
        return;
    }

    let sb_mode = state.config.sponsorblock_mode;
    let shield_on = sb_mode != SponsorBlockMode::Off;
    let policies = state.config.sponsor_rules.clone();
    let segments = state.detail_sponsor_segments.clone();
    let skips_session = state.sponsor_skips_session;
    let total_dur = state.active_playback_dur.max(
        state
            .active_selected_video()
            .and_then(|v| v.duration)
            .unwrap_or(0) as f64,
    );
    let pos = state.active_playback_pos;
    let chapter_starts: Vec<f64> = state
        .active_selected_video()
        .map(|v| v.effective_chapters().into_iter().map(|c| c.start_time).collect())
        .unwrap_or_default();
    let chan_name = state
        .active_selected_video()
        .map(|v| v.display_uploader().to_string())
        .unwrap_or_else(|| "This Channel".to_string());
    let chan_whitelisted = state
        .active_selected_video()
        .and_then(|v| v.channel_id)
        .is_some_and(|cid| state.config.sponsorblock_whitelist.iter().any(|w| w == &cid));

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // 0: Auto-Skip Shield ON / OFF
            Constraint::Length(1), // 1: Friendly session stats line
            Constraint::Length(1), // 2: Spacer
            Constraint::Length(1), // 3: "What to Skip Automatically:"
            Constraint::Length(7), // 4: 6 clean toggle rows
            Constraint::Length(1), // 5: Spacer
            Constraint::Length(1), // 6: "Video Timeline (This Video)"
            Constraint::Length(1), // 7: Color-coded visual timeline
            Constraint::Min(2),    // 8: Detected segments summary
            Constraint::Length(1), // 9: Action buttons
        ])
        .split(inner);

    let hits = &mut state.live_playback.play_hitboxes;
    let green = Color::Rgb(52, 211, 153);
    let amber = Color::Rgb(251, 191, 36);

    // 0: Auto-Skip Shield ON / OFF
    let shield_pills = vec![
        (
            if shield_on { "[ ON ]".to_string() } else { "  ON  ".to_string() },
            pill_style(shield_on, green, theme.text_dim),
            PlayOptionsHit::SelectSponsorBlock(SponsorBlockMode::AutoSkipAll),
        ),
        (
            if !shield_on { "[ OFF ]".to_string() } else { "  OFF  ".to_string() },
            pill_style(!shield_on, Color::Rgb(248, 113, 113), theme.text_dim),
            PlayOptionsHit::SelectSponsorBlock(SponsorBlockMode::Off),
        ),
    ];
    render_inline_pills(
        frame,
        rows[0],
        Some((" Auto-Skip Shield: ", Style::default().fg(theme.text).add_modifier(Modifier::BOLD))),
        &shield_pills,
        hits,
    );

    // 1: Friendly summary line
    let summary_txt = if !shield_on {
        " Shield is off — sponsors and intros will play normally.".to_string()
    } else if skips_session > 0 {
        format!(" Active · Automatically skipped {skips_session} segment(s) this session.")
    } else {
        " Active · Ready to skip sponsors, intros, and promos automatically.".to_string()
    };
    frame.render_widget(
        Paragraph::new(Span::styled(
            truncate_words(&summary_txt, rows[1].width as usize),
            Style::default().fg(if shield_on { green } else { theme.text_dim }),
        )),
        rows[1],
    );

    // 3: Category Header
    frame.render_widget(
        Paragraph::new(Span::styled(
            " What to Skip Automatically (click any row to toggle):",
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        )),
        rows[3],
    );

    // 4: 6 clean consumer-friendly toggle rows
    let cats: [(&str, &str, &str); 6] = [
        ("sponsor", "Paid Sponsors", "In-video brand ads & shoutouts"),
        ("intro", "Intros & Fillers", "Long title cards & pauses"),
        ("selfpromo", "Self-Promotion", "Merch, Patreon & channel plugs"),
        ("outro", "End Cards & Outros", "Credits & end-screen banners"),
        ("interaction", "Like & Subscribe", "Mid-video subscribe reminders"),
        ("music_offtopic", "Non-Music Parts", "Talking in music videos"),
    ];
    let cat_area = rows[4];
    for (idx, (key, title, desc)) in cats.iter().enumerate() {
        let r_y = idx as u16;
        if r_y >= cat_area.height {
            break;
        }
        let pol = policies.policy_for(key);
        let (check, status_lbl, status_col) = match pol {
            SponsorCategoryPolicy::AutoSkip => ("[x]", "Auto-Skip", green),
            SponsorCategoryPolicy::NotifyOnly => ("[~]", "Notify", amber),
            SponsorCategoryPolicy::Ignore => ("[ ]", "Off", theme.text_dim),
        };
        let row_rect = Rect::new(cat_area.x, cat_area.y + r_y, cat_area.width, 1);
        let mut spans = vec![
            Span::styled(
                format!(" {check} "),
                Style::default().fg(status_col).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{title:<18}"),
                Style::default()
                    .fg(if pol == SponsorCategoryPolicy::Ignore { theme.text_dim } else { theme.text })
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{status_lbl:<10} "),
                Style::default().fg(status_col),
            ),
        ];
        let used = 34usize;
        if (cat_area.width as usize) > used + 8 {
            let rem = (cat_area.width as usize).saturating_sub(used);
            spans.push(Span::styled(
                truncate_words(desc, rem),
                Style::default().fg(theme.text_dim),
            ));
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), row_rect);
        hits.push((row_rect, PlayOptionsHit::CycleSponsorCategory(key)));
    }

    // 6 & 7: Video Timeline
    frame.render_widget(
        Paragraph::new(Span::styled(
            if segments.is_empty() {
                " Video Timeline (no sponsor segments reported for this video)".to_string()
            } else {
                format!(" Video Timeline ({} sponsor/ad segment(s) detected)", segments.len())
            },
            Style::default()
                .fg(theme.secondary)
                .add_modifier(Modifier::BOLD),
        )),
        rows[6],
    );

    let bar_w = rows[7].width.saturating_sub(2) as usize;
    let tl_spans = sponsor_timeline_with_chapters_spans(
        &segments,
        &chapter_starts,
        pos,
        total_dur.max(1.0),
        bar_w.max(8),
        &theme,
    );
    let mut tl_line = vec![Span::raw(" ")];
    tl_line.extend(tl_spans);
    frame.render_widget(Paragraph::new(Line::from(tl_line)), rows[7]);

    // 8: Clean segment list (click any segment to jump past it)
    let seg_area = rows[8];
    let mut seg_lines = Vec::new();
    if segments.is_empty() {
        seg_lines.push(Line::from(Span::styled(
            "   Clean video — nothing to skip.",
            Style::default().fg(theme.text_dim),
        )));
    } else {
        for (i, seg) in segments.iter().take(seg_area.height as usize).enumerate() {
            let col = sponsor_color(&seg.category);
            let lbl = category_label(&seg.category);
            seg_lines.push(Line::from(vec![
                Span::styled("   ● ", Style::default().fg(col)),
                Span::styled(
                    format!("{} – {}  ", format_hms(seg.start_time), format_hms(seg.end_time)),
                    Style::default().fg(theme.text),
                ),
                Span::styled(lbl, Style::default().fg(col).add_modifier(Modifier::BOLD)),
            ]));
            push_line_hit(hits, seg_area, i as u16, PlayOptionsHit::JumpSponsorSegment(seg.start_time));
        }
    }
    frame.render_widget(Paragraph::new(seg_lines), seg_area);

    // 9: Friendly Bottom Actions
    let wl_lbl = if chan_whitelisted {
        format!("[Allowlist: {} ON]", truncate_words(&chan_name, 14))
    } else {
        format!("[Don't Skip {}]", truncate_words(&chan_name, 16))
    };
    render_inline_pills(
        frame,
        rows[9],
        Some((" ", Style::default())),
        &[
            ("[Re-Scan Video]".to_string(), Style::default().fg(theme.primary), PlayOptionsHit::ReScanSponsorBlock),
            (
                wl_lbl,
                pill_style(chan_whitelisted, amber, theme.text_dim),
                PlayOptionsHit::ToggleWhitelistChannel,
            ),
        ],
        hits,
    );

    push_pane_hit(hits, area, 1);
}

pub(crate) fn render_sub_lang_dropdown(frame: &mut Frame, anchor_pane: Rect, state: &mut AppState) {
    let theme = *state.base_theme();
    let green = Color::Rgb(52, 211, 153);
    let def_norm =
        crate::api::translate::normalize_target_lang(&state.config.default_sub_lang).to_lowercase();

    let options = filter_subtitle_languages(
        &state.studio.sub_lang_query,
        &state.live_playback.available_yt_subtitles,
    );

    let dd_x = anchor_pane.x.saturating_add(1);
    let dd_y = anchor_pane.y.saturating_add(3);
    let max_h = anchor_pane
        .y
        .saturating_add(anchor_pane.height)
        .saturating_sub(dd_y)
        .max(6);
    let dd_h = max_h.min(16);
    let dd_w = anchor_pane.width.saturating_sub(2).max(28);
    let dd_rect = Rect::new(dd_x, dd_y, dd_w, dd_h);

    frame.render_widget(Clear, dd_rect);
    let blk = Block::default()
        .title(Span::styled(
            format!(" Subtitle Language ({}) ", options.len()),
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.primary))
        .style(Style::default().bg(Color::Rgb(16, 19, 28)));
    let inner = blk.inner(dd_rect);
    frame.render_widget(blk, dd_rect);
    if inner.width < 12 || inner.height < 4 {
        return;
    }

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // 0: Search bar
            Constraint::Length(1), // 1: Divider
            Constraint::Min(1),    // 2: Filtered language list
            Constraint::Length(1), // 3: Footer hint
        ])
        .split(inner);

    // 0: Search bar
    let q = &state.studio.sub_lang_query;
    let search_line = if q.is_empty() {
        Line::from(vec![
            Span::styled(
                " / ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                truncate_words("Type to search languages (Arabic, ja, tr)...", inner.width.saturating_sub(4) as usize),
                Style::default().fg(theme.text_dim),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled(
                " / ",
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{q}█"),
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
            ),
        ])
    };
    frame.render_widget(Paragraph::new(search_line), rows[0]);

    // 1: Divider
    let div = "─".repeat(rows[1].width as usize);
    frame.render_widget(
        Paragraph::new(Span::styled(div, Style::default().fg(theme.border_idle))),
        rows[1],
    );

    // 2: Scrollable filtered list
    let list_area = rows[2];
    let cap = list_area.height as usize;
    if options.is_empty() {
        state.studio.sub_lang_cursor = 0;
        state.studio.sub_lang_scroll = 0;
    } else {
        if state.studio.sub_lang_cursor >= options.len() {
            state.studio.sub_lang_cursor = options.len() - 1;
        }
        if state.studio.sub_lang_cursor < state.studio.sub_lang_scroll {
            state.studio.sub_lang_scroll = state.studio.sub_lang_cursor;
        } else if cap > 0 && state.studio.sub_lang_cursor >= state.studio.sub_lang_scroll + cap {
            state.studio.sub_lang_scroll = state.studio.sub_lang_cursor + 1 - cap;
        }
    }

    // Isolate hitboxes while dropdown is open so clicks cannot bleed through to controls behind it.
    let mut dd_hits: Vec<(Rect, PlayOptionsHit)> = Vec::new();
    let mut list_lines: Vec<Line> = Vec::new();

    if options.is_empty() {
        list_lines.push(Line::from(Span::styled(
            "   No matching languages.",
            Style::default().fg(theme.text_dim),
        )));
    } else {
        let scroll = state.studio.sub_lang_scroll;
        let cursor = state.studio.sub_lang_cursor;
        for (vis_idx, opt) in options.iter().skip(scroll).take(cap).enumerate() {
            let abs_idx = scroll + vis_idx;
            let is_cursor = abs_idx == cursor;
            let opt_norm = crate::api::translate::normalize_target_lang(&opt.code).to_lowercase();
            let is_active = opt_norm == def_norm;

            let badge = if opt.is_native { "[Native]" } else { "[Auto]" };
            let badge_w = badge.len() + 2;
            let left_max = (list_area.width as usize).saturating_sub(badge_w + 4);
            let label_txt = truncate_words(&format!("{} ({})", opt.label, opt.code), left_max);
            let pad_w = left_max.saturating_sub(label_txt.chars().count()).max(1);

            let row_bg = if is_cursor {
                Color::Rgb(32, 39, 58)
            } else {
                Color::Rgb(16, 19, 28)
            };
            let fg_main = if is_cursor {
                theme.accent
            } else if is_active {
                green
            } else {
                theme.text
            };
            let main_style = if is_cursor || is_active {
                Style::default()
                    .fg(fg_main)
                    .bg(row_bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(fg_main).bg(row_bg)
            };
            let badge_style = Style::default()
                .fg(if opt.is_native { green } else { theme.text_dim })
                .bg(row_bg);

            let marker = if is_active {
                " ● "
            } else if is_cursor {
                " ▸ "
            } else {
                "   "
            };
            list_lines.push(Line::from(vec![
                Span::styled(marker, main_style),
                Span::styled(label_txt, main_style),
                Span::styled(" ".repeat(pad_w), Style::default().bg(row_bg)),
                Span::styled(format!("{badge} "), badge_style),
            ]));
            let row_rect = Rect::new(
                list_area.x,
                list_area.y.saturating_add(vis_idx as u16),
                list_area.width,
                1,
            );
            dd_hits.push((row_rect, PlayOptionsHit::PickSubLang(opt.code.clone())));
        }
    }
    frame.render_widget(Paragraph::new(list_lines), list_area);

    // 3: Footer hint
    frame.render_widget(
        Paragraph::new(Span::styled(
            truncate_words(
                " ↑/↓ Move · Enter Select · Esc Close",
                rows[3].width as usize,
            ),
            Style::default().fg(theme.text_dim),
        )),
        rows[3],
    );

    dd_hits.push((dd_rect, PlayOptionsHit::SubLangDropdownNoop));
    dd_hits.push((frame.area(), PlayOptionsHit::CloseSubLangDropdown));
    state.live_playback.play_hitboxes = dd_hits;
}
