//! Subtitles of the narration. Their text and times come from the character timings that
//! ElevenLabs returned with each voice clip (`data/narration/`), so a line appears when the
//! voice starts it and leaves just after the voice finishes it.

use crate::SHOTS;
use crate::style::TEXT;
use fframes::{FFramesContext, FontQuery, Frame, Svgr};
use serde::Deserialize;
use std::path::Path;

/// The alignment ElevenLabs returns with a clip: one entry per character of its text.
#[derive(Deserialize)]
struct Alignment {
    /// The text sent to the voice; it must still be the scene's narration.
    text: String,
    characters: Vec<String>,
    start_seconds: Vec<f32>,
    end_seconds: Vec<f32>,
}

/// One phrase on screen, already split into its one or two lines.
#[derive(Debug)]
pub struct Subtitle {
    start: f32,
    end: f32,
    lines: Vec<String>,
}

struct Word {
    text: String,
    start: f32,
    end: f32,
}

/// Two lines of about 40 characters, the usual limit for a line read at speech pace.
const PHRASE_CHARACTERS: usize = 80;
const LINE_CHARACTERS: usize = 42;
/// A comma closes the phrase only once it holds this much, so short openings like
/// "Assim," stay with the rest of their sentence.
const COMMA_BREAK_CHARACTERS: usize = 36;
/// How long a phrase stays after its last word, and the least time it stays on screen,
/// both cut short by the next phrase.
const HOLD: f32 = 0.6;
const MINIMUM_SECONDS: f32 = 1.2;
const GAP: f32 = 0.08;

const FONT_SIZE: usize = 44;
const LINE_STEP: f32 = 64.0;
const BOX_HEIGHT: f32 = 58.0;
const BOX_PADDING: f32 = 22.0;
/// The baseline of the lowest line, about 60 px above the frame's bottom edge.
const LAST_BASELINE: f32 = 1010.0;

/// Reads the timing file of every voiced scene and places its phrases on the video's clock.
pub fn read_subtitles(folder: &Path) -> Result<Vec<Subtitle>, Box<dyn std::error::Error>> {
    let mut subtitles = Vec::new();
    let mut content_start = 0.0;
    for shot in &SHOTS {
        if let Some(voice) = &shot.voice {
            let path = folder.join(voice.file.replace(".mp3", ".json"));
            let alignment: Alignment = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
            if alignment.text != shot.narration {
                return Err(format!("{}: the voice clip reads another text than the narration of {}; generate it again", path.display(), shot.id).into());
            }
            let offset = content_start + voice.start;
            let mut phrase: Vec<Word> = Vec::new();
            for word in words(&alignment) {
                let length: usize = phrase.iter().map(|w| w.text.chars().count() + 1).sum();
                if !phrase.is_empty() && length + word.text.chars().count() > PHRASE_CHARACTERS {
                    subtitles.push(subtitle(&phrase, offset));
                    phrase.clear();
                }
                let closes = word.text.ends_with(['.', '?', '!'])
                    || (word.text.ends_with([',', ':', ';']) && length + word.text.chars().count() >= COMMA_BREAK_CHARACTERS);
                phrase.push(word);
                if closes {
                    subtitles.push(subtitle(&phrase, offset));
                    phrase.clear();
                }
            }
            if !phrase.is_empty() {
                subtitles.push(subtitle(&phrase, offset));
            }
        }
        // A cross-fade scene's content starts where the previous scene ends, so the
        // content starts are the running sum of the planned durations.
        content_start += shot.seconds;
    }
    let next_starts: Vec<f32> = subtitles.iter().skip(1).map(|s| s.start).chain([f32::INFINITY]).collect();
    for (subtitle, next_start) in subtitles.iter_mut().zip(next_starts) {
        let wanted = (subtitle.end + HOLD).max(subtitle.start + MINIMUM_SECONDS);
        subtitle.end = wanted.min(next_start - GAP);
    }
    Ok(subtitles)
}

/// The spoken words with their times. A token with no letter or digit is the pause marker
/// the voice reads as a silence, not a word.
fn words(alignment: &Alignment) -> Vec<Word> {
    let mut words = Vec::new();
    let mut current: Option<Word> = None;
    let timed = alignment.characters.iter().zip(&alignment.start_seconds).zip(&alignment.end_seconds);
    for ((character, &start), &end) in timed {
        if character.trim().is_empty() {
            words.extend(current.take());
            continue;
        }
        let word = current.get_or_insert_with(|| Word { text: String::new(), start, end });
        word.text.push_str(character);
        word.end = end;
    }
    words.extend(current);
    words.retain(|word| word.text.chars().any(char::is_alphanumeric));
    words
}

/// A phrase as one line, or as two lines whose longer one is as short as it can be.
fn subtitle(phrase: &[Word], offset: f32) -> Subtitle {
    let texts: Vec<&str> = phrase.iter().map(|w| w.text.as_str()).collect();
    let whole = texts.join(" ");
    let lines = if whole.chars().count() <= LINE_CHARACTERS {
        vec![whole]
    } else {
        let split = (1..texts.len())
            .min_by_key(|&at| texts[..at].join(" ").chars().count().max(texts[at..].join(" ").chars().count()))
            .unwrap_or(1);
        vec![texts[..split].join(" "), texts[split..].join(" ")]
    };
    Subtitle { start: offset + phrase[0].start, end: offset + phrase[phrase.len() - 1].end, lines }
}

/// The phrase on screen at the frame's time: white text on a dark box per line, centered
/// at the bottom of the frame.
pub fn draw_subtitle<'a>(subtitles: &'a [Subtitle], frame: &mut Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let t = frame.seconds();
    let Some(subtitle) = subtitles.iter().find(|s| s.start <= t && t < s.end) else {
        return Svgr::empty();
    };
    let font = FontQuery { family: TEXT, size: FONT_SIZE, weight: 500, ..Default::default() };
    let first_baseline = LAST_BASELINE - LINE_STEP * (subtitle.lines.len() - 1) as f32;
    let lines: Vec<Svgr> = subtitle
        .lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let width = frame.text_width(ctx, font, line).unwrap_or(line.len() * 24) as f32 + 2.0 * BOX_PADDING;
            let baseline = first_baseline + LINE_STEP * index as f32;
            fframes::svgr!(<g>
                <rect x={960.0 - width / 2.0} y={baseline - 42.0} width={width} height={BOX_HEIGHT} rx="10" fill="#0b1f14" opacity="0.8" />
                <text x="960" y={baseline} text-anchor="middle" font-family={TEXT} font-weight="500" font-size={FONT_SIZE} fill="#ffffff">{line.as_str()}</text>
            </g>)
        })
        .collect();
    fframes::svgr!(<g>{lines}</g>)
}
