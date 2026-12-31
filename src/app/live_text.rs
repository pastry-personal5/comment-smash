//! Follows the live blog about the chosen match. It works on its own, so a failure of the match
//! data does not stop it, or the reverse.

use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use jiff::civil::Date;

use super::match_list::{Choice, uk_date};
use super::session::Pending;
use crate::domain::clubs::Side;
use crate::domain::live_text::{Blog, Post, is_finished, merge};
use crate::domain::match_info::Delayed;
use crate::domain::web::WebFailure;

const SEARCH_EVERY: i64 = 10 * 60;
/// Blogs open about an hour before kickoff.
const SEARCH_FROM: i64 = 2 * 60 * 60;
const POSTS_EVERY: i64 = 60;
/// The Guardian's terms allow 24 hours.
const KEEP: i64 = 23 * 60 * 60;

pub trait LiveSource: Send + Sync {
    /// The live blog about a match between these clubs on a date in the UK, if there is one.
    fn find(&self, clubs: [&Side; 2], date: Date) -> Pending<Result<Option<Blog>, WebFailure>>;

    /// The blog as it is now, with its newest posts.
    fn posts(&self, id: &str) -> Pending<Result<(Blog, Vec<Post>), WebFailure>>;
}

/// What the match data knows, if it works.
#[derive(Debug, Clone, Copy, Default)]
pub struct MatchTimes {
    pub kickoff: Option<i64>,
    /// When the match was first seen to be over.
    pub over_since: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct Received {
    attempt: u32,
    result: Result<Found, WebFailure>,
}

#[derive(Debug, Clone)]
enum Found {
    Blog(Option<Blog>),
    Posts(Blog, Vec<Post>),
}

/// Everything about one blog. It is dropped as a whole when the match changes.
#[derive(Default)]
struct Followed {
    blog: Option<Blog>,
    posts: Vec<Arc<Post>>,
    /// The headline is held back too, because it can hold the score.
    shown: Delayed<(Blog, Vec<Arc<Post>>)>,
    asked: Option<i64>,
    first_posts: Option<i64>,
    has_searched: bool,
    /// Its posts were dropped because of their age.
    has_expired: bool,
    problem: Option<WebFailure>,
    /// No request is sent on this date in the UK after a lasting problem.
    blocked: Option<Date>,
}

pub struct LiveText {
    source: Arc<dyn LiveSource>,
    clubs: Option<(Side, Side)>,
    /// Counts matches, so a late answer about an earlier one is ignored.
    attempt: u32,
    is_waiting: bool,
    followed: Followed,
}

impl LiveText {
    pub fn new(source: Arc<dyn LiveSource>) -> Self {
        Self {
            source,
            clubs: None,
            attempt: 0,
            is_waiting: false,
            followed: Followed::default(),
        }
    }

    /// Follows this match, or nothing. All posts about an earlier match are dropped.
    pub fn follow(&mut self, choice: Option<&Choice>) {
        let clubs = choice.map(|choice| (choice.home.clone(), choice.away.clone()));
        if self.clubs != clubs {
            self.clubs = clubs;
            self.start_again();
        }
    }

    fn start_again(&mut self) {
        self.attempt += 1;
        self.is_waiting = false;
        self.followed = Followed::default();
    }

    pub fn try_again(&mut self) {
        self.followed.problem = None;
        self.followed.blocked = None;
        self.followed.asked = None;
    }

    /// The next request, if one is due. Call it about once a second.
    pub fn poll(&mut self, times: MatchTimes, now: Timestamp) -> Option<Pending<Received>> {
        let (home, away) = self.clubs.as_ref()?;
        let (today, wall) = (uk_date(now), now.as_second());
        let followed = &mut self.followed;
        if self.is_waiting || followed.blocked == Some(today) {
            return None;
        }
        if followed.blocked.take().is_some() {
            followed.problem = None;
        }
        let since = |every: i64| followed.asked.is_none_or(|asked| wall - asked >= every);
        let (source, attempt) = (self.source.clone(), self.attempt);
        let Some(blog) = &followed.blog else {
            let is_early = times.kickoff.is_some_and(|at| wall < at - SEARCH_FROM);
            // A known kickoff would lead back to the blog that has expired.
            let is_late = followed.has_expired && times.kickoff.is_some()
                || followed.has_searched && is_finished(times.over_since, None, wall);
            if is_early || is_late || !since(SEARCH_EVERY) {
                return None;
            }
            followed.asked = Some(wall);
            let kickoff = times.kickoff.and_then(|at| Timestamp::from_second(at).ok());
            let date = uk_date(kickoff.unwrap_or(now));
            let (home, away) = (home.clone(), away.clone());
            self.is_waiting = true;
            return Some(Box::pin(async move {
                let result = source.find([&home, &away], date).await;
                Received {
                    attempt,
                    result: result.map(Found::Blog),
                }
            }));
        };
        // A blog can be quiet for long before the match, so silence counts from kickoff on.
        let kickoff = times.kickoff.unwrap_or(i64::MIN);
        let newest = followed.posts.first();
        let newest = newest.map(|post| post.published.max(kickoff));
        // A blog that is over is still read once.
        let is_over = followed.first_posts.is_some() && is_finished(times.over_since, newest, wall);
        if is_over || !since(POSTS_EVERY) {
            return None;
        }
        followed.asked = Some(wall);
        let id = blog.id.clone();
        self.is_waiting = true;
        Some(Box::pin(async move {
            let result = source.posts(&id).await;
            Received {
                attempt,
                result: result.map(|(blog, posts)| Found::Posts(blog, posts)),
            }
        }))
    }

