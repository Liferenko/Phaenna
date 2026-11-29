//! Subtitle track extraction, full language catalog, and on-demand VTT translation for YouTube videos.

use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubtitleTrack {
    pub code: String,
    pub label: String,
    pub url: Option<String>,
    pub is_auto: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtitleLangOption {
    pub code: String,
    pub label: String,
    pub is_native: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VttCue {
    pub start: String,
    pub end: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSubtitleFile {
    pub path: String,
    pub title: String,
    pub lang: String,
    pub was_translated: bool,
}

/// Comprehensive YouTube-compatible subtitle language catalog `(bcp47_code, display_name)`.
pub const SUBTITLE_LANGUAGE_CATALOG: &[(&str, &str)] = &[
    ("en", "English"),
    ("ar", "Arabic"),
    ("es", "Spanish"),
    ("fr", "French"),
    ("de", "German"),
    ("ja", "Japanese"),
    ("ko", "Korean"),
    ("zh-CN", "Chinese (Simplified)"),
    ("zh-TW", "Chinese (Traditional)"),
    ("pt", "Portuguese"),
    ("ru", "Russian"),
    ("hi", "Hindi"),
    ("id", "Indonesian"),
    ("tr", "Turkish"),
    ("it", "Italian"),
    ("nl", "Dutch"),
    ("pl", "Polish"),
    ("vi", "Vietnamese"),
    ("th", "Thai"),
    ("ms", "Malay"),
    ("ur", "Urdu"),
    ("fa", "Persian"),
    ("uk", "Ukrainian"),
    ("sv", "Swedish"),
    ("no", "Norwegian"),
    ("da", "Danish"),
    ("fi", "Finnish"),
    ("cs", "Czech"),
    ("el", "Greek"),
    ("he", "Hebrew"),
    ("ro", "Romanian"),
    ("hu", "Hungarian"),
    ("bn", "Bengali"),
    ("ta", "Tamil"),
    ("te", "Telugu"),
    ("mr", "Marathi"),
    ("gu", "Gujarati"),
    ("kn", "Kannada"),
    ("ml", "Malayalam"),
    ("pa", "Punjabi"),
    ("tl", "Filipino (Tagalog)"),
    ("sw", "Swahili"),
    ("af", "Afrikaans"),
    ("ca", "Catalan"),
    ("hr", "Croatian"),
    ("sr", "Serbian"),
    ("sk", "Slovak"),
    ("sl", "Slovenian"),
    ("bg", "Bulgarian"),
    ("lt", "Lithuanian"),
    ("lv", "Latvian"),
    ("et", "Estonian"),
    ("is", "Icelandic"),
    ("ga", "Irish"),
    ("cy", "Welsh"),
    ("sq", "Albanian"),
    ("hy", "Armenian"),
    ("az", "Azerbaijani"),
    ("ka", "Georgian"),
    ("kk", "Kazakh"),
    ("uz", "Uzbek"),
    ("mn", "Mongolian"),
    ("my", "Burmese"),
    ("km", "Khmer"),
    ("lo", "Lao"),
    ("ne", "Nepali"),
    ("si", "Sinhala"),
    ("am", "Amharic"),
    ("so", "Somali"),
    ("ha", "Hausa"),
    ("yo", "Yoruba"),
    ("ig", "Igbo"),
    ("zu", "Zulu"),
    ("bs", "Bosnian"),
    ("mk", "Macedonian"),
    ("be", "Belarusian"),
    ("eu", "Basque"),
    ("gl", "Galician"),
    ("mt", "Maltese"),
    ("ku", "Kurdish"),
    ("ps", "Pashto"),
    ("sd", "Sindhi"),
    ("ky", "Kyrgyz"),
    ("tg", "Tajik"),
    ("tk", "Turkmen"),
    ("jv", "Javanese"),
    ("su", "Sundanese"),
    ("ceb", "Cebuano"),
    ("mg", "Malagasy"),
    ("mi", "Maori"),
    ("sm", "Samoan"),
    ("eo", "Esperanto"),
    ("la", "Latin"),
];

#[allow(dead_code)]
impl SubtitleTrack {
    pub fn display_label(&self) -> String {
        if self.is_auto {
            format!("{} (Auto)", self.label)
        } else {
            self.label.clone()
        }
    }
}

const PREFERRED_LANG_CODES: &[&str] = &[
    "en", "en-US", "en-GB", "ar", "ja", "es", "fr", "de", "pt", "ru", "ko", "zh-Hans", "hi", "id",
];

fn preferred_lang_rank(code: &str) -> usize {
    let low = code.trim().to_ascii_lowercase();
    if let Some(pos) = PREFERRED_LANG_CODES
        .iter()
        .position(|p| p.eq_ignore_ascii_case(&low))
    {
        return pos;
    }
    if low.starts_with("en-") || low == "en-orig" {
        return 2;
    }
    if low.starts_with("ar-") {
        return 3;
    }
    PREFERRED_LANG_CODES.len()
}

/// Normalize UI/config language strings (e.g. `"English"`, `"en-US"`) to short ISO code.
pub fn normalize_sub_lang_code(lang: &str) -> &str {
    let trimmed = lang.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("english") || lower == "en" || lower == "eng" || lower.starts_with("en-") {
        "en"
    } else if lower.starts_with("arab") || lower == "ar" || lower == "ara" || lower.starts_with("ar-") {
        "ar"
    } else if lower.starts_with("japan") || lower == "ja" || lower == "jpn" {
        "ja"
    } else if lower.starts_with("span") || lower == "es" || lower == "spa" {
        "es"
    } else if lower.starts_with("fren") || lower == "fr" || lower == "fra" || lower == "fre" {
        "fr"
    } else if lower.starts_with("germ") || lower == "de" || lower == "deu" || lower == "ger" {
        "de"
    } else if lower.starts_with("portug") || lower == "pt" || lower == "por" {
        "pt"
    } else if lower.starts_with("russ") || lower == "ru" || lower == "rus" {
        "ru"
    } else if lower.starts_with("kore") || lower == "ko" || lower == "kor" {
        "ko"
    } else if lower.starts_with("chin") || lower.starts_with("zh") {
        "zh-Hans"
    } else if lower.starts_with("hind") || lower == "hi" {
        "hi"
    } else if lower.starts_with("indon") || lower == "id" {
        "id"
    } else {
        trimmed
    }
}

/// Format an `mpv` `--slang=` preference list from config `default_sub_lang`.
pub fn subtitle_slang_arg(default_sub_lang: &str) -> String {
    match normalize_sub_lang_code(default_sub_lang) {
        "en" => "en,eng,en-US,en-GB,en-orig".to_string(),
        "ar" => "ar,ara".to_string(),
        "ja" => "ja,jpn".to_string(),
        "es" => "es,spa".to_string(),
        "fr" => "fr,fra,fre".to_string(),
        "de" => "de,deu,ger".to_string(),
        "pt" => "pt,por".to_string(),
        "ru" => "ru,rus".to_string(),
        "ko" => "ko,kor".to_string(),
        "" => "en,eng".to_string(),
        other => other.to_string(),
    }
}

/// Pick the best matching subtitle index for `default_sub_lang`, preferring manual tracks over auto.
pub fn select_preferred_subtitle_index(tracks: &[SubtitleTrack], default_sub_lang: &str) -> usize {
    if tracks.is_empty() {
        return 0;
    }
    let norm = normalize_sub_lang_code(default_sub_lang).to_ascii_lowercase();
    let label_needle = default_sub_lang.trim().to_ascii_lowercase();
    for want_auto in [false, true] {
        if let Some((idx, _)) = tracks.iter().enumerate().find(|(_, t)| {
            if t.is_auto != want_auto {
                return false;
            }
            let code_low = t.code.to_ascii_lowercase();
            let tlabel_low = t.label.to_ascii_lowercase();
            code_low == norm
                || code_low.starts_with(&format!("{norm}-"))
                || (!label_needle.is_empty() && tlabel_low.contains(&label_needle))
        }) {
            return idx;
        }
    }
    0
}

/// Look up a clean human-readable language name from the catalog or BCP-47 code.
pub fn subtitle_language_name(code: &str) -> String {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return "English".to_string();
    }
    let low = trimmed.to_ascii_lowercase();
    if low == "zh-hans" || low == "zh-cn" {
        return "Chinese (Simplified)".to_string();
    }
    if low == "zh-hant" || low == "zh-tw" {
        return "Chinese (Traditional)".to_string();
    }
    if let Some((_, name)) = SUBTITLE_LANGUAGE_CATALOG
        .iter()
        .find(|(c, n)| c.eq_ignore_ascii_case(trimmed) || n.eq_ignore_ascii_case(trimmed))
    {
        return (*name).to_string();
    }
    if let Some((base, _)) = low.split_once('-') {
        if let Some((_, name)) = SUBTITLE_LANGUAGE_CATALOG
            .iter()
            .find(|(c, _)| c.eq_ignore_ascii_case(base))
        {
            return (*name).to_string();
        }
    }
    let norm = normalize_sub_lang_code(trimmed);
    if let Some((_, name)) = SUBTITLE_LANGUAGE_CATALOG
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(norm))
    {
        return (*name).to_string();
    }
    trimmed.to_string()
}

/// Build a deduplicated, searchable list of subtitle language options.
/// Creator-uploaded manual tracks are pinned first (`is_native: true`), followed by the full catalog.
pub fn filter_subtitle_languages(
    query: &str,
    native_tracks: &[SubtitleTrack],
) -> Vec<SubtitleLangOption> {
    let mut all = Vec::with_capacity(SUBTITLE_LANGUAGE_CATALOG.len() + native_tracks.len());
    let mut seen_codes = std::collections::HashSet::new();

    for tr in native_tracks.iter().filter(|t| !t.is_auto) {
        let key = tr.code.to_ascii_lowercase();
        if seen_codes.insert(key) {
            all.push(SubtitleLangOption {
                code: tr.code.clone(),
                label: tr.label.clone(),
                is_native: true,
            });
        }
    }

    for &(code, label) in SUBTITLE_LANGUAGE_CATALOG {
        let key = code.to_ascii_lowercase();
        let already_covered = seen_codes.contains(&key)
            || seen_codes
                .iter()
                .any(|s| s.starts_with(&format!("{key}-")) || key.starts_with(&format!("{s}-")));
        if !already_covered {
            seen_codes.insert(key);
            all.push(SubtitleLangOption {
                code: code.to_string(),
                label: label.to_string(),
                is_native: false,
            });
        }
    }

    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return all;
    }

    let mut matched: Vec<(u8, SubtitleLangOption)> = all
        .into_iter()
        .filter_map(|opt| {
            let code_low = opt.code.to_ascii_lowercase();
            let label_low = opt.label.to_ascii_lowercase();
            if code_low == q || label_low == q {
                Some((0, opt))
            } else if label_low.starts_with(&q) || code_low.starts_with(&q) {
                Some((1, opt))
            } else if label_low.contains(&q) || code_low.contains(&q) {
                Some((2, opt))
            } else {
                None
            }
        })
        .collect();
    matched.sort_by_key(|(rank, opt)| (*rank, !opt.is_native));
    matched.into_iter().map(|(_, opt)| opt).collect()
}

