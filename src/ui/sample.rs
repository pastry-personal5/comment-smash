//! Made-up content for the panels whose features do not exist yet.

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_arrive_over_time_then_stop() {
        assert_eq!(confirmed_after(0), 0);
        assert_eq!(confirmed_after(5), 2);
        assert_eq!(confirmed_after(100_000), MOST_CAPTIONS);
    }
}