    /// `clock` never goes back.
    pub fn received(&mut self, received: Received, clock: Duration, now: Timestamp) {
        if received.attempt != self.attempt {
            return;
        }
        self.is_waiting = false;
        let followed = &mut self.followed;
        followed.problem = None;
        match received.result {
            Ok(Found::Blog(blog)) => {
                followed.has_searched = true;
                if blog.is_some() {
                    // Ask for its posts at once.
                    followed.asked = None;
                }
                followed.blog = blog;
            }
            Ok(Found::Posts(blog, posts)) => {
                followed.first_posts.get_or_insert(now.as_second());
                followed.blog = Some(blog.clone());
                followed.posts = merge(&followed.posts, posts);
                followed.shown.push(clock, (blog, followed.posts.clone()));
            }
            Err(failure) => {
                followed.problem = Some(failure);
                if failure.is_lasting() {
                    followed.blocked = Some(uk_date(now));
                }
            }
        }
    }

    /// Lets the viewer see what is old enough by now, and drops what was kept for too long.
    pub fn advance(&mut self, clock: Duration, delay: Duration, now: Timestamp) {
        let first = self.followed.first_posts;
        if first.is_some_and(|first| now.as_second() - first >= KEEP) {
            self.start_again();
            // Do not fetch the same old blog again.
            self.followed.asked = Some(now.as_second());
            self.followed.has_searched = true;
            self.followed.has_expired = true;
        }
        self.followed.shown.advance(clock, delay);
    }

    /// As it was when the posts that may be seen arrived.
    pub fn blog(&self) -> Option<&Blog> {
        self.followed.shown.shown().map(|(blog, _)| blog)
    }

    /// The newest post first.
    pub fn posts(&self) -> &[Arc<Post>] {
        let shown = self.followed.shown.shown();
        shown.map_or(&[], |(_, posts)| posts)
    }

    pub fn is_holding_back(&self) -> bool {
        self.followed.shown.is_waiting()
    }

    /// Whether a search has ended without a blog.
    pub fn has_no_blog(&self) -> bool {
        self.followed.has_searched && self.followed.blog.is_none()
    }

