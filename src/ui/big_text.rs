//! Crisp HD Half-Block "Big Lyrics" Typography Engine for Phaenna Karaoke.
//! Uses Unicode half-block glyphs (`▀`, `▄`, `█`, ` `) over a clean 5×6 sans-serif
//! pixel bitmap font so 3 terminal rows deliver 6 vertical pixels of crisp,
//! modern typography (`Large / 2x`), or 6 terminal rows deliver 12 vertical pixels
//! (`Jumbo / 3x`) with smooth column-by-column karaoke sweep coloring.

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

/// Pixel height of each base glyph (6 rows = 3 terminal rows using half-blocks).
const GLYPH_H: usize = 6;
/// Pixel width of each base glyph (5 columns + 1 column spacing).
const GLYPH_W: usize = 5;

/// Returns a 6-row × 5-bit bitmap for supported ASCII characters (`bit 4` = leftmost pixel).
fn glyph_5x6(ch: char) -> Option<[u8; GLYPH_H]> {
    let c = ch.to_ascii_uppercase();
    let bits: [u8; GLYPH_H] = match c {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01111, 0b10000, 0b10000, 0b10000, 0b10000, 0b01111],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01111, 0b10000, 0b10000, 0b10111, 0b10001, 0b01111],
        'H' => [0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b11100, 0b10010, 0b10001, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b01010, 0b00100, 0b00100, 0b01010, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00010, 0b00100, 0b01000, 0b11111],
        '3' => [0b11110, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b11110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        '\'' | '’' => [0b00100, 0b00100, 0b01000, 0b00000, 0b00000, 0b00000],
        '"' | '“' | '”' => [0b01010, 0b01010, 0b00000, 0b00000, 0b00000, 0b00000],
        ',' => [0b00000, 0b00000, 0b00000, 0b00100, 0b00100, 0b01000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00100, 0b00100],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00010, 0b00100, 0b00000, 0b00100],
        '-' | '—' | '–' => [0b00000, 0b00000, 0b01110, 0b00000, 0b00000, 0b00000],
        ':' => [0b00000, 0b00100, 0b00000, 0b00000, 0b00100, 0b00000],
        '&' => [0b01100, 0b10010, 0b01100, 0b10010, 0b10001, 0b01111],
        '(' => [0b00010, 0b00100, 0b00100, 0b00100, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00100, 0b00100, 0b00100, 0b01000],
        '/' => [0b00001, 0b00010, 0b00100, 0b00100, 0b01000, 0b10000],
        ' ' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
        _ => return None,
    };
    Some(bits)
}

/// Returns true if the string is predominantly Latin/ASCII supported by the 5×6 bitmap font.
pub fn supports_big_text(text: &str) -> bool {
    let mut total = 0usize;
    let mut supported = 0usize;
    for ch in text.chars() {
        if ch.is_whitespace() {
            continue;
        }
        total += 1;
        if glyph_5x6(ch).is_some() {
            supported += 1;
        }
    }
    total > 0 && supported * 10 >= total * 8
}

fn char_advance(ch: char, scale: usize) -> usize {
    let base = match ch {
        ' ' => 3,
        '\'' | '’' | ',' | '.' | '!' | ':' => 3,
        _ => GLYPH_W + 1,
    };
    base * scale
}