fn human_lang_name(code: &str, name_field: Option<&str>) -> String {
    if let Some(n) = name_field {
        let trimmed = n.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    subtitle_language_name(code)
}

fn pick_best_format_url(entries: &[Value]) -> Option<(String, Option<String>)> {
    // Prefer direct (non-HLS) vtt > srt > srv3 > ttml first, then fall back to any matching ext.
    for allow_hls in [false, true] {
        for ext_pref in ["vtt", "srt", "srv3", "ttml"] {
            for item in entries {
                if item.get("ext").and_then(|v| v.as_str()) == Some(ext_pref) {
                    if let Some(url) = item.get("url").and_then(|v| v.as_str()) {
                        let is_hls = url.contains("hls_timedtext_playlist") || url.contains(".m3u8");
                        if !allow_hls && is_hls {
                            continue;
                        }
                        let name = item
                            .get("name")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());
                        return Some((url.to_string(), name));
                    }
                }
            }
        }
    }
    for item in entries {
        if let Some(url) = item.get("url").and_then(|v| v.as_str()) {
            let name = item
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            return Some((url.to_string(), name));
        }
    }
    None
}

/// Extract clean manual and curated auto-generated subtitle tracks from yt-dlp `-J` output.
pub fn parse_ytdlp_subtitles_json(val: &Value) -> Vec<SubtitleTrack> {
    let mut tracks = Vec::new();
    let mut seen_codes = std::collections::HashSet::new();

    if let Some(manual) = val.get("subtitles").and_then(|v| v.as_object()) {
        for (code, formats_val) in manual {
            if let Some(arr) = formats_val.as_array() {
                if let Some((url, name)) = pick_best_format_url(arr) {
                    let label = human_lang_name(code, name.as_deref());
                    seen_codes.insert(code.clone());
                    tracks.push(SubtitleTrack {
                        code: code.clone(),
                        label,
                        url: Some(url),
                        is_auto: false,
                    });
                }
            }
        }
    }

    if let Some(auto) = val.get("automatic_captions").and_then(|v| v.as_object()) {
        for &pref in PREFERRED_LANG_CODES {
            if seen_codes.contains(pref) {
                continue;
            }
            if let Some(arr) = auto.get(pref).and_then(|v| v.as_array()) {
                if let Some((url, name)) = pick_best_format_url(arr) {
                    let label = human_lang_name(pref, name.as_deref());
                    seen_codes.insert(pref.to_string());
                    tracks.push(SubtitleTrack {
                        code: pref.to_string(),
                        label,
                        url: Some(url),
                        is_auto: true,
                    });
                }
            }
        }
    }

    tracks.sort_by(|a, b| {
        a.is_auto
            .cmp(&b.is_auto)
            .then_with(|| preferred_lang_rank(&a.code).cmp(&preferred_lang_rank(&b.code)))
            .then_with(|| a.code.cmp(&b.code))
    });
    tracks
}

