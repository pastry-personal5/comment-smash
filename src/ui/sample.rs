//! Made-up content that stands in for the session and services until they exist.

/// One caption as each panel shows it.
pub struct Sample {
    pub gap_before: Option<&'static str>,
    pub english: &'static str,
    pub corrected: Corrected,
    pub korean: Option<&'static str>,
}

pub enum Corrected {
    Unchanged,
    /// Changed names are between asterisks.
    Changed(&'static str),
    NotChecked,
}

const fn sample(english: &'static str, corrected: Corrected, korean: &'static str) -> Sample {
    Sample {
        gap_before: None,
        english,
        corrected,
        korean: Some(korean),
    }
}

const SAMPLES: [Sample; 10] = [
    sample(
        "Arsenal win it back in midfield and look to break quickly.",
        Corrected::Unchanged,
        "아스널이 중원에서 공을 되찾아 빠르게 역습을 노립니다.",
    ),
    sample(
        "Marlo carries it forward with options on both sides.",
        Corrected::Changed("*Marlow* carries it forward with options on both sides."),
        "말로가 양쪽에 동료를 두고 공을 몰고 올라갑니다.",
    ),
    sample(
        "He slips it wide to Oakafor, who takes a touch and crosses.",
        Corrected::Changed("He slips it wide to *Okafor*, who takes a touch and crosses."),
        "측면의 오카포에게 내주고, 오카포가 한 번 잡아 크로스를 올립니다.",
    ),
    sample(
        "Headed away at the near post, and Ipswich can breathe again.",
        Corrected::Unchanged,
        "가까운 쪽 골대에서 헤더로 걷어내며 입스위치가 한숨 돌립니다.",
    ),
    Sample {
        gap_before: Some("1.2 s of audio missing"),
        english: "The corner comes in from the right-hand side.",
        corrected: Corrected::NotChecked,
        korean: Some("오른쪽에서 코너킥이 올라옵니다."),
    },
    sample(
        "Good hands from the goalkeeper under a lot of pressure there.",
        Corrected::Unchanged,
        "골키퍼가 강한 압박 속에서도 안정적으로 잡아냅니다.",
    ),
    Sample {
        gap_before: None,
        english: "Ipswich take their time now, happy to slow the game down.",
        corrected: Corrected::Unchanged,
        korean: None,
    },
    sample(
        "A long ball over the top, and Hartlee is onside!",
        Corrected::Changed("A long ball over the top, and *Hartley* is onside!"),
        "수비 뒤로 길게 넘긴 공, 하틀리는 온사이드입니다!",
    ),
    sample(
        "He shoots early, and it flashes just wide of the far post.",
        Corrected::Unchanged,
        "빠르게 슈팅했지만 먼 쪽 골대를 살짝 벗어납니다.",
    ),
    sample(
        "What a chance that was. The manager cannot believe it.",
        Corrected::Unchanged,
        "정말 좋은 기회였습니다. 감독도 믿기지 않는 표정입니다.",
    ),
];

const SECONDS_PER_CAPTION: u32 = 2;
/// The sample commentary repeats, then falls silent.
const MOST_CAPTIONS: usize = 60;

pub fn caption(index: usize) -> &'static Sample {
    &SAMPLES[index % SAMPLES.len()]
}

pub fn started_at(index: usize) -> u32 {
    index as u32 * SECONDS_PER_CAPTION
}

pub fn confirmed_after(elapsed: u32) -> usize {
    ((elapsed / SECONDS_PER_CAPTION) as usize).min(MOST_CAPTIONS)
}

/// The first half of the next caption, as if it were still being spoken.
pub fn provisional_after(elapsed: u32) -> Option<String> {
    let index = confirmed_after(elapsed);
    if index == MOST_CAPTIONS {
        return None;
    }
    let words: Vec<_> = caption(index).english.split(' ').collect();
    Some(words[..words.len() / 2].join(" "))
}

/// The made-up time of day at launch, in seconds: 16:24:10.
pub const CLOCK: u32 = 16 * 3600 + 24 * 60 + 10;

pub const CLUBS: &str = "Arsenal – Ipswich";