fn wrap_big_words(text: &str, max_cols: usize, scale: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut cur_w = 0usize;
    let sp_w = char_advance(' ', scale);

    for word in text.split_whitespace() {
        let word_w: usize = word.chars().map(|c| char_advance(c, scale)).sum();
        if cur.is_empty() {
            cur.push_str(word);
            cur_w = word_w;
        } else if cur_w + sp_w + word_w <= max_cols {
            cur.push(' ');
            cur.push_str(word);
            cur_w += sp_w + word_w;
        } else {
            lines.push(cur);
            cur = word.to_string();
            cur_w = word_w;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Renders a karaoke lyric line using crisp HD half-block typography (`scale = 1` -> 3 rows tall
/// per wrapped line, `scale = 2` -> 6 rows tall per wrapped line) with smooth column-by-column
/// karaoke color sweeping from `sung_color` to `unsung_color`.
///
/// Automatically falls back to clean bold standard text if `text` contains non-Latin script
/// or `max_cols` is too narrow.
pub fn render_big_karaoke_lines(
    text: &str,
    sung_frac: f64,
    scale: usize,
    max_cols: usize,
    sung_color: Color,
    unsung_color: Color,
) -> Vec<Line<'static>> {
    let scale = scale.clamp(1, 2);
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let min_needed = (GLYPH_W + 1) * scale * 4;
    if max_cols < min_needed || !supports_big_text(trimmed) {
        // Graceful fallback for narrow viewports or non-Latin lyrics
        let chars: Vec<char> = trimmed.chars().collect();
        let sung_n = ((chars.len() as f64) * sung_frac.clamp(0.0, 1.0)).round() as usize;
        let sung_s: String = chars.iter().take(sung_n).collect();
        let rest_s: String = chars.iter().skip(sung_n).collect();
        let mut spans = Vec::new();
        if !sung_s.is_empty() {
            spans.push(Span::styled(
                sung_s,
                Style::default().fg(sung_color).add_modifier(Modifier::BOLD),
            ));
        }
        if !rest_s.is_empty() {
            spans.push(Span::styled(
                rest_s,
                Style::default().fg(unsung_color).add_modifier(Modifier::BOLD),
            ));
        }
        return vec![Line::from(spans)];
    }

    let wrapped = wrap_big_words(trimmed, max_cols, scale);
    // Compute total pixel columns across all wrapped lines so sweep progress flows continuously
    let line_widths: Vec<usize> = wrapped
        .iter()
        .map(|l| {
            let w: usize = l.chars().map(|c| char_advance(c, scale)).sum();
            w.saturating_sub(scale).min(max_cols)
        })
        .collect();
    let total_cols: usize = line_widths.iter().sum::<usize>().max(1);
    let sung_cols_total = ((total_cols as f64) * sung_frac.clamp(0.0, 1.0)).round() as usize;

    let mut out_lines: Vec<Line<'static>> = Vec::new();
    let mut cols_before = 0usize;

    for (line_idx, seg) in wrapped.iter().enumerate() {
        let seg_w = line_widths[line_idx];
        if seg_w == 0 {
            continue;
        }
        let pix_h = GLYPH_H * scale;
        let mut grid = vec![vec![false; seg_w]; pix_h];

        let mut cx = 0usize;
        for ch in seg.chars() {
            let adv = char_advance(ch, scale);
            if let Some(bmp) = glyph_5x6(ch) {
                let (col_start, col_end) = match ch {
                    ' ' => (0, 0),
                    '\'' | '’' | ',' | '.' | '!' | ':' => (1, 4),
                    _ => (0, GLYPH_W),
                };
                for py in 0..GLYPH_H {
                    let row_bits = bmp[py];
                    for px in col_start..col_end {
                        let bit = (row_bits >> (GLYPH_W - 1 - px)) & 1 != 0;
                        if bit {
                            let local_x = px - col_start;
                            for sy in 0..scale {
                                for sx in 0..scale {
                                    let gx = cx + local_x * scale + sx;
                                    let gy = py * scale + sy;
                                    if gx < seg_w && gy < pix_h {
                                        grid[gy][gx] = true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            cx += adv;
            if cx >= seg_w {
                break;
            }
        }

        // Convert every pair of vertical pixel rows into crisp half-block characters (`▀`, `▄`, `█`, ` `)
        let term_rows = pix_h / 2;
        for tr in 0..term_rows {
            let top_row = &grid[tr * 2];
            let bot_row = &grid[tr * 2 + 1];
            let mut spans: Vec<Span<'static>> = Vec::new();
            let mut run_text = String::new();
            let mut run_col: Option<Color> = None;

            for x in 0..seg_w {
                let top = top_row[x];
                let bot = bot_row[x];
                let ch = match (top, bot) {
                    (true, true) => '█',
                    (true, false) => '▀',
                    (false, true) => '▄',
                    (false, false) => ' ',
                };
                let is_sung = cols_before + x < sung_cols_total;
                let col = if ch == ' ' {
                    Color::Reset
                } else if is_sung {
                    sung_color
                } else {
                    unsung_color
                };
                if run_col == Some(col) {
                    run_text.push(ch);
                } else {
                    if !run_text.is_empty() {
                        let style = match run_col {
                            Some(Color::Reset) | None => Style::default(),
                            Some(c) => Style::default().fg(c),
                        };
                        spans.push(Span::styled(std::mem::take(&mut run_text), style));
                    }
                    run_col = Some(col);
                    run_text.push(ch);
                }
            }
            if !run_text.is_empty() {
                let style = match run_col {
                    Some(Color::Reset) | None => Style::default(),
                    Some(c) => Style::default().fg(c),
                };
                spans.push(Span::styled(run_text, style));
            }
            out_lines.push(Line::from(spans));
        }

        // Clean 1-row visual gap between wrapped big lines
        if line_idx + 1 < wrapped.len() {
            out_lines.push(Line::raw(""));
        }
        cols_before += seg_w;
    }

    out_lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_big_karaoke_lines_dimensions_and_sweep_coloring() {
        let sung = Color::Rgb(30, 215, 96);
        let unsung = Color::White;

        // Large (scale 1): 3 terminal rows per single unwrapped line
        let large = render_big_karaoke_lines("HELLO", 0.5, 1, 80, sung, unsung);
        assert_eq!(large.len(), 3);
        let has_sung = large
            .iter()
            .flat_map(|l| l.spans.iter())
            .any(|s| s.style.fg == Some(sung));
        let has_unsung = large
            .iter()
            .flat_map(|l| l.spans.iter())
            .any(|s| s.style.fg == Some(unsung));
        assert!(has_sung && has_unsung, "expected smooth mid-line color transition");
        // Strictly transparent backgrounds across every span
        for l in &large {
            for s in &l.spans {
                assert!(s.style.bg.is_none() || s.style.bg == Some(Color::Reset));
            }
        }

        // Jumbo (scale 2): 6 terminal rows per single unwrapped line
        let jumbo = render_big_karaoke_lines("HI", 1.0, 2, 80, sung, unsung);
        assert_eq!(jumbo.len(), 6);
    }

    #[test]
    fn test_big_karaoke_lines_non_latin_falls_back_cleanly() {
        let sung = Color::Rgb(30, 215, 96);
        let unsung = Color::White;
        let out = render_big_karaoke_lines("مرحبا بالعالم", 0.5, 1, 80, sung, unsung);
        assert_eq!(out.len(), 1);
        let joined: String = out[0].spans.iter().map(|s| s.content.as_ref()).collect();
        assert_eq!(joined, "مرحبا بالعالم");
    }
}
