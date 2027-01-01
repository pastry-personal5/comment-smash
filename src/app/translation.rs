//! Translates confirmed captions into Korean with a text model, one caption at a time.
//!
//! Nothing here can delay a caption: the session waits for no translation, and gives up on the
//! earliest ones when they fall behind.

use std::collections::BTreeSet;
use std::fmt::Write;
use std::future::pending;
use std::sync::Arc;
use std::time::Duration;

use tokio::time::{Instant, timeout};

use super::name_checking::TextModel;
use super::session::Pending;
use super::settings::{self, TRANSLATION_MODEL};
use super::status::Reporter;
use crate::domain::captions::Caption;
use crate::domain::corrections::Rules;
use crate::domain::roster::MatchRoster;
use crate::domain::session::{Check, Checks, Translation, Translations};
use crate::domain::status::{Feature, Problem, RequestFailure, Response};
use crate::domain::translation::{Named, Rejection, checked, named, terms};

/// Long enough for oMLX to load the model.
const FIRST_DEADLINE: Duration = Duration::from_secs(60);
const DEADLINE: Duration = Duration::from_secs(5);
const MOST_WAITING: usize = 5;

/// The match that the captions are about.
#[derive(Debug, Clone)]
pub struct Game {
    pub clubs: [String; 2],
    /// `None` if the match list did not give one.
    pub competition: Option<&'static str>,
}

/// What a session needs to translate. Fixed at Start.
#[derive(Debug, Clone)]
pub struct Translating {
    /// Waits for each name check and translates the corrected English.
    pub after_correction: bool,
    pub settings: settings::Translation,
    pub game: Option<Game>,
    /// The full squads, with the viewer's Korean spellings. `None` if they were not ready.
    pub roster: Option<MatchRoster>,
    /// The viewer's entries.
    pub rules: Arc<Rules>,
}

/// One request to the model.
#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub model: &'static str,
    pub prompt: String,
    pub settings: settings::Translation,
}

pub struct Reply {
    pub text: String,
    pub tokens: u32,
    /// How long the model wrote. Zero if it did not say.
    pub generating: Duration,
}

/// The prompt that worked best with Hy-MT3 in P1-M20. The spellings are of names and football terms.
pub fn prompt(
    caption: &str,
    earlier: &[Arc<str>],
    spellings: &[(&str, &str)],
    game: Option<&Game>,
) -> String {
    let mut prompt = String::new();
    if !spellings.is_empty() {
        prompt.push_str("Reference the following translations:\n");
        for (name, korean) in spellings {
            let _ = writeln!(prompt, "{name} translates to {korean}");
        }
        prompt.push('\n');
    }
    prompt.push_str("[Background Information]\nThis is live TV commentary of a ");
    if let Some(competition) = game.and_then(|game| game.competition) {
        let _ = write!(prompt, "{competition} ");
    }
    prompt.push_str("football match");
    if let Some(Game {
        clubs: [home, away],
        ..
    }) = game
    {
        let _ = write!(prompt, ", {home} against {away}");
    }
    prompt.push('.');
    if !earlier.is_empty() {
        let _ = write!(prompt, " Earlier commentary: {}", earlier.join(" "));
    }
    let _ = write!(
        prompt,
        "\n\nPlease translate the following text into Korean, taking the provided background \
         information into consideration. Use natural Korean football broadcast terms and end every \
         sentence in the polite -습니다 style. Only output the translated result without any \
         additional explanation.\n\n[Source Text]\n{caption}"
    );
    prompt
}

struct Running {
    /// Which caption it is about. `None` for the request that loads the model.
    caption: Option<usize>,
    sent: Instant,
    answer: Pending<Result<Reply, RequestFailure>>,
}

/// The translations of one session.
pub struct Translator {
    model: Arc<dyn TextModel>,
    status: Reporter,
    session: u64,
    options: Translating,
    /// The newest English of each caption. `None` for unconfirmed ones.
    english: Vec<Option<Arc<str>>>,
    /// Captions whose name check is not finished.
    unsettled: BTreeSet<usize>,
    waiting: BTreeSet<usize>,
    running: Option<Running>,
    translations: Translations,
}

