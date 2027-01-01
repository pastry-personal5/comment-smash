//! Checks the names in confirmed captions with a text model, one caption at a time.
//!
//! Nothing here can delay a caption: the session waits for no check, and gives up on the oldest
//! ones when they fall behind.

use std::collections::VecDeque;
use std::fmt::Write;
use std::future::pending;
use std::sync::Arc;
use std::time::Duration;

use tokio::time::{Instant, timeout};

use super::session::Pending;
use super::status::Reporter;
use super::translation::{Question, Reply};
use crate::domain::captions::Caption;
use crate::domain::corrections::Rules;
use crate::domain::names::{Corrected, Fix, Names};
use crate::domain::roster::MatchRoster;
use crate::domain::session::{Check, Checks};
use crate::domain::status::{Feature, Problem, RequestFailure, Response};

/// Long enough for oMLX to load the model.
const FIRST_DEADLINE: Duration = Duration::from_secs(60);
const DEADLINE: Duration = Duration::from_secs(5);
const MOST_WAITING: usize = 5;

const INSTRUCTIONS: &str = "You find misheard names in live speech recognition of English football commentary.
The names below are the players and managers in this match. Speech recognition often writes such a name as another name, or as ordinary words that sound like it.
Reply with a JSON list. For each misheard name in the caption, give the exact words of the caption and the name from the list that they sound like: [{\"heard\": \"...\", \"name\": \"...\"}]
Leave out names that are already right, words that are not a name, and names that sound like nobody on the list. If nothing was misheard, reply [].

Names:";

pub fn instructions(roster: &MatchRoster) -> String {
    let mut instructions = INSTRUCTIONS.to_owned();
    for person in roster.people() {
        let _ = write!(instructions, "\n{}", person.name);
    }
    instructions
}

pub struct Answer {
    pub fixes: Vec<Fix>,
    pub tokens: u32,
    /// How long the model wrote. Zero if it did not say.
    pub generating: Duration,
}

pub trait TextModel: Send + Sync {
    /// Asks for the misheard names in a caption. Dropping the answer cancels the request.
    fn find_names(
        &self,
        model: &str,
        instructions: &str,
        caption: &str,
    ) -> Pending<Result<Answer, RequestFailure>>;

    /// Asks for a translation. Dropping the reply cancels the request.
    fn translate(&self, question: Question) -> Pending<Result<Reply, RequestFailure>>;
}

/// What a session needs to check names. The model is fixed at Start.
pub struct NameChecking {
    pub model: String,
    pub roster: MatchRoster,
}

struct Running {
    /// Which caption it is about. `None` for the request that loads the model.
    caption: Option<usize>,
    /// After the viewer's corrections, which stay.
    text: Corrected,
    /// The roster it started with.
    roster: Arc<MatchRoster>,
    sent: Instant,
    answer: Pending<Result<Answer, RequestFailure>>,
}

fn unchanged(text: Arc<str>) -> Corrected {
    Corrected {
        text,
        names: [].into(),
    }
}

/// The checks of one session, and the viewer's own corrections, which need no model.
pub struct Checker {
    model: Arc<dyn TextModel>,
    status: Reporter,
    session: u64,
    rules: Arc<Rules>,
    /// The model and the roster. `None` if only the viewer's corrections are used.
    names: Option<(String, Arc<MatchRoster>)>,
    /// Each caption after the viewer's corrections.
    waiting: VecDeque<(usize, Corrected)>,
    running: Option<Running>,
    checks: Checks,
}

impl Checker {
    pub fn new(
        model: Arc<dyn TextModel>,
        status: Reporter,
        session: u64,
        names: Option<NameChecking>,
        rules: Arc<Rules>,
    ) -> Self {
        let mut checker = Self {
            model,
            status,
            session,
            rules,
            names: names.map(|names| (names.model, Arc::new(names.roster))),
            waiting: VecDeque::new(),
            running: None,
            checks: Checks::default(),
        };
        // Loads the model, so that the first caption does not wait for it.
        checker.ask(None, unchanged("Kickoff.".into()));
        checker
    }

    pub fn checks(&self) -> &Checks {
        &self.checks
    }

    /// Uses a newer roster of the same clubs for the checks that start after this.
    pub fn use_roster(&mut self, roster: MatchRoster) {
        let clubs = |roster: &MatchRoster| roster.clubs.each_ref().map(|club| club.club.clone());
        let Some((_, used)) = &mut self.names else {
            return;
        };
        if roster.revision > used.revision && clubs(&roster) == clubs(used) {
            tracing::info!(
                session_id = self.session,
                revision = roster.revision,
                "newer roster in use"
            );
            *used = Arc::new(roster);
        }
    }

    /// Takes in the captions that were added since the last call.
    pub fn note(&mut self, captions: &[Caption]) {
        for (index, caption) in captions.iter().enumerate().skip(self.checks.list.len()) {
            let fix = self.rules.correct(&caption.text);
            let fix = fix.filter(|_| caption.confirmed);
            let text = fix.clone();
            let text = text.unwrap_or_else(|| unchanged(caption.text.clone()));
            let roster = self.names.as_ref().map(|(_, roster)| roster);
            let is_doubtful = |roster: &Arc<MatchRoster>| {
                Names::new(roster).may_need_a_fix(&text.text, &text.names)
            };
            let check = if !caption.confirmed {
                Check::NotConfirmed
            } else if roster.is_some_and(is_doubtful) {
                Check::Waiting
            } else {
                Check::Kept
            };
            self.checks.fixes.push(fix);
            self.checks.list.push(check.clone());
            if check == Check::Waiting {
                self.waiting.push_back((index, text));
                if self.waiting.len() > MOST_WAITING
                    && let Some((oldest, _)) = self.waiting.pop_front()
                {
                    self.checks.list[oldest] = Check::NotChecked;
                    self.status.problem(Problem::NameChecksBehind);
                }
            }
            self.ask_next();
        }
    }

    /// Waits for the running check and applies it. Forever, if there is none.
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
        for check in &mut self.checks.list {
            if *check == Check::Waiting {
                *check = Check::NotChecked;
            }
        }
    }

    fn ask_next(&mut self) {
        if self.running.is_none()
            && let Some((index, text)) = self.waiting.pop_front()
        {
            self.ask(Some(index), text);
        }
    }

    fn ask(&mut self, caption: Option<usize>, text: Corrected) {
        let Some((model, roster)) = &self.names else {
            return;
        };
        let answer = self
            .model
            .find_names(model, &instructions(roster), &text.text);
        let deadline = caption.map_or(FIRST_DEADLINE, |_| DEADLINE);
        self.running = Some(Running {
            caption,
            text,
            roster: roster.clone(),
            sent: Instant::now(),
            answer: Box::pin(async move {
                let answer = timeout(deadline, answer).await;
                answer.unwrap_or(Err(RequestFailure::TimedOut))
            }),
        });
    }

    fn apply(&mut self, running: &Running, answer: Result<Answer, RequestFailure>) {
        let took = running.sent.elapsed();
        self.checks.model_missing = matches!(answer, Err(RequestFailure::ModelMissing));
        let check = match &answer {
            Ok(answer) => {
                let response = Response::text(took, answer.tokens, answer.generating);
                self.status.response(Feature::NameChecking, response);
                let Corrected { text, names: kept } = &running.text;
                let names = Names::new(&running.roster);
                let corrected = names.correct(text, kept, &answer.fixes);
                corrected.map_or(Check::Kept, Check::Corrected)
            }
            Err(failure) => {
                self.status.problem(match running.caption {
                    Some(_) => Problem::NameCheckFailed(*failure),
                    None => Problem::NameCheckingNotReady(*failure),
                });
                Check::NotChecked
            }
        };
        tracing::info!(
            session_id = self.session,
            caption = running.caption,
            revision = running.roster.revision,
            duration_ms = took.as_millis() as u64,
            result = match (&check, &answer) {
                (_, Err(failure)) => format!("{failure:?}"),
                (Check::Corrected(_), _) => "Corrected".into(),
                _ => "Kept".into(),
            },
            "name check"
        );
        if let Some(caption) = running.caption {
            self.checks.list[caption] = check;
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::app::status::{Status, tests::Silent};
    use crate::domain::names::tests::squads;
    use crate::domain::roster::ClubRoster;
    use crate::domain::status::Kind;
    use std::sync::Mutex;
    use tokio::time::sleep;

    type Fixes = Result<Vec<Fix>, RequestFailure>;

    /// Answers each caption with the next scripted reply, after a while.
    #[derive(Default)]
    pub struct Script {
        /// Milliseconds and the reply. Without one, nothing was misheard.
        pub replies: Mutex<VecDeque<(u64, Fixes)>>,
        /// What was asked, without the first request.
        pub asked: Mutex<Vec<String>>,
        /// The first request takes this long, in milliseconds.
        pub loads_in: u64,
        pub is_missing: bool,
        pub instructions: Mutex<Vec<String>>,
        /// The same for translations. Without one, it is a goal.
        pub korean: Mutex<VecDeque<(u64, Result<String, RequestFailure>)>>,
        /// What was to be translated, without the first request.
        pub translated: Mutex<Vec<Question>>,
    }

    impl TextModel for Script {
        fn find_names(
            &self,
            _: &str,
            instructions: &str,
            caption: &str,
        ) -> Pending<Result<Answer, RequestFailure>> {
            let (after, reply) = if caption == "Kickoff." {
                (self.loads_in, Ok(Vec::new()))
            } else {
                self.asked.lock().unwrap().push(caption.into());
                let mut asked = self.instructions.lock().unwrap();
                asked.push(instructions.into());
                let reply = self.replies.lock().unwrap().pop_front();
                reply.unwrap_or((100, Ok(Vec::new())))
            };
            let reply = if self.is_missing {
                Err(RequestFailure::ModelMissing)
            } else {
                reply
            };
            Box::pin(async move {
                sleep(Duration::from_millis(after)).await;
                reply.map(|fixes| Answer {
                    fixes,
                    tokens: 10,
                    generating: Duration::from_millis(50),
                })
            })
        }

        fn translate(&self, question: Question) -> Pending<Result<Reply, RequestFailure>> {
            let (after, reply) = if question.prompt.ends_with("\nKickoff.") {
                (self.loads_in, Ok("킥오프".into()))
            } else {
                self.translated.lock().unwrap().push(question);
                let reply = self.korean.lock().unwrap().pop_front();
                reply.unwrap_or((100, Ok("골이 들어갑니다.".into())))
            };
            let reply = if self.is_missing {
                Err(RequestFailure::ModelMissing)
            } else {
                reply
            };
            Box::pin(async move {
                sleep(Duration::from_millis(after)).await;
                reply.map(|text| Reply {
                    text,
                    tokens: 10,
                    generating: Duration::from_millis(50),
                })
            })
        }
    }

    pub fn haaland() -> Vec<Fix> {
        vec![Fix {
            heard: "Harland".into(),
            name: "Haaland".into(),
        }]
    }

    pub fn checking() -> NameChecking {
        NameChecking {
            model: "chosen".into(),
            roster: squads(),
        }
    }

    fn checker(script: &Arc<Script>) -> (Checker, Status) {
        let (status, reporter) = Status::new(Arc::new(Silent));
        let checker = Checker::new(
            script.clone(),
            reporter,
            1,
            Some(checking()),
            Arc::default(),
        );
        (checker, status)
    }

    fn captions(texts: &[&str]) -> Vec<Caption> {
        let caption = |text: &&str| Caption {
            start: 0,
            text: (*text).into(),
            confirmed: !text.contains('?'),
            gap_before: None,
        };
        texts.iter().map(caption).collect()
    }

    /// Lets checks finish for some time.
    async fn run(checker: &mut Checker, millis: u64) {
        let _ = timeout(Duration::from_millis(millis), async {
            loop {
                checker.next().await;
            }
        })
        .await;
    }

    fn shown(checker: &Checker) -> Vec<String> {
        let checks = checker.checks.list.iter().map(|check| match check {
            Check::Corrected(corrected) => corrected.text.to_string(),
            other => format!("{other:?}"),
        });
        checks.collect()
    }

    #[tokio::test(start_paused = true)]
    async fn only_confirmed_captions_with_a_doubtful_name_are_sent() {
        let script = Arc::new(Script::default());
        script
            .replies
            .lock()
            .unwrap()
            .push_back((100, Ok(haaland())));
        let (mut checker, mut status) = checker(&script);
        let texts = ["Harland?", "What a save!", "Harland shoots", "Shesko waits"];
        checker.note(&captions(&texts));
        assert_eq!(
            shown(&checker),
            ["NotConfirmed", "Kept", "Waiting", "Waiting"]
        );
        run(&mut checker, 1000).await;
        assert_eq!(
            shown(&checker),
            ["NotConfirmed", "Kept", "Haaland shoots", "Kept"]
        );
        assert_eq!(*script.asked.lock().unwrap(), texts[2..]);
        status.collect();
        assert_eq!(status.problems.count(Kind::NotChecked), 0);
        assert_eq!(
            status.names.latest(),
            Some(Duration::from_millis(100)),
            "waiting in the app does not count"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_or_slow_check_affects_only_its_caption() {
        let script = Arc::new(Script::default());
        let replies = [
            (100, Err(RequestFailure::Unusable)),
            (60_000, Ok(haaland())),
            (100, Ok(haaland())),
        ];
        script.replies.lock().unwrap().extend(replies);
        let (mut checker, mut status) = checker(&script);
        checker.note(&captions(&["Harland one", "Harland two", "Harland three"]));
        run(&mut checker, 10_000).await;
        assert_eq!(
            shown(&checker),
            ["NotChecked", "NotChecked", "Haaland three"]
        );
        status.collect();
        assert_eq!(status.problems.count(Kind::NotChecked), 2);
        assert_eq!(status.problems.count(Kind::Failed), 2);
        let problems: Vec<_> = status.problems.list.iter().map(|l| l.problem).collect();
        let failed = Problem::NameCheckFailed;
        assert_eq!(
            problems,
            [
                failed(RequestFailure::TimedOut),
                failed(RequestFailure::Unusable)
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn the_oldest_waiting_caption_gives_way() {
        // The model is still loading, so every caption waits.
        let script = Arc::new(Script {
            loads_in: 30_000,
            ..Script::default()
        });
        let (mut checker, mut status) = checker(&script);
        let texts: Vec<_> = (0..7)
            .map(|n| format!("Harland {}", "a".repeat(n)))
            .collect();
        let texts: Vec<_> = texts.iter().map(String::as_str).collect();
        checker.note(&captions(&texts));
        let mut expected = ["Waiting"; 7];
        expected[..2].fill("NotChecked");
        assert_eq!(shown(&checker), expected);
        status.collect();
        assert_eq!(status.problems.count(Kind::NotChecked), 2);
        assert_eq!(status.problems.count(Kind::Failed), 0);
        run(&mut checker, 29_000).await;
        assert_eq!(shown(&checker), expected);
        run(&mut checker, 2_000).await;
        assert_eq!(shown(&checker)[2..], ["Kept"; 5]);
        assert_eq!(*script.asked.lock().unwrap(), texts[2..]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_newer_roster_is_used_only_by_checks_that_start_later() {
        let script = Arc::new(Script::default());
        let fix = || Ok(haaland());
        let replies = [(100, fix()), (100, fix()), (100, fix())];
        script.replies.lock().unwrap().extend(replies);
        let (mut checker, _status) = checker(&script);
        run(&mut checker, 10).await;
        checker.note(&captions(&["Harland one", "Harland two"]));
        let mut newer = squads();
        newer.revision = 1;
        newer.clubs[0].people.retain(|p| p.surname != "Haaland");
        let mut other = newer.clone();
        other.revision = 2;
        other.clubs[1] = ClubRoster {
            club: "Fulham".into(),
            ..other.clubs[1].clone()
        };
        checker.use_roster(newer);
        checker.use_roster(other);
        let mut older = squads();
        older.revision = 1;
        checker.use_roster(older);
        run(&mut checker, 1000).await;
        assert_eq!(shown(&checker), ["Haaland one", "Kept"]);
        let sent = script.instructions.lock().unwrap();
        assert!(sent[0].contains("Erling Haaland") && !sent[1].contains("Haaland"));
    }

    #[tokio::test(start_paused = true)]
    async fn a_missing_model_is_noted_until_it_answers() {
        let script = Arc::new(Script {
            is_missing: true,
            ..Script::default()
        });
        let (mut checker, mut status) = checker(&script);
        run(&mut checker, 10).await;
        assert!(checker.checks.model_missing);
        status.collect();
        // No caption was lost yet.
        assert_eq!(status.problems.count(Kind::Failed), 1);
        assert_eq!(status.problems.count(Kind::NotChecked), 0);
        checker.model = Arc::new(Script::default());
        checker.note(&captions(&["Harland one"]));
        run(&mut checker, 1000).await;
        assert!(!checker.checks.model_missing);
    }

    #[tokio::test(start_paused = true)]
    async fn the_end_of_a_session_marks_what_is_left() {
        let script = Arc::new(Script::default());
        let (mut checker, mut status) = checker(&script);
        run(&mut checker, 10).await;
        checker.note(&captions(&["Harland one", "Rice shoots", "Harland two"]));
        checker.finish();
        assert_eq!(shown(&checker), ["NotChecked", "Kept", "NotChecked"]);
        status.collect();
        assert_eq!(status.problems.new, 0);
    }

    #[tokio::test(start_paused = true)]
    async fn the_viewers_corrections_stay_whatever_the_check_does() {
        use crate::domain::corrections::{Entries, tests::entries};
        let home = entries(&[("Harlan", "Harland"), ("Sacker", "Saka")], &[]);
        let rules = Arc::new(Rules::new(&home, &Entries::default()));
        let script = Arc::new(Script::default());
        let refused = vec![Fix {
            heard: "Harland".into(),
            name: "Haaland".into(),
        }];
        script.replies.lock().unwrap().extend([
            (10, Ok(haaland())),
            (10, Err(RequestFailure::TimedOut)),
            (10, Ok(refused)),
        ]);
        let (status, reporter) = Status::new(Arc::new(Silent));
        let names = Some(checking());
        let mut checker = Checker::new(script.clone(), reporter.clone(), 1, names, rules.clone());
        let texts = [
            "Sacker finds Harland",
            "Sacker and Harland",
            // The viewer wants this name, which the model would change.
            "Harlan shoots",
            "Sacker?",
            "Harlan to Shesko",
        ];
        checker.note(&captions(&texts));
        run(&mut checker, 1000).await;
        let checks = checker.checks();
        let corrected = |index| checks.corrected(index).map(|c| &*c.text);
        assert_eq!(corrected(0), Some("Saka finds Haaland"));
        let names = &checks.corrected(0).unwrap().names;
        assert_eq!(names[..], [0..4, 11..18]);
        assert_eq!(checks.list[1], Check::NotChecked);
        assert_eq!(corrected(1), Some("Saka and Harland"));
        assert_eq!(
            (&checks.list[2], corrected(2)),
            (&Check::Kept, Some("Harland shoots"))
        );
        assert_eq!(
            (&checks.list[3], corrected(3)),
            (&Check::NotConfirmed, None)
        );
        assert_eq!(corrected(4), Some("Harland to Shesko"));
        drop(status);

        // Without name checking, nothing is asked.
        let asked = script.asked.lock().unwrap().len();
        let mut checker = Checker::new(script.clone(), reporter, 2, None, rules);
        checker.note(&captions(&texts));
        assert_eq!(checker.checks().list[0], Check::Kept);
        let first = checker.checks().corrected(0).unwrap();
        assert_eq!(&*first.text, "Saka finds Harland");
        assert_eq!(script.asked.lock().unwrap().len(), asked);
    }
}