pub async fn fetch_subtitle_text(client: &reqwest::Client, url: &str) -> Result<String> {
    let resp = client
        .get(url)
        .header(
            reqwest::header::USER_AGENT,
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .timeout(std::time::Duration::from_secs(10))
        .send()
        .await?;
    if !resp.status().is_success() {
        return Err(AppError::Http(format!("Subtitle HTTP {}", resp.status())));
    }
    let bytes = resp.bytes().await?;
    let text = crate::services::subsync::decode_subtitle_bytes(&bytes);
    if text.trim_start().starts_with("#EXTM3U") {
        let seg_urls: Vec<String> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(ToOwned::to_owned)
            .collect();
        if seg_urls.is_empty() {
            return Err(AppError::Parse("Empty HLS subtitle playlist".to_string()));
        }
        let mut combined = String::from("WEBVTT\n\n");
        for seg_url in seg_urls.into_iter().take(120) {
            if let Ok(seg_resp) = client
                .get(&seg_url)
                .timeout(std::time::Duration::from_secs(8))
                .send()
                .await
            {
                if seg_resp.status().is_success() {
                    if let Ok(seg_bytes) = seg_resp.bytes().await {
                        let seg_txt = crate::services::subsync::decode_subtitle_bytes(&seg_bytes);
                        for cue in parse_vtt_cues(&seg_txt) {
                            combined.push_str(&cue.start);
                            combined.push_str(" --> ");
                            combined.push_str(&cue.end);
                            combined.push('\n');
                            combined.push_str(&cue.text);
                            combined.push_str("\n\n");
                        }
                    }
                }
            }
        }
        return Ok(combined);
    }
    Ok(text)
}

fn strip_vtt_tags_and_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
}