impl Translator {
    pub fn new(
        model: Arc<dyn TextModel>,
        status: Reporter,
        session: u64,
        options: Translating,
    ) -> Self {
        let mut translator = Self {
            model,
            status,
            session,
            options,
            english: Vec::new(),
            unsettled: BTreeSet::new(),
            waiting: BTreeSet::new(),
            running: None,
            translations: Translations::default(),
        };
        // Loads the model, so that the first caption does not wait for it.
        translator.ask(None, "Kickoff.", &Named::default(), &[]);
        translator
    }

    pub fn translations(&self) -> &Translations {
        &self.translations
    }

    /// Takes in the captions and name checks that are new since the last call.
    pub fn note(&mut self, captions: &[Caption], checks: Option<&Checks>) {
        for (index, caption) in captions.iter().enumerate().skip(self.english.len()) {
            let english = caption.confirmed.then(|| caption.text.clone());
            self.english.push(english);
            self.translations.list.push(if caption.confirmed {
                self.unsettled.insert(index);
                Translation::Waiting
            } else {
                Translation::NotConfirmed
            });
        }
        for index in std::mem::take(&mut self.unsettled) {
            let check = checks.and_then(|checks| checks.list.get(index));
            // The viewer's corrections need no waiting.
            if let Some(fix) = checks.and_then(|checks| checks.fix(index)) {
                self.english[index] = Some(fix.text.clone());
            }
            match check.filter(|_| self.options.after_correction) {
                Some(Check::Waiting) => _ = self.unsettled.insert(index),
                Some(Check::NotChecked | Check::NotConfirmed) => {
                    self.give_up(index, Problem::TranslationUnchecked);
                }
                Some(Check::Corrected(corrected)) => {
                    self.english[index] = Some(corrected.text.clone());
                    self.queue(index);
                }
                Some(Check::Kept) | None => self.queue(index),
            }
        }
    }

    /// Waits for the running translation and applies it. Forever, if there is none.
    pub async fn next(&mut self) {
        let answer = match &mut self.running {
            Some(running) => running.answer.as_mut().await,
            None => pending().await,
        };
        if let Some(running) = self.running.take() {
            self.apply(&running, answer);
        }
        self.ask_next();
    }

    /// Gives up on what is left when the session ends. That is not a problem.
    pub fn finish(&mut self) {
        self.running = None;
        self.waiting.clear();
        self.unsettled.clear();
        for translation in &mut self.translations.list {
            if *translation == Translation::Waiting {
                *translation = Translation::Unavailable;
            }
        }
    }

    fn queue(&mut self, index: usize) {
        self.waiting.insert(index);
        self.ask_next();
        if self.waiting.len() > MOST_WAITING
            && let Some(earliest) = self.waiting.pop_first()
        {
            self.give_up(earliest, Problem::TranslationsBehind);
        }
    }

    fn give_up(&mut self, index: usize, problem: Problem) {
        self.translations.list[index] = Translation::Unavailable;
        self.status.problem(problem);
    }

    fn ask_next(&mut self) {
        if self.running.is_some() {
            return;
        }
        let Some(index) = self.waiting.pop_first() else {
            return;
        };
        let Some(text) = self.english[index].clone() else {
            return;
        };
        let before = self.english[..index].iter().rev().flatten();
        let most = self.options.settings.context_captions;
        let mut earlier: Vec<_> = before.take(most).cloned().collect();
        earlier.reverse();
        let (roster, rules) = (self.options.roster.clone(), self.options.rules.clone());
        let named = names_in(&text, roster.as_ref(), &rules);
        self.ask(Some(index), &text, &named, &earlier);
    }

