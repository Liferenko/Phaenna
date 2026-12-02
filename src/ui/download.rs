//! 2-Step Offline Vault Downloader Modal (`D`) for both Videos and YouTube Music.

use crate::config::Quality;
use crate::services::downloader::{get_music_vault_dir, get_vault_dir};
use crate::state::{
    active_modal_rect, ActiveOverlay, AppState, DownloadMediaKind, DownloadModalStep,
};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Gauge, Paragraph, Wrap},
    Frame,
};

pub fn render_download_modal(frame: &mut Frame, state: &AppState) {
    let theme = state.base_theme();
    let area = active_modal_rect(frame.area(), ActiveOverlay::Download)
        .unwrap_or_else(|| crate::state::centered_rect(72, 58, frame.area()));
    frame.render_widget(Clear, area);

    let dm = &state.download_modal;
    let is_music = dm.kind == DownloadMediaKind::Music;
    let title = match (dm.step, is_music) {
        (DownloadModalStep::Configure, false) => " ⬇ DOWNLOAD VIDEO ",
        (DownloadModalStep::Configure, true) => " ⬇ DOWNLOAD MUSIC ",
        (DownloadModalStep::Progress, false) => " ⬇ DOWNLOADING VIDEO ",
        (DownloadModalStep::Progress, true) => " ⬇ DOWNLOADING MUSIC ",
    };

    let outer = Block::default()
        .title(Span::styled(
            title,
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ))
        .title_alignment(Alignment::Center)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.accent));

    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    if dm.step == DownloadModalStep::Configure && !dm.video_id.is_empty() {
        render_configure_step(frame, inner, state);
    } else {
        render_progress_step(frame, inner, state);
    }
}

fn render_configure_step(frame: &mut Frame, inner: ratatui::layout::Rect, state: &AppState) {
    let theme = state.base_theme();
    let dm = &state.download_modal;
    let is_music = dm.kind == DownloadMediaKind::Music;
    let emerald = Color::Rgb(52, 211, 153);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // 0: Target title + channel
            Constraint::Min(8),    // 1: Options list
            Constraint::Length(2), // 2: Save path preview
            Constraint::Length(2), // 3: Footer hints
        ])
        .split(inner);

    let badge = if is_music { "[MUSIC]" } else { "[VIDEO]" };
    let target_title = crate::ui::bidi::truncate_to_width(
        &dm.title,
        rows[0].width.saturating_sub(14) as usize,
    );
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(
                    format!("{badge} "),
                    Style::default().fg(emerald).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    target_title,
                    Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(
                    if is_music { "Artist : " } else { "Channel: " },
                    Style::default().fg(theme.text_dim),
                ),
                Span::styled(&dm.channel_name, Style::default().fg(theme.secondary)),
            ]),
        ]),
        rows[0],
    );

    let mut opt_lines: Vec<Line<'static>> = Vec::new();
    let make_row = |idx: usize, label: &str, value: String, focused: bool| -> Line<'static> {
        let marker = if focused { " ▸ " } else { "   " };
        let lbl_style = if focused {
            Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text_dim)
        };
        let val_style = if focused {
            Style::default().fg(emerald).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.text)
        };
        let _ = idx;
        Line::from(vec![
            Span::styled(marker.to_string(), lbl_style),
            Span::styled(format!("{label:<18}"), lbl_style),
            Span::styled(format!("◀  {value}  ▶"), val_style),
        ])
    };

    if is_music {
        opt_lines.push(make_row(
            0,
            "Audio Format",
            dm.music_format.label().to_string(),
            dm.cursor == 0,
        ));
        opt_lines.push(Line::from(""));
        opt_lines.push(make_row(
            1,
            "Audio Quality",
            dm.music_bitrate.label().to_string(),
            dm.cursor == 1,
        ));
        opt_lines.push(Line::from(""));
        opt_lines.push(make_row(
            2,
            "Cover Art & Tags",
            if dm.embed_metadata { "ON" } else { "OFF" }.to_string(),
            dm.cursor == 2,
        ));
        opt_lines.push(Line::from(""));
        let start_focused = dm.cursor == 3;
        opt_lines.push(Line::from(Span::styled(
            if start_focused {
                "   ▶ [ Start Music Download ] ◀"
            } else {
                "     [ Start Music Download ]"
            },
            Style::default()
                .fg(if start_focused { emerald } else { theme.primary })
                .add_modifier(Modifier::BOLD),
        )));
    } else {
        let q = Quality::ALL
            .get(dm.video_quality_idx)
            .copied()
            .unwrap_or(Quality::P1080);
        opt_lines.push(make_row(
            0,
            "Resolution",
            q.label().to_string(),
            dm.cursor == 0,
        ));
        opt_lines.push(Line::from(""));
        opt_lines.push(make_row(
            1,
            "File Format",
            dm.video_format.label().to_string(),
            dm.cursor == 1,
        ));
        opt_lines.push(Line::from(""));
        opt_lines.push(make_row(
            2,
            "Embed Subtitles",
            if dm.embed_subtitles { "ON" } else { "OFF" }.to_string(),
            dm.cursor == 2,
        ));
        opt_lines.push(Line::from(""));
        opt_lines.push(make_row(
            3,
            "Embed Chapters",
            if dm.embed_chapters { "ON" } else { "OFF" }.to_string(),
            dm.cursor == 3,
        ));
        opt_lines.push(Line::from(""));
        let start_focused = dm.cursor == 4;
        opt_lines.push(Line::from(Span::styled(
            if start_focused {
                "   ▶ [ Start Video Download ] ◀"
            } else {
                "     [ Start Video Download ]"
            },
            Style::default()
                .fg(if start_focused { emerald } else { theme.primary })
                .add_modifier(Modifier::BOLD),
        )));
    }

    frame.render_widget(Paragraph::new(opt_lines), rows[1]);

    let dest = if is_music {
        get_music_vault_dir(&dm.channel_name)
    } else {
        get_vault_dir(&dm.channel_name)
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("Save to: ", Style::default().fg(theme.text_dim)),
            Span::styled(
                dest.to_string_lossy().into_owned(),
                Style::default().fg(theme.secondary),
            ),
        ]))
        .wrap(Wrap { trim: true }),
        rows[2],
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("[Up/Down] ", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
            Span::styled("Move · ", Style::default().fg(theme.text_dim)),
            Span::styled("[Left/Right] ", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
            Span::styled("Change · ", Style::default().fg(theme.text_dim)),
            Span::styled("[Enter] ", Style::default().fg(emerald).add_modifier(Modifier::BOLD)),
            Span::styled("Start Download · ", Style::default().fg(theme.text_dim)),
            Span::styled("[Esc] ", Style::default().fg(theme.primary).add_modifier(Modifier::BOLD)),
            Span::styled("Cancel", Style::default().fg(theme.text_dim)),
        ]))
        .alignment(Alignment::Center),
        rows[3],
    );
}