fn normalize_vtt_ts(raw: &str) -> String {
    let clean = raw.trim().replace(',', ".");
    let token = clean.split_whitespace().next().unwrap_or("");
    if token.matches(':').count() == 1 {
        format!("00:{token}")
    } else {
        token.to_string()
    }
}

/// Parse WebVTT or SRT subtitle text into clean, deduplicated cues suitable for translation.
pub fn parse_vtt_cues(raw: &str) -> Vec<VttCue> {
    let mut cues: Vec<VttCue> = Vec::new();
    let lines: Vec<&str> = raw.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i].trim();
        if let Some((left, right)) = line.split_once("-->") {
            let start = normalize_vtt_ts(left);
            let end = normalize_vtt_ts(right);
            i += 1;
            let mut text_parts: Vec<String> = Vec::new();
            while i < lines.len() {
                let l = lines[i].trim();
                if l.is_empty() {
                    break;
                }
                if l.contains("-->") {
                    break;
                }
                let cleaned = strip_vtt_tags_and_entities(l);
                let trimmed = cleaned.trim();
                if !trimmed.is_empty() && !text_parts.iter().any(|p| p == trimmed) {
                    text_parts.push(trimmed.to_string());
                }
                i += 1;
            }
            if !start.is_empty() && !end.is_empty() && !text_parts.is_empty() {
                // YouTube rolling ASR cues often repeat the previous cue's line as line 1.
                if let Some(prev) = cues.last() {
                    if text_parts.len() > 1 && prev.text == text_parts[0] {
                        text_parts.remove(0);
                    }
                }
                let joined = text_parts.join(" ").trim().to_string();
                if joined.is_empty() {
                    continue;
                }
                if let Some(prev) = cues.last_mut() {
                    if prev.text == joined {
                        prev.end = end;
                        continue;
                    }
                }
                cues.push(VttCue {
                    start,
                    end,
                    text: joined,
                });
            }
        } else {
            i += 1;
        }
    }

    cues
}