    fn ask(&mut self, caption: Option<usize>, text: &str, named: &Named, earlier: &[Arc<str>]) {
        let game = self.options.game.as_ref();
        let names = named.spellings.iter().copied();
        let own = |term: &str| {
            names
                .clone()
                .any(|(name, _)| name.eq_ignore_ascii_case(term))
        };
        let terms = terms(text).filter(|(term, _)| !own(term));
        let spellings: Vec<_> = names.clone().chain(terms).collect();
        let answer = self.model.translate(Question {
            model: TRANSLATION_MODEL,
            prompt: prompt(text, earlier, &spellings, game),
            settings: self.options.settings.clone(),
        });
        let deadline = caption.map_or(FIRST_DEADLINE, |_| DEADLINE);
        self.running = Some(Running {
            caption,
            sent: Instant::now(),
            answer: Box::pin(async move {
                let answer = timeout(deadline, answer).await;
                answer.unwrap_or(Err(RequestFailure::TimedOut))
            }),
        });
    }

    fn apply(&mut self, running: &Running, answer: Result<Reply, RequestFailure>) {
        let took = running.sent.elapsed();
        self.translations.model_missing = matches!(answer, Err(RequestFailure::ModelMissing));
        if let Ok(reply) = &answer {
            let response = Response::text(took, reply.tokens, reply.generating);
            self.status.response(Feature::Translation, response);
        }
        let mut result = match &answer {
            Ok(_) => "Korean".to_owned(),
            Err(failure) => format!("{failure:?}"),
        };
        match (running.caption, answer) {
            (None, Ok(_)) => {}
            (None, Err(failure)) => self.status.problem(Problem::TranslationNotReady(failure)),
            (Some(index), Err(failure)) => {
                self.give_up(index, Problem::TranslationFailed(failure));
            }
            (Some(index), Ok(reply)) => match self.checked(index, &reply.text) {
                Ok(korean) => {
                    self.translations.list[index] =
                        Translation::Korean(self.options.rules.correct_korean(&korean));
                }
                Err(rejection) => {
                    result = format!("{rejection:?}");
                    self.give_up(index, Problem::TranslationRejected);
                }
            },
        }
        tracing::info!(
            session_id = self.session,
            caption = running.caption,
            after_correction = self.options.after_correction,
            duration_ms = took.as_millis() as u64,
            result,
            "translation"
        );
    }

    fn checked(&self, index: usize, reply: &str) -> Result<String, Rejection> {
        let roster = self.options.roster.as_ref();
        let text = self.english[index].as_deref().unwrap_or_default();
        let named = names_in(text, roster, &self.options.rules);
        checked(reply, &named, roster)
    }
}