fn render_progress_step(frame: &mut Frame, inner: ratatui::layout::Rect, state: &AppState) {
    let theme = state.base_theme();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(4),
            Constraint::Length(3),
            Constraint::Min(3),
            Constraint::Length(2),
        ])
        .split(inner);

    if let Some(ref job) = state.active_download {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(vec![
                    Span::styled("Target : ", Style::default().fg(theme.text_dim)),
                    Span::styled(
                        &job.title,
                        Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("Vault  : ", Style::default().fg(theme.text_dim)),
                    Span::styled(
                        format!(
                            "Speed: {} · Saved entries: {}",
                            if job.speed.is_empty() {
                                "processing..."
                            } else {
                                &job.speed
                            },
                            state.offline_paths.len()
                        ),
                        Style::default().fg(theme.secondary),
                    ),
                ]),
            ]),
            rows[0],
        );

        let ratio = (job.percent / 100.0).clamp(0.0, 1.0) as f64;
        let gauge = Gauge::default()
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded),
            )
            .gauge_style(Style::default().fg(theme.accent).bg(Color::Reset))
            .ratio(ratio)
            .label(format!("{:.1}%", job.percent));
        frame.render_widget(gauge, rows[1]);

        let status = if let Some(ref p) = job.done_path {
            Span::styled(format!("[OK] Saved to {}", p), Style::default().fg(theme.accent))
        } else if let Some(ref e) = job.error {
            Span::styled(
                format!("✕ Failed: {}", e),
                Style::default().fg(Color::Rgb(247, 118, 142)),
            )
        } else {
            Span::styled(
                "Downloading & packaging in background...",
                Style::default().fg(theme.text_dim),
            )
        };
        frame.render_widget(Paragraph::new(status).wrap(Wrap { trim: true }), rows[2]);
    } else {
        frame.render_widget(
            Paragraph::new("Select any video or song and press [D] to choose quality & format and download.")
                .alignment(Alignment::Center)
                .style(Style::default().fg(theme.text_dim))
                .wrap(Wrap { trim: true }),
            rows[2],
        );
    }

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            " [Esc] Minimize to background & continue browsing ",
            Style::default().fg(theme.primary),
        )))
        .alignment(Alignment::Center),
        rows[3],
    );
}
