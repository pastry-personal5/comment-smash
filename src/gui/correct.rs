use crate::credentials::{CREDENTIAL_ID, KeyResolver};
use alt_ai::{
    Client, ConnectorConfig, CredentialRef, FinalStatus, Limits, Message, OmlxConfig, OmlxOptions,
    Part, Profile, ProviderOptions, Request, Role,
};
use std::{sync::Arc, time::Duration};

const MODEL: &str = "Qwen4-35B-A3B-oQ6e-mtp";
/// How closely replacement words must resemble the recognized ones.
pub const MIN_SIMILARITY: f32 = 0.4;
/// A wrong player misleads more than a wrong word, so match sheet names need a closer match.
const MIN_NAME_SIMILARITY: f32 = 0.55;
/// The recognizer can loop one phrase for thousands of words. Leave those captions alone.
const MAX_CAPTION_BYTES: usize = 2_000;

const INSTRUCTIONS: &str = "You correct live speech recognition of English football commentary.
Rewrite the segment as the commentator most likely said it. Fix misheard words, wrong or misspelled names, grammar broken by recognition, punctuation, capitals and sentence breaks. Use the previous captions and the match sheet as context.
Keep the commentator's own wording, order and informal style. Do not summarize, explain, or add anything that was not said. Use a name from the match sheet only where the segment has a similar-sounding word. If a passage makes no sense and you cannot tell what was said, leave it as it is.
Reply with only the corrected segment.

Match sheet:
";

/// Returns the caption with recognition errors corrected.
pub async fn run(
    roster: Arc<[String]>,
    previous: String,
    caption: String,
) -> Result<String, String> {
    if caption.trim().is_empty() || caption.len() > MAX_CAPTION_BYTES {
        return Ok(caption);
    }
    let client = Client::with_credentials(Arc::new(KeyResolver::load()?));
    let mut limits = Limits::default();
    limits.wall_time.default = Duration::from_secs(15);
    let profile = Profile {
        id: "comment-smash-correction".into(),
        revision: 1,
        model: MODEL.into(),
        config: ConnectorConfig::Omlx(OmlxConfig {
            credential: Some(CredentialRef(CREDENTIAL_ID.into())),
            ..OmlxConfig::default()
        }),
        limits,
    };
    let mut options = OmlxOptions::default();
    options.temperature = Some(0.0);
    options.max_tokens = Some(1_000);
    let message = |role, text| Message {
        role,
        parts: vec![Part::Text(text)],
    };
    let request = Request {
        messages: vec![
            message(Role::System, INSTRUCTIONS.to_owned() + &roster.join("\n")),
            message(
                Role::User,
                format!("Previous captions (context only):\n{previous}\n\nSegment:\n{caption}"),
            ),
        ],
        options: ProviderOptions::Omlx(options),
        ..Request::default()
    };
    let operation = client
        .run(profile, request)
        .await
        .map_err(|e| e.to_string())?;
    let outcome = operation.result().await;
    if outcome.status != FinalStatus::Completed {
        return Err(format!("{:?}: {:?}", outcome.status, outcome.diagnostics));
    }
    Ok(merge(&caption, &outcome.text, &roster))
}