/// The names in one caption, with the viewer's own spellings.
fn names_in<'a>(text: &'a str, roster: Option<&'a MatchRoster>, rules: &'a Rules) -> Named<'a> {
    let mut named = roster.map_or_else(Named::default, |roster| named(text, roster));
    named.add_own(text, rules.spellings(text));
    named
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::app::name_checking::tests::Script;
    use crate::app::status::{Status, tests::Silent};
    use crate::domain::names::Corrected;
    use crate::domain::status::Kind;
    use crate::domain::translation::tests::squads;

    pub fn translating(after_correction: bool) -> Translating {
        Translating {
            after_correction,
            settings: settings::Translation::default(),
            game: Some(Game {
                clubs: ["Arsenal".into(), "Everton".into()],
                competition: Some("FA Cup"),
            }),
            roster: Some(squads()),
            rules: Arc::default(),
        }
    }

    fn translator(script: &Arc<Script>, options: Translating) -> (Translator, Status) {
        let (status, reporter) = Status::new(Arc::new(Silent));
        (
            Translator::new(script.clone(), reporter, 1, options),
            status,
        )
    }

    /// A question mark makes a caption unconfirmed.
    fn captions(texts: &[&str]) -> Vec<Caption> {
        let caption = |text: &&str| Caption {
            start: 0,
            text: (*text).into(),
            confirmed: !text.contains('?'),
            gap_before: None,
        };
        texts.iter().map(caption).collect()
    }

    fn checks(list: &[Check]) -> Checks {
        Checks {
            list: list.to_vec(),
            fixes: Vec::new(),
            model_missing: false,
        }
    }

    fn corrected(text: &str) -> Check {
        Check::Corrected(Corrected {
            text: text.into(),
            names: Arc::new([]),
        })
    }

    async fn run(translator: &mut Translator, millis: u64) {
        let _ = timeout(Duration::from_millis(millis), async {
            loop {
                translator.next().await;
            }
        })
        .await;
    }

    fn shown(translator: &Translator) -> Vec<String> {
        let list = translator.translations.list.iter();
        let shown = list.map(|translation| match translation {
            Translation::Korean(korean) => korean.text.to_string(),
            other => format!("{other:?}"),
        });
        shown.collect()
    }

    /// The source text of each prompt.
    fn sources(script: &Script) -> Vec<String> {
        let asked = script.translated.lock().unwrap();
        let source = |q: &Question| q.prompt.split("[Source Text]\n").nth(1).unwrap().into();
        asked.iter().map(source).collect()
    }

    fn replies(script: &Script, replies: &[(u64, Result<&str, RequestFailure>)]) {
        let replies = replies
            .iter()
            .map(|(after, r)| (*after, r.map(String::from)));
        script.korean.lock().unwrap().extend(replies);
    }

    #[test]
    fn the_prompt_leaves_out_what_is_not_known() {
        let game = Game {
            clubs: ["Aston Villa".into(), "Leeds United".into()],
            competition: Some("Premier League"),
        };
        let full = prompt(
            "Barkley shoots.",
            &["One.".into(), "Two.".into()],
            &[("Barkley", "바클리")],
            Some(&game),
        );
        assert!(full.starts_with(
            "Reference the following translations:\nBarkley translates to 바클리\n\n\
             [Background Information]\nThis is live TV commentary of a Premier League football \
             match, Aston Villa against Leeds United. Earlier commentary: One. Two.\n\nPlease"
        ));
        assert!(full.ends_with("\n\n[Source Text]\nBarkley shoots."));
        let bare = prompt("Goal!", &[], &[], None);
        assert!(bare.starts_with(
            "[Background Information]\nThis is live TV commentary of a football match.\n\nPlease"
        ));
    }

    #[tokio::test(start_paused = true)]
    async fn the_original_english_goes_out_at_once_with_only_its_own_names() {
        let script = Arc::new(Script::default());
        let (mut translator, mut status) = translator(&script, translating(false));
        run(&mut translator, 10).await;
        let list = captions(&[
            "One",
            "Saka runs",
            "Unclear?",
            "Three",
            "Four",
            "Rice swings it in",
        ]);
        // The checks do not matter in this mode.
        let waiting = checks(&vec![Check::Waiting; 6]);
        translator.note(&list, Some(&waiting));
        run(&mut translator, 5_000).await;
        assert_eq!(translator.translations.list[2], Translation::NotConfirmed);
        assert_eq!(
            sources(&script),
            ["One", "Saka runs", "Three", "Four", "Rice swings it in"]
        );
        let last = script.translated.lock().unwrap().last().unwrap().clone();
        assert!(
            last.prompt
                .contains("a FA Cup football match, Arsenal against Everton.")
        );
        assert!(last.prompt.contains("Rice translates to 라이스"));
        assert!(
            last.prompt
                .contains("swings it in translates to 크로스를 올립니다")
        );
        // Three earlier captions, in order, in English only and without their names.
        assert!(
            last.prompt
                .contains("Earlier commentary: Saka runs Three Four\n")
        );
        assert!(!last.prompt.contains("사카") && !last.prompt.contains("골이 들어갑니다"));
        assert_eq!(last.settings, settings::Translation::default());
        status.collect();
        assert_eq!(status.problems.new, 0);
        assert_eq!(
            status.translation.latest(),
            Some(Duration::from_millis(100))
        );
    }

    #[tokio::test(start_paused = true)]
    async fn after_correction_waits_for_each_check_and_uses_its_result() {
        let script = Arc::new(Script::default());
        let (mut translator, mut status) = translator(&script, translating(true));
        run(&mut translator, 10).await;
        let list = captions(&["Sucker runs", "Kept", "Failed", "What a save"]);
        // The last one has no doubtful name, so it is ready before the others.
        let mut done = checks(&[Check::Waiting, Check::Waiting, Check::Waiting, Check::Kept]);
        translator.note(&list, Some(&done));
        run(&mut translator, 1000).await;
        let korean = "골이 들어갑니다.";
        assert_eq!(
            shown(&translator),
            ["Waiting", "Waiting", "Waiting", korean]
        );
        done.list[..3].clone_from_slice(&[corrected("Saka runs"), Check::Kept, Check::NotChecked]);
        translator.note(&list, Some(&done));
        run(&mut translator, 1000).await;
        assert_eq!(shown(&translator), [korean, korean, "Unavailable", korean]);
        assert_eq!(sources(&script), ["What a save", "Saka runs", "Kept"]);
        let asked = script.translated.lock().unwrap();
        // The corrected English is context too.
        assert!(asked[2].prompt.contains("Earlier commentary: Saka runs\n"));
        status.collect();
        assert_eq!(status.problems.count(Kind::NoKorean), 1);
        assert_eq!(status.problems.count(Kind::Failed), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_slow_or_rejected_reply_affects_only_its_caption() {
        let script = Arc::new(Script::default());
        replies(
            &script,
            &[
                (100, Err(RequestFailure::Suppressed)),
                (60_000, Ok("늦었습니다")),
                (100, Ok("사카가 찹니다")),
                (100, Ok("quite 좋습니다")),
                (100, Ok("라이스입니다")),
            ],
        );
        let (mut translator, mut status) = translator(&script, translating(false));
        translator.note(&captions(&["One", "Two", "Three", "Four", "Rice"]), None);
        run(&mut translator, 10_000).await;
        let no = "Unavailable";
        assert_eq!(shown(&translator), [no, no, no, no, "라이스"]);
        status.collect();
        assert_eq!(status.problems.count(Kind::NoKorean), 4);
        assert_eq!(status.problems.count(Kind::Failed), 4);
    }

    #[tokio::test(start_paused = true)]
    async fn the_earliest_waiting_caption_gives_way() {
        // The model is still loading, so every caption waits.
        let script = Arc::new(Script {
            loads_in: 30_000,
            ..Script::default()
        });
        let (mut translator, mut status) = translator(&script, translating(false));
        let texts = ["a", "b", "c", "d", "e", "f", "g"];
        translator.note(&captions(&texts), None);
        run(&mut translator, 29_000).await;
        assert_eq!(
            shown(&translator)[..3],
            ["Unavailable", "Unavailable", "Waiting"]
        );
        run(&mut translator, 3_000).await;
        assert_eq!(shown(&translator)[2..], ["골이 들어갑니다."; 5]);
        assert_eq!(sources(&script), texts[2..]);
        status.collect();
        assert_eq!(status.problems.count(Kind::NoKorean), 2);
        assert_eq!(status.problems.count(Kind::Failed), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn a_session_without_a_match_or_korean_names_still_translates() {
        let script = Arc::new(Script::default());
        let mut options = translating(false);
        options.game = None;
        options.roster = None;
        let (mut translator, _status) = translator(&script, options);
        translator.note(&captions(&["Rice shoots"]), None);
        run(&mut translator, 1000).await;
        assert_eq!(shown(&translator), ["골이 들어갑니다."]);
        // A match sheet has names, but no Korean ones.
        let mut options = translating(false);
        for person in options.roster.iter_mut().flat_map(|r| &mut r.clubs) {
            person
                .people
                .iter_mut()
                .for_each(|person| person.korean = None);
        }
        let (mut translator, _status) = self::translator(&script, options);
        translator.note(&captions(&["Rice shoots"]), None);
        run(&mut translator, 1000).await;
        assert_eq!(shown(&translator), ["골이 들어갑니다."]);
        for question in &*script.translated.lock().unwrap() {
            assert!(!question.prompt.contains("translates to"));
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_missing_model_is_noted_and_the_end_leaves_nothing_waiting() {
        let script = Arc::new(Script {
            is_missing: true,
            ..Script::default()
        });
        let (mut missing, mut status) = translator(&script, translating(false));
        run(&mut missing, 10).await;
        assert!(missing.translations.model_missing);
        status.collect();
        assert_eq!(status.problems.count(Kind::Failed), 1);
        assert_eq!(status.problems.count(Kind::NoKorean), 0);

        let script = Arc::new(Script::default());
        let (mut translator, mut status) = translator(&script, translating(true));
        run(&mut translator, 10).await;
        let done = checks(&[
            Check::Kept,
            Check::Kept,
            Check::Waiting,
            Check::NotConfirmed,
        ]);
        translator.note(&captions(&["a", "b", "c", "d?"]), Some(&done));
        translator.finish();
        let no = "Unavailable";
        assert_eq!(shown(&translator), [no, no, no, "NotConfirmed"]);
        status.collect();
        assert_eq!(status.problems.new, 0);
    }

    #[tokio::test(start_paused = true)]
    async fn entries_of_the_viewer_reach_the_model() {
        use crate::domain::corrections::{Entries, tests::entries};
        let home = entries(
            &[("Sacker", "Saka")],
            &[
                ("Saka", "싸카"),
                ("White", "와이트"),
                ("gaffer", "무뇨스 감독"),
            ],
        );
        let rules = Arc::new(Rules::new(&home, &Entries::default()));
        for after_correction in [false, true] {
            let script = Arc::new(Script::default());
            let korean = [
                "싸카가 슛합니다",
                "와이트입니다",
                "무뇨스 감독입니다",
                "부카요 사카",
            ];
            replies(&script, &korean.map(|korean| (10, Ok(korean))));
            let options = Translating {
                roster: Some(rules.respell(squads())),
                rules: rules.clone(),
                ..translating(after_correction)
            };
            let (mut translator, _status) = translator(&script, options);
            let texts = [
                "Sacker shoots",
                "White now",
                "The gaffer waves",
                "Bukayo Saka waits",
            ];
            let mut checks = checks(&[Check::Kept, Check::Kept, Check::Kept, Check::Kept]);
            checks.fixes = texts.map(|text| rules.correct(text)).to_vec();
            translator.note(&captions(&texts), Some(&checks));
            run(&mut translator, 1000).await;
            // “감독” with the name of a player who was not named is right, because it is an entry.
            assert_eq!(shown(&translator), korean);
            let fixed = [
                "Saka shoots",
                "White now",
                "The gaffer waves",
                "Bukayo Saka waits",
            ];
            assert_eq!(sources(&script), fixed);
            let asked = script.translated.lock().unwrap();
            for (at, line) in [
                (0, "Saka translates to 싸카\n"),
                (1, "White translates to 와이트\n"),
                (2, "gaffer translates to 무뇨스 감독\n"),
                (3, "Bukayo Saka translates to 부카요 사카\n"),
            ] {
                let prompt = &asked[at].prompt;
                assert!(prompt.contains(line), "{prompt}");
                assert_eq!(prompt.matches(" translates to ").count(), 1, "{prompt}");
            }
        }
    }

    #[tokio::test(start_paused = true)]
    async fn korean_words_are_replaced_after_the_reply_is_checked() {
        use crate::domain::corrections::{Entries, tests::entries};
        let script = Arc::new(Script::default());
        // “사카” is nobody in this caption, so only the entry may write it.
        let korean = ["감독이 웃습니다", "사카가 웃습니다"];
        replies(&script, &korean.map(|korean| (10, Ok(korean))));
        let home = entries(&[], &[("감독", "사카")]);
        let options = Translating {
            rules: Arc::new(Rules::new(&home, &Entries::default())),
            roster: Some(squads()),
            ..translating(false)
        };
        let (mut translator, _status) = translator(&script, options);
        translator.note(&captions(&["The gaffer smiles", "He smiles"]), None);
        run(&mut translator, 1000).await;
        assert_eq!(shown(&translator), ["사카가 웃습니다", "Unavailable"]);
        let Translation::Korean(korean) = &translator.translations.list[0] else {
            panic!("not translated")
        };
        let place = korean.names[0].clone();
        assert_eq!(&korean.text[place], "사카");
    }
}