/// Format cues back into a clean UTF-8 WebVTT document.
pub fn render_vtt_cues(cues: &[VttCue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        out.push_str(&cue.start);
        out.push_str(" --> ");
        out.push_str(&cue.end);
        out.push('\n');
        out.push_str(&cue.text);
        out.push_str("\n\n");
    }
    out
}

fn subtitle_cache_path(video_id: &str, target_lang: &str) -> PathBuf {
    let clean_vid: String = video_id
        .trim_start_matches("RD")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let clean_lang: String = target_lang
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    std::env::temp_dir()
        .join("phaenna-subs")
        .join(format!("{clean_vid}_{clean_lang}.vtt"))
}

/// Batch-translate WebVTT cues into `target_lang` using Google Translate `gtx` with bounded concurrency.
pub async fn translate_vtt_cues(
    client: &reqwest::Client,
    cues: &[VttCue],
    target_lang: &str,
) -> Result<Vec<VttCue>> {
    if cues.is_empty() {
        return Err(AppError::Parse("No subtitle cues to translate".to_string()));
    }

    // Group cues into ~1500-char batches (max 28 cues each) so line breaks map cleanly 1:1.
    let mut batches: Vec<(usize, Vec<String>)> = Vec::new();
    let mut cur_start = 0usize;
    let mut cur_lines: Vec<String> = Vec::new();
    let mut cur_chars = 0usize;

    for (idx, cue) in cues.iter().enumerate() {
        let single_line = cue.text.replace(['\r', '\n'], " ");
        let add_len = single_line.len() + 1;
        if !cur_lines.is_empty() && (cur_chars + add_len > 1500 || cur_lines.len() >= 28) {
            batches.push((cur_start, std::mem::take(&mut cur_lines)));
            cur_start = idx;
            cur_chars = 0;
        }
        cur_chars += add_len;
        cur_lines.push(single_line);
    }
    if !cur_lines.is_empty() {
        batches.push((cur_start, cur_lines));
    }

    let mut translated_texts: Vec<String> = cues.iter().map(|c| c.text.clone()).collect();
    let target = crate::api::translate::normalize_target_lang(target_lang);
    let mut any_ok = false;

    for chunk in batches.chunks(4) {
        let mut join_set = tokio::task::JoinSet::new();
        for (start_idx, lines) in chunk {
            let start_idx = *start_idx;
            let expected = lines.len();
            let payload = lines.join("\n");
            let c = client.clone();
            let tl = target.clone();
            join_set.spawn(async move {
                let res = crate::api::translate::translate_text(&c, &payload, &tl).await;
                (start_idx, expected, res)
            });
        }

        while let Some(joined) = join_set.join_next().await {
            if let Ok((start_idx, expected, Ok((out_text, _)))) = joined {
                any_ok = true;
                let out_lines: Vec<&str> = out_text.lines().collect();
                if out_lines.len() == expected {
                    for (offset, line) in out_lines.into_iter().enumerate() {
                        let t = line.trim();
                        if !t.is_empty() {
                            translated_texts[start_idx + offset] = t.to_string();
                        }
                    }
                } else if !out_lines.is_empty() {
                    // Best-effort proportional alignment if translator merged/split a line
                    for offset in 0..expected {
                        let mapped = (offset * out_lines.len()) / expected;
                        if let Some(line) = out_lines.get(mapped) {
                            let t = line.trim();
                            if !t.is_empty() {
                                translated_texts[start_idx + offset] = t.to_string();
                            }
                        }
                    }
                }
            }
        }
    }

    if !any_ok {
        return Err(AppError::Http("Subtitle translation failed".to_string()));
    }

    Ok(cues
        .iter()
        .zip(translated_texts)
        .map(|(cue, text)| VttCue {
            start: cue.start.clone(),
            end: cue.end.clone(),
            text,
        })
        .collect())
}