/// Takes the model's punctuation and spelling, and its word changes that sound like the original.
fn merge(original: &str, proposed: &str, roster: &[String]) -> String {
    let old: Vec<_> = original.split_whitespace().collect();
    let new: Vec<_> = proposed.split_whitespace().collect();
    let key = |word: &&str| match fold(word) {
        letters if letters.is_empty() => word.to_string(),
        letters => letters,
    };
    let old_keys: Vec<_> = old.iter().map(key).collect();
    let new_keys: Vec<_> = new.iter().map(key).collect();

    // Longest common subsequence of the remaining words from each pair of positions.
    let mut common = vec![vec![0_u16; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old_keys[i] == new_keys[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }

    let mut result: Vec<&str> = Vec::with_capacity(new.len());
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        let (from, to) = (i, j);
        while (i < old.len() || j < new.len())
            && !(i < old.len() && j < new.len() && old_keys[i] == new_keys[j])
        {
            if j == new.len() || (i < old.len() && common[i + 1][j] >= common[i][j + 1]) {
                i += 1;
            } else {
                j += 1;
            }
        }
        let (before, after) = (&old[from..i], &new[to..j]);
        result.extend(if plausible(before, after, roster) {
            after
        } else {
            before
        });
        if i < old.len() && j < new.len() {
            result.push(new[j]);
            i += 1;
            j += 1;
        }
    }
    result.join(" ")
}

fn plausible(before: &[&str], after: &[&str], roster: &[String]) -> bool {
    if before.is_empty() {
        // Allow a dropped short word such as "a" or "to".
        return matches!(after, [word] if word.len() <= 4 && word.chars().all(|c| c.is_ascii_lowercase()));
    }
    if after.is_empty() {
        return before.len() == 1;
    }
    let names_someone = after.iter().any(|word| {
        word.starts_with(char::is_uppercase)
            && roster
                .iter()
                .flat_map(|name| name.split_whitespace())
                .any(|part| fold(part) == fold(word.trim_end_matches("'s")))
    });
    let required = if names_someone {
        MIN_NAME_SIMILARITY
    } else {
        MIN_SIMILARITY
    };
    similarity(&before.concat(), &after.concat()) >= required
}

pub fn similarity(a: &str, b: &str) -> f32 {
    let (a, b) = (sound(a), sound(b));
    let consonants = |s: &str| s.replace(['a', 'e', 'i', 'o', 'u', 'y'], "");
    (closeness(&a, &b) + closeness(&consonants(&a), &consonants(&b))) / 2.0
}

/// Spells letters that sound the same in one way, so "Cirksi" resembles "Zirkzee".
fn sound(text: &str) -> String {
    let letters = fold(text).replace("ph", "f").replace('z', "s");
    let mut next = letters.chars().skip(1);
    letters
        .chars()
        .map(|letter| match (letter, next.next()) {
            ('c', Some('e' | 'i' | 'y')) => 's',
            ('c', _) => 'k',
            _ => letter,
        })
        .collect()
}

/// One minus the edit distance divided by the longer length. Inputs are ASCII from `sound`.
fn closeness(a: &str, b: &str) -> f32 {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.bytes().enumerate() {
            let substitute = diagonal + usize::from(x != y);
            diagonal = row[j + 1];
            row[j + 1] = substitute.min(diagonal + 1).min(row[j] + 1);
        }
    }
    let longest = a.len().max(b.len());
    if longest == 0 {
        return 0.0; // Nothing to compare, for example two numbers.
    }
    1.0 - row[b.len()] as f32 / longest as f32
}

/// Lowercase ASCII letters only.
// shortcut: covers the accents common in European names, extend it when a roster needs more.
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| match c {
            'a'..='z' => Some(c),
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ą' => Some('a'),
            'ç' | 'ć' | 'č' => Some('c'),
            'é' | 'è' | 'ê' | 'ë' | 'ę' | 'ě' => Some('e'),
            'í' | 'ì' | 'î' | 'ï' | 'ı' => Some('i'),
            'ñ' | 'ń' | 'ň' => Some('n'),
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' => Some('o'),
            'š' | 'ś' | 'ş' => Some('s'),
            'ú' | 'ù' | 'û' | 'ü' | 'ů' => Some('u'),
            'ý' | 'ÿ' => Some('y'),
            'ž' | 'ź' | 'ż' => Some('z'),
            'đ' => Some('d'),
            'ğ' => Some('g'),
            'ł' => Some('l'),
            'ř' => Some('r'),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn merged(original: &str, proposed: &str) -> String {
        let roster = [
            "Erling Haaland",
            "Matty Cash",
            "Dan Burn",
            "Benjamin Šeško",
            "Savinho",
            "Joshua Zirkzee",
            "Bryan Mbeumo",
        ]
        .map(String::from);
        merge(original, proposed, &roster)
    }

    #[test]
    fn accepts_words_that_sound_alike_and_new_punctuation() {
        for (original, proposed) in [
            (
                " harland shoots Matthew Cashman blocks",
                "Haaland shoots. Matty Cash blocks.",
            ),
            ("Danbury. She's there", "Dan Burn. He's there"),
            ("Sesko's free kick", "Šeško's free kick"),
            ("away from Cirksi.", "away from Zirkzee."),
            ("They want turn around", "They want a turnaround"),
        ] {
            assert_eq!(merged(original, proposed), proposed);
        }
    }

    #[test]
    fn keeps_the_original_where_the_model_invents_words() {
        for (original, proposed) in [
            ("Open for ball.", "One-nil, Newcastle."),
            ("somebody shoots", "Savinho shoots"),
            ("finds Menou", "finds Mbeumo"),
            ("It is 2 1 now", "It is 3 1 now"),
            ("He shoots", "He shoots and it is a goal"),
            ("a long pass into the box", "a box"),
            ("What a save", ""),
        ] {
            assert_eq!(merged(original, proposed), original);
        }
    }

    #[test]
    fn judges_each_change_separately() {
        assert_eq!(
            merged(
                "Harland to somebody, good safe",
                "Haaland to Savinho, good save"
            ),
            "Haaland to somebody, good save"
        );
    }
}