    pub fn problem(&self) -> Option<WebFailure> {
        self.followed.problem
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::domain::clubs::by_id;
    use crate::domain::live_text::tests::post;
    use std::sync::Mutex;

    #[derive(Default)]
    pub struct Stub {
        pub has_blog: Mutex<bool>,
        pub posts: Mutex<Vec<Post>>,
        pub failure: Mutex<Option<WebFailure>>,
        pub asked: Mutex<Vec<String>>,
    }

    fn blog() -> Blog {
        Blog {
            id: "blog".into(),
            headline: "Made up".into(),
            byline: None,
            copyright: String::new(),
            link: "https://example.com".into(),
        }
    }

    impl LiveSource for Stub {
        fn find(&self, _: [&Side; 2], date: Date) -> Pending<Result<Option<Blog>, WebFailure>> {
            self.asked.lock().unwrap().push(format!("find {date}"));
            let failure = *self.failure.lock().unwrap();
            let blog = self.has_blog.lock().unwrap().then(blog);
            Box::pin(async move { failure.map_or(Ok(blog), Err) })
        }

        fn posts(&self, id: &str) -> Pending<Result<(Blog, Vec<Post>), WebFailure>> {
            self.asked.lock().unwrap().push(id.into());
            let failure = *self.failure.lock().unwrap();
            let posts = self.posts.lock().unwrap().clone();
            let blog = Blog {
                headline: format!("Posts: {}", posts.len()),
                ..blog()
            };
            Box::pin(async move { failure.map_or(Ok((blog, posts)), Err) })
        }
    }

    const KICKOFF: i64 = 1_800_000_000;

    fn choice(home: &str, away: &str) -> Choice {
        let side = |id| Side::Club(by_id(id).unwrap());
        Choice {
            home: side(home),
            away: side(away),
            game: None,
            sheet: None,
        }
    }

    struct Test {
        stub: Arc<Stub>,
        live: LiveText,
        over_since: Option<i64>,
    }

    impl Test {
        fn new(has_blog: bool) -> Self {
            let stub = Arc::new(Stub::default());
            *stub.has_blog.lock().unwrap() = has_blog;
            *stub.posts.lock().unwrap() = vec![post("a", KICKOFF, "one")];
            let mut live = LiveText::new(stub.clone());
            live.follow(Some(&choice("arsenal", "everton")));
            Self {
                stub,
                live,
                over_since: None,
            }
        }

        /// Runs each second from kickoff plus `from` to `to`, and counts the requests.
        async fn run(&mut self, from: i64, to: i64, delay: u64) -> usize {
            let before = self.stub.asked.lock().unwrap().len();
            let times = MatchTimes {
                kickoff: Some(KICKOFF),
                over_since: self.over_since,
            };
            for second in from..=to {
                let now = Timestamp::from_second(KICKOFF + second).unwrap();
                let clock = Duration::from_secs((second + 100_000) as u64);
                while let Some(request) = self.live.poll(times, now) {
                    self.live.received(request.await, clock, now);
                }
                self.live.advance(clock, Duration::from_secs(delay), now);
            }
            self.stub.asked.lock().unwrap().len() - before
        }
    }

    #[tokio::test]
    async fn a_blog_is_searched_for_every_ten_minutes_near_the_match() {
        let mut test = Test::new(false);
        assert_eq!(test.run(-4 * 3600, -SEARCH_FROM - 1, 0).await, 0);
        assert_eq!(test.run(-SEARCH_FROM, -SEARCH_FROM + 1199, 0).await, 2);
        assert!(test.live.has_no_blog());
        *test.stub.has_blog.lock().unwrap() = true;
        // The search, and posts each minute from then on.
        assert_eq!(test.run(-3600, -3481, 0).await, 3);
        assert_eq!(test.live.posts().len(), 1);
    }

    #[tokio::test]
    async fn posts_follow_the_delay() {
        let mut test = Test::new(true);
        test.run(0, 59, 60).await;
        assert!(test.live.posts().is_empty() && test.live.blog().is_none());
        assert!(test.live.is_holding_back());
        let newest = vec![post("b", KICKOFF + 50, "two"), post("a", KICKOFF, "one")];
        *test.stub.posts.lock().unwrap() = newest;
        test.run(60, 119, 60).await;
        assert_eq!(test.live.posts().len(), 1);
        assert_eq!(test.live.blog().unwrap().headline, "Posts: 1");
        test.run(120, 120, 60).await;
        assert_eq!(test.live.posts().len(), 2);
        assert_eq!(test.live.blog().unwrap().headline, "Posts: 2");
    }

    #[tokio::test]
    async fn requests_stop_ten_minutes_after_the_match() {
        let mut test = Test::new(true);
        test.over_since = Some(KICKOFF);
        // One search, and posts at 0 to 9 minutes.
        assert_eq!(test.run(0, 3000, 0).await, 11);
        // A match that was over long ago still shows its blog.
        let mut late = Test::new(true);
        late.over_since = Some(KICKOFF);
        assert_eq!(late.run(7200, 9000, 0).await, 2);
    }

    #[tokio::test]
    async fn a_quiet_blog_is_followed_until_an_hour_after_kickoff() {
        let mut test = Test::new(true);
        *test.stub.posts.lock().unwrap() = vec![post("a", KICKOFF - 7200, "one")];
        // One search, and posts each minute.
        assert_eq!(test.run(-600, -1, 0).await, 11);
        assert_eq!(test.run(0, 3599, 0).await, 60);
        assert_eq!(test.run(3600, 5000, 0).await, 0);
    }

    #[tokio::test]
    async fn posts_go_with_the_match_the_switch_and_after_a_day() {
        let mut test = Test::new(true);
        test.run(0, 1, 0).await;
        test.live.follow(Some(&choice("chelsea", "everton")));
        assert!(test.live.posts().is_empty() && test.live.blog().is_none());
        test.live.follow(None);
        assert_eq!(test.run(2, 60, 0).await, 0);

        let mut test = Test::new(true);
        test.over_since = Some(KICKOFF);
        test.run(0, 1, 0).await;
        test.run(KEEP - 1, KEEP - 1, 0).await;
        assert_eq!(test.live.posts().len(), 1);
        // The match data may never have told that the match is over.
        test.over_since = None;
        assert_eq!(test.run(KEEP, KEEP + 2 * SEARCH_EVERY, 0).await, 0);
        assert!(test.live.posts().is_empty() && test.live.blog().is_none());
    }

    #[tokio::test]
    async fn a_late_reply_is_ignored_and_failures_are_told_apart() {
        let mut test = Test::new(true);
        let now = Timestamp::from_second(KICKOFF).unwrap();
        let late = test.live.poll(MatchTimes::default(), now).unwrap();
        test.live.follow(Some(&choice("chelsea", "everton")));
        test.live.received(late.await, Duration::ZERO, now);
        assert!(test.live.followed.blog.is_none());

        test.run(0, 10, 0).await;
        *test.stub.failure.lock().unwrap() = Some(WebFailure::TimedOut);
        assert_eq!(test.run(60, 179, 0).await, 2);
        assert_eq!(test.live.posts().len(), 1, "what was shown stays");
        *test.stub.failure.lock().unwrap() = Some(WebFailure::QuotaUsedUp);
        assert_eq!(test.run(180, 1000, 0).await, 1);
        *test.stub.failure.lock().unwrap() = None;
        test.live.try_again();
        assert_eq!(test.run(1001, 1010, 0).await, 1);
        assert_eq!(test.live.problem(), None);
    }
}