fn lang_matches_target(track_code: &str, target_lang: &str) -> bool {
    let tc = track_code.trim().to_ascii_lowercase();
    let tl = target_lang.trim().to_ascii_lowercase();
    if tc == tl || tc.starts_with(&format!("{tl}-")) || tl.starts_with(&format!("{tc}-")) {
        return true;
    }
    let norm_t = normalize_sub_lang_code(&tc).to_ascii_lowercase();
    let norm_l = normalize_sub_lang_code(&tl).to_ascii_lowercase();
    norm_t == norm_l
}

/// 3-Tier on-demand subtitle resolver for ANY target language:
/// 1. Local cache hit (`<temp>/phaenna-subs/<vid>_<lang>.vtt`)
/// 2. Direct manual or auto track fetch (if YouTube returns 200 OK)
/// 3. Base track fetch + client-side VTT translation fallback (bypasses YouTube HTTP 429 on `&tlang=`).
pub async fn prepare_subtitle_track_for_lang(
    client: &reqwest::Client,
    video_id: &str,
    tracks: &[SubtitleTrack],
    target_lang: &str,
) -> Result<ResolvedSubtitleFile> {
    let target_code = crate::api::translate::normalize_target_lang(target_lang);
    let lang_label = subtitle_language_name(&target_code);
    let cache_path = subtitle_cache_path(video_id, &target_code);

    if cache_path.exists() {
        if let Ok(existing) = tokio::fs::read_to_string(&cache_path).await {
            if crate::services::subsync::is_valid_subtitle_content(&existing) {
                return Ok(ResolvedSubtitleFile {
                    path: cache_path.to_string_lossy().into_owned(),
                    title: lang_label,
                    lang: target_code,
                    was_translated: false,
                });
            }
        }
    }

    if let Some(parent) = cache_path.parent() {
        let _ = tokio::fs::create_dir_all(parent).await;
    }

    // Tier 1 & 2: Try native manual track first, then direct auto track matching target_lang.
    for want_auto in [false, true] {
        if let Some(tr) = tracks
            .iter()
            .find(|t| t.is_auto == want_auto && lang_matches_target(&t.code, &target_code))
        {
            if let Some(url) = tr.url.as_deref() {
                if let Ok(raw) = fetch_subtitle_text(client, url).await {
                    if crate::services::subsync::is_valid_subtitle_content(&raw) {
                        let cues = parse_vtt_cues(&raw);
                        let content = if !cues.is_empty() {
                            render_vtt_cues(&cues)
                        } else {
                            raw
                        };
                        let _ = tokio::fs::write(&cache_path, content.as_bytes()).await;
                        return Ok(ResolvedSubtitleFile {
                            path: cache_path.to_string_lossy().into_owned(),
                            title: tr.display_label(),
                            lang: target_code,
                            was_translated: false,
                        });
                    }
                }
            }
        }
    }

    // Tier 3: Fetch a base track (prefer manual, then non-tlang auto like en/en-orig) and translate locally.
    let mut base_candidates: Vec<&SubtitleTrack> = tracks
        .iter()
        .filter(|t| t.url.is_some())
        .collect();
    base_candidates.sort_by_key(|t| {
        let has_tlang = t
            .url
            .as_deref()
            .map(|u| u.contains("tlang="))
            .unwrap_or(false);
        let is_en = t.code.eq_ignore_ascii_case("en")
            || t.code.eq_ignore_ascii_case("en-orig")
            || t.code.to_ascii_lowercase().starts_with("en-");
        (has_tlang, t.is_auto, !is_en)
    });

    let mut base_cues: Option<Vec<VttCue>> = None;
    for cand in base_candidates.into_iter().take(4) {
        if let Some(url) = cand.url.as_deref() {
            if let Ok(raw) = fetch_subtitle_text(client, url).await {
                if crate::services::subsync::is_valid_subtitle_content(&raw) {
                    let parsed = parse_vtt_cues(&raw);
                    if !parsed.is_empty() {
                        base_cues = Some(parsed);
                        break;
                    }
                }
            }
        }
    }

    let cues = base_cues.ok_or_else(|| {
        AppError::Parse("No downloadable base subtitle track available for this video".to_string())
    })?;
    let translated = translate_vtt_cues(client, &cues, &target_code).await?;
    let vtt_out = render_vtt_cues(&translated);
    tokio::fs::write(&cache_path, vtt_out.as_bytes())
        .await
        .map_err(|e| AppError::Parse(format!("Failed writing subtitle cache: {e}")))?;

    Ok(ResolvedSubtitleFile {
        path: cache_path.to_string_lossy().into_owned(),
        title: format!("{lang_label} (Auto-Translate)"),
        lang: target_code,
        was_translated: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_ytdlp_subtitles_prefers_manual_and_vtt() {
        let json: Value = serde_json::json!({
            "subtitles": {
                "en": [
                    { "ext": "ttml", "url": "https://example.com/en.ttml", "name": "English" },
                    { "ext": "vtt",  "url": "https://example.com/en.vtt",  "name": "English" }
                ],
                "ja": [
                    { "ext": "vtt",  "url": "https://example.com/ja.vtt" }
                ]
            },
            "automatic_captions": {
                "en": [{ "ext": "vtt", "url": "https://example.com/en-auto.vtt" }],
                "ar": [{ "ext": "vtt", "url": "https://example.com/ar-auto.vtt" }],
                "zz": [{ "ext": "vtt", "url": "https://example.com/ignored.vtt" }]
            }
        });

        let tracks = parse_ytdlp_subtitles_json(&json);
        assert_eq!(tracks.len(), 3);
        assert_eq!(tracks[0].code, "en");
        assert!(!tracks[0].is_auto);
        assert_eq!(tracks[0].url.as_deref(), Some("https://example.com/en.vtt"));
        assert_eq!(tracks[1].code, "ja");
        assert_eq!(tracks[1].label, "Japanese");
        assert_eq!(tracks[2].code, "ar");
        assert!(tracks[2].is_auto);
    }

    #[test]
    fn test_preferred_subtitle_ranks_english_before_arabic_alphabetically() {
        let json: Value = serde_json::json!({
            "subtitles": {
                "ar": [{ "ext": "vtt", "url": "https://example.com/ar.vtt", "name": "Arabic" }],
                "en": [{ "ext": "vtt", "url": "https://example.com/en.vtt", "name": "English" }]
            }
        });
        let tracks = parse_ytdlp_subtitles_json(&json);
        assert_eq!(tracks[0].code, "en");
        assert_eq!(tracks[1].code, "ar");
        assert_eq!(select_preferred_subtitle_index(&tracks, "English"), 0);
        assert_eq!(select_preferred_subtitle_index(&tracks, "ar"), 1);
        assert_eq!(subtitle_slang_arg("English"), "en,eng,en-US,en-GB,en-orig");
        assert_eq!(subtitle_slang_arg("Arabic"), "ar,ara");
    }

    #[test]
    fn test_filter_subtitle_languages_pins_native_and_searches_catalog() {
        let native = vec![SubtitleTrack {
            code: "ja".to_string(),
            label: "Japanese".to_string(),
            url: Some("https://example.com/ja.vtt".to_string()),
            is_auto: false,
        }];
        let all = filter_subtitle_languages("", &native);
        assert!(all.len() >= 80);
        assert_eq!(all[0].code, "ja");
        assert!(all[0].is_native);

        let ar = filter_subtitle_languages("arab", &native);
        assert_eq!(ar[0].code, "ar");
        assert_eq!(ar[0].label, "Arabic");
        assert!(!ar[0].is_native);

        let tr = filter_subtitle_languages("turk", &native);
        assert!(tr.iter().any(|o| o.code == "tr" && o.label == "Turkish"));
    }

    #[test]
    fn test_parse_vtt_cues_strips_youtube_tags_and_rolling_duplicates() {
        let raw = "WEBVTT\nKind: captions\nLanguage: en\n\n\
00:00:01.000 --> 00:00:03.000 align:start position:0%\n\
hello <00:00:01.500><c>world &amp; friends</c>\n\n\
00:00:03.000 --> 00:00:05.000\n\
hello world &amp; friends\n\
next line here\n";
        let cues = parse_vtt_cues(raw);
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "hello world & friends");
        assert_eq!(cues[1].text, "next line here");
        let rendered = render_vtt_cues(&cues);
        assert!(rendered.starts_with("WEBVTT\n\n"));
        assert!(rendered.contains("00:00:01.000 --> 00:00:03.000\nhello world & friends"));
    }

    #[test]
    fn test_pick_best_format_url_prefers_direct_vtt_over_hls_playlist() {
        let json: Value = serde_json::json!({
            "automatic_captions": {
                "en": [
                    { "ext": "vtt", "url": "https://manifest.googlevideo.com/api/manifest/hls_timedtext_playlist/foo.m3u8" },
                    { "ext": "vtt", "url": "https://www.youtube.com/api/timedtext?v=abc&fmt=vtt", "name": "English" }
                ]
            }
        });
        let tracks = parse_ytdlp_subtitles_json(&json);
        assert_eq!(tracks.len(), 1);
        assert_eq!(
            tracks[0].url.as_deref(),
            Some("https://www.youtube.com/api/timedtext?v=abc&fmt=vtt")
        );
    }
}