pub const RESPONSE_TIMES: [[&str; 4]; 3] = [
    ["0.24 s", "0.25 s", "0.24 s", "0.26 s"],
    ["0.61 s", "0.58 s", "0.60 s", "0.57 s"],
    ["0.52 s", "0.50 s", "0.51 s", "0.53 s"],
];
pub const SPEEDS: [&str; 3] = ["24× real", "48 tok/s", "62 tok/s"];

pub const LINEUPS: [(&str, &str, &[&str], &str); 2] = [
    (
        "Arsenal",
        "4-2-3-1",
        &[
            "Whitcombe",
            "Lindqvist, Adair, Moreau, Pell",
            "Marlow, Santoro",
            "Okafor, Brandt, Hale",
            "Hartley",
        ],
        "Quill, Vance, Osei, Romero, Tate",
    ),
    (
        "Ipswich",
        "4-4-2",
        &[
            "Fenwick",
            "Doyle, Karlsen, Abbey, Nunn",
            "Rowe, Castell, Ito, Griggs",
            "Mbeki, Sallow",
        ],
        "Crane, Dunmore, Pike, Yorke, Zeller",
    ),
];
pub const EVENTS: [[&str; 2]; 6] = [
    ["67′", "Substitution, Ipswich: Pike on for Griggs"],
    ["61′", "Goal, Arsenal: Hartley"],
    ["58′", "VAR decision, Ipswich: goal cancelled"],
    ["44′", "Yellow card, Ipswich: Castell"],
    ["31′", "Missed penalty, Arsenal: Brandt"],
    ["12′", "Yellow card, Arsenal: Santoro"],
];
pub const STATISTICS: [[&str; 3]; 12] = [
    ["Possession", "58%", "42%"],
    ["Expected goals", "1.42", "0.61"],
    ["Shots", "13", "7"],
    ["Shots on target", "5", "2"],
    ["Big chances", "3", "1"],
    ["Corners", "6", "3"],
    ["Offsides", "2", "1"],
    ["Fouls", "8", "11"],
    ["Yellow cards", "1", "1"],
    ["Red cards", "0", "0"],
    ["Passes", "431", "302"],
    ["Saves", "2", "4"],
];
/// Position, club, played, goal difference and points. The match's clubs are flagged.
pub const TABLE: [([&str; 5], bool); 6] = [
    (["1", "Northbridge", "19", "+24", "43"], false),
    (["2", "Arsenal", "19", "+21", "41"], true),
    (["3", "Eastmoor", "19", "+15", "37"], false),
    (["16", "Millhaven", "19", "−11", "18"], false),
    (["17", "Ipswich", "19", "−14", "17"], true),
    (["18", "Stonewick", "19", "−19", "13"], false),
];
pub const FORM: [[&str; 2]; 5] = [
    ["Arsenal, last five", "Won, Won, Drawn, Won, Lost"],
    ["Ipswich, last five", "Lost, Drawn, Won, Lost, Drawn"],
    ["Last season", "Arsenal 2 – 0 Ipswich"],
    ["Last season", "Ipswich 1 – 1 Arsenal"],
    ["Two seasons ago", "Arsenal 3 – 1 Ipswich"],
];
pub const DETAILS: [[&str; 2]; 4] = [
    ["Competition", "Premier League, round 20"],
    ["Venue", "Sample Stadium"],
    ["Referee", "A. Sample"],
    ["Weather", "Light rain, 7 °C"],
];
pub const POSTS: [[&str; 3]; 4] = [
    [
        "16:23",
        "67 min",
        "Ipswich make their first change of the afternoon.",
    ],
    [
        "16:17",
        "Key event: goal",
        "Arsenal lead. A sample post, not text from the Guardian.",
    ],
    [
        "16:14",
        "58 min",
        "A long check, and the goal does not stand.",
    ],
    ["16:02", "Second half", "Off we go again."],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_arrive_over_time_then_stop() {
        assert_eq!(confirmed_after(0), 0);
        assert_eq!(confirmed_after(5), 2);
        assert_eq!(
            provisional_after(0).as_deref(),
            Some("Arsenal win it back in")
        );
        assert_eq!(confirmed_after(100_000), MOST_CAPTIONS);
        assert_eq!(provisional_after(100_000), None);
    }
}
