//! Reads live blogs from the Guardian. Only this file knows its addresses, tags and JSON.
//!
//! The key travels in the address, so an address must never be logged.

use std::time::Instant;

use jiff::civil::Date;
use jiff::{Timestamp, ToSpan};
use reqwest::StatusCode;
use reqwest::header::HeaderMap;
use serde::Deserialize;
use serde_json::Value;

use super::markup;
use super::web::{Reply, Web, header_number};
use crate::app::connection::Key;
use crate::app::live_text::LiveSource;
use crate::app::session::Pending;
use crate::app::status::Reporter;
use crate::domain::clubs::Side;
use crate::domain::live_text::{Blog, Post};
use crate::domain::status::Problem;
use crate::domain::web::{Quota, WebFailure, WebSource};

const ENDPOINT: &str = "https://content.guardianapis.com";
const NEWEST: &str = "body:latest:20";

/// Our own club ID, the Guardian's tag, and shorter names in its titles.
#[rustfmt::skip]
const CLUBS: [(&str, &str, &[&str]); 20] = [
    ("arsenal", "arsenal", &[]),
    ("aston-villa", "aston-villa", &[]),
    ("bournemouth", "bournemouth", &[]),
    ("brentford", "brentford", &[]),
    ("brighton", "brightonfootball", &[]),
    ("chelsea", "chelsea", &[]),
    ("coventry-city", "coventry", &["Coventry"]),
    ("crystal-palace", "crystalpalace", &[]),
    ("everton", "everton", &[]),
    ("fulham", "fulham", &[]),
    ("hull-city", "hullcity", &["Hull"]),
    ("ipswich-town", "ipswichtown", &["Ipswich"]),
    ("leeds-united", "leedsunited", &["Leeds"]),
    ("liverpool", "liverpool", &[]),
    ("manchester-city", "manchestercity", &["Man City"]),
    ("manchester-united", "manchester-united", &["Man Utd", "Man United"]),
    ("newcastle-united", "newcastleunited", &["Newcastle"]),
    ("nottingham-forest", "nottinghamforest", &["Nottm Forest"]),
    ("sunderland", "sunderland", &[]),
    ("tottenham-hotspur", "tottenham-hotspur", &["Tottenham", "Spurs"]),
];

fn club(side: &Side) -> Option<&'static (&'static str, &'static str, &'static [&'static str])> {
    let Side::Club(club) = side else {
        return None;
    };
    CLUBS.iter().find(|(id, ..)| *id == club.id)
}

fn names(title: &str, side: &Side) -> bool {
    let short = club(side).map_or(&[][..], |(.., short)| short);
    let mut names = std::iter::once(side.name()).chain(short.iter().copied());
    let title = title.to_lowercase();
    names.any(|name| title.contains(&name.to_lowercase()))
}

#[derive(Deserialize)]
struct Envelope<T> {
    response: T,
}

#[derive(Deserialize)]
struct Search {
    results: Vec<Found>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Found {
    id: String,
    web_title: String,
    web_url: String,
    web_publication_date: Timestamp,
}

#[derive(Deserialize)]
struct Article {
    content: Content,
}

#[derive(Deserialize)]
struct Content {
    #[serde(flatten)]
    found: Found,
    #[serde(default)]
    fields: Fields,
    #[serde(default)]
    blocks: Blocks,
}

#[derive(Default, Deserialize)]
struct Fields {
    headline: Option<String>,
    byline: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Blocks {
    requested_body_blocks: Requested,
}

#[derive(Default, Deserialize)]
struct Requested {
    /// Read one by one, so that an odd post does not hide the others.
    #[serde(rename = "body:latest:20", default)]
    newest: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPost {
    id: String,
    title: Option<String>,
    body_html: String,
    #[serde(default)]
    published: bool,
    first_published_date: Option<Timestamp>,
    published_date: Option<Timestamp>,
    #[serde(default)]
    attributes: Attributes,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Attributes {
    key_event: Option<bool>,
    summary: Option<bool>,
}

impl Found {
    fn blog(&self, fields: Fields) -> Result<Blog, WebFailure> {
        if !markup::is_safe(&self.web_url) {
            return Err(WebFailure::Unusable);
        }
        let year = self.web_publication_date.strftime("%Y");
        Ok(Blog {
            id: self.id.clone(),
            headline: fields.headline.unwrap_or_else(|| self.web_title.clone()),
            byline: fields.byline.filter(|byline| !byline.is_empty()),
            copyright: format!(
                "© {year} Guardian News & Media Limited or its affiliated companies. All rights reserved."
            ),
            link: self.web_url.clone(),
        })
    }
}

impl RawPost {
    fn into_post(self) -> Option<Post> {
        let published = self.first_published_date.or(self.published_date)?;
        let (blocks, is_partial) = markup::read(&self.body_html);
        self.published.then(|| Post {
            id: self.id,
            published: published.as_second(),
            title: self.title.filter(|title| !title.is_empty()),
            is_key_event: self.attributes.key_event == Some(true)
                || self.attributes.summary == Some(true),
            blocks,
            is_partial,
        })
    }
}

#[derive(Clone)]
pub struct Guardian {
    web: Web,
    endpoint: String,
    key: Option<Key>,
    status: Reporter,
}

impl Guardian {
    pub fn new(web: Web, key: Option<Key>, status: Reporter) -> Self {
        Self {
            web,
            endpoint: ENDPOINT.into(),
            key,
            status,
        }
    }

    async fn search(&self, sides: [&Side; 2], date: Date) -> Result<Option<Blog>, WebFailure> {
        // The blog can be published just before midnight in UTC, or open the evening before.
        let (from, to) = (date.to_string(), date.saturating_add(1.day()).to_string());
        let mut tags = vec!["tone/minutebyminute".to_owned()];
        let known = sides.map(club);
        if let [Some((_, home, _)), Some((_, away, _))] = known {
            tags.extend([home, away].map(|tag| format!("football/{tag}")));
            let found = self.list(&tags, &from, &to).await?;
            // The tags already name both clubs, but another match can share the tags.
            let named = |found: &&Found| sides.iter().all(|side| names(&found.web_title, side));
            let best = found.iter().find(named).or(found.first());
            if let Some(found) = best {
                return found.blog(Fields::default()).map(Some);
            }
            tags.truncate(1);
        }
        let found = self.list(&tags, &from, &to).await?;
        let named = |found: &&Found| sides.iter().all(|side| names(&found.web_title, side));
        let found = found.iter().find(named);
        found.map(|found| found.blog(Fields::default())).transpose()
    }

    async fn list(&self, tags: &[String], from: &str, to: &str) -> Result<Vec<Found>, WebFailure> {
        let tags = tags.join(",");
        let query = [
            ("section", "football"),
            ("tag", &tags),
            ("from-date", from),
            ("to-date", to),
            ("page-size", "50"),
        ];
        let reply: Envelope<Search> = self.get("search", "/search", &query).await?;
        Ok(reply.response.results)
    }

    async fn article(&self, id: &str) -> Result<(Blog, Vec<Post>), WebFailure> {
        // The ID comes from a reply and goes into the address.
        let is_plain = |letter: char| letter.is_ascii_alphanumeric() || "/-_".contains(letter);
        if !id.chars().all(is_plain) {
            return Err(WebFailure::Unusable);
        }
        let query = [("show-blocks", NEWEST), ("show-fields", "headline,byline")];
        let reply: Envelope<Article> = self.get("posts", &format!("/{id}"), &query).await?;
        let content = reply.response.content;
        let blog = content.found.blog(content.fields)?;
        let posts = content.blocks.requested_body_blocks.newest.into_iter();
        let posts = posts.filter_map(|post| {
            let post = serde_json::from_value::<RawPost>(post).ok();
            if post.is_none() {
                tracing::warn!("unreadable post left out");
            }
            post?.into_post()
        });
        Ok((blog, posts.collect()))
    }

    async fn get<T: serde::de::DeserializeOwned>(
        &self,
        kind: &'static str,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, WebFailure> {
        let key = self.key.as_ref().ok_or(WebFailure::NotConfigured)?;
        let mut query = query.to_vec();
        query.push(("api-key", key.reveal()));
        let address = format!("{}{path}", self.endpoint);
        let sent = Instant::now();
        let reply = self.web.get(&address, &query, HeaderMap::new()).await;
        let quota = reply.as_ref().ok().and_then(quota);
        if let Some(quota) = quota {
            self.status.quota(WebSource::Guardian, quota);
        }
        let result = reply.and_then(|reply| read(&reply, quota));
        tracing::info!(
            source = "guardian",
            kind,
            duration_ms = sent.elapsed().as_millis() as u64,
            requests_left = quota.map(|quota| quota.limit - quota.used),
            result = result
                .as_ref()
                .err()
                .map_or("Ok".into(), |e| format!("{e:?}")),
            "match info request"
        );
        if let Err(failure) = &result {
            let problem = Problem::WebFailed(WebSource::Guardian, *failure);
            self.status.problem(problem);
        }
        result
    }
}

fn quota(reply: &Reply) -> Option<Quota> {
    let limit = header_number(&reply.headers, "x-ratelimit-limit-day")?;
    let left = header_number(&reply.headers, "x-ratelimit-remaining-day")?;
    Some(Quota {
        used: limit.saturating_sub(left),
        limit,
    })
}

fn read<T: serde::de::DeserializeOwned>(
    reply: &Reply,
    quota: Option<Quota>,
) -> Result<T, WebFailure> {
    match reply.status {
        StatusCode::OK => serde_json::from_slice(&reply.body).map_err(|_| WebFailure::Unusable),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(WebFailure::KeyRefused),
        // There is a limit for each minute too, which passes by itself.
        StatusCode::TOO_MANY_REQUESTS if quota.is_some_and(|quota| quota.used < quota.limit) => {
            Err(WebFailure::Unusable)
        }
        StatusCode::TOO_MANY_REQUESTS => Err(WebFailure::QuotaUsedUp),
        _ => Err(WebFailure::Unusable),
    }
}

impl LiveSource for Guardian {
    fn find(&self, clubs: [&Side; 2], date: Date) -> Pending<Result<Option<Blog>, WebFailure>> {
        let guardian = self.clone();
        let [home, away] = clubs.map(Side::clone);
        Box::pin(async move { guardian.search([&home, &away], date).await })
    }

    fn posts(&self, id: &str) -> Pending<Result<(Blog, Vec<Post>), WebFailure>> {
        let (guardian, id) = (self.clone(), id.to_owned());
        Box::pin(async move { guardian.article(&id).await })
    }
}

/// Every post and article here is made up, because real ones must not be kept.
#[cfg(test)]
pub mod tests {
    use super::super::web::tests::Stub;
    use super::*;
    use crate::app::status::{Status, tests::Silent};
    use crate::domain::clubs::by_id;
    use serde_json::json;
    use std::sync::Arc;
    use tracing_subscriber::filter::Targets;
    use tracing_subscriber::prelude::*;

    const LEFT: &str = "X-RateLimit-Limit-Day: 500\r\nX-RateLimit-Remaining-Day: 480\r\n";
    const NONE_LEFT: &str = "X-RateLimit-Limit-Day: 500\r\nX-RateLimit-Remaining-Day: 0\r\n";

    fn source(stub: &Stub) -> (Guardian, Status) {
        let (status, reporter) = Status::new(Arc::new(Silent));
        let source = Guardian {
            endpoint: stub.address.clone(),
            ..Guardian::new(Web::without_encryption(), Key::new("secret"), reporter)
        };
        (source, status)
    }

    fn date() -> Date {
        "2027-01-02".parse().unwrap()
    }

    fn side(id: &str) -> Side {
        by_id(id).map_or_else(|| Side::Other(id.into()), Side::Club)
    }

    fn found(id: &str, title: &str) -> Value {
        json!({"id": id, "webTitle": title, "webUrl": format!("https://example.com/{id}"),
            "webPublicationDate": "2027-01-02T14:00:00Z"})
    }

    fn results(found: &[Value]) -> String {
        json!({"response": {"results": found}}).to_string()
    }

    #[test]
    fn every_club_has_a_tag() {
        for club in &crate::domain::clubs::CLUBS {
            assert_eq!(CLUBS.iter().filter(|(id, ..)| *id == club.id).count(), 1);
        }
    }

    #[tokio::test]
    async fn a_blog_is_found_by_tags_or_else_by_its_title() {
        let stub = Stub::start(|request| {
            let has_tags = request.contains("football%2F");
            let both = found("tagged", "Arsenal 1-0 Everton: live");
            let other = found("other", "Chelsea 1-0 Fulham: live");
            let shared = found(
                "shared",
                "Spurs v Man Utd, Wrexham v Leeds and more: clockwatch",
            );
            let results = match has_tags {
                true if request.contains("everton") => results(&[both]),
                true => results(&[]),
                false => results(&[other, shared]),
            };
            (200, LEFT, results)
        });
        let (source, mut status) = source(&stub);
        let find = |home, away| {
            let source = source.clone();
            async move {
                let (home, away) = (side(home), side(away));
                let blog = source.find([&home, &away], date()).await.unwrap();
                blog.map(|blog| blog.id)
            }
        };
        assert_eq!(find("arsenal", "everton").await.as_deref(), Some("tagged"));
        assert_eq!(stub.requests.lock().unwrap().len(), 1);
        let shared = find("tottenham-hotspur", "manchester-united").await;
        assert_eq!(shared.as_deref(), Some("shared"));
        // An opponent outside the league has no tag.
        let shared = find("Wrexham", "leeds-united").await;
        assert_eq!(shared.as_deref(), Some("shared"));
        assert_eq!(stub.requests.lock().unwrap().len(), 4);
        assert_eq!(find("arsenal", "brighton").await, None);
        status.collect();
        let (_, quota) = status.quota(WebSource::Guardian).unwrap();
        assert_eq!((quota.used, quota.limit), (20, 500));
    }

    #[tokio::test]
    async fn posts_are_read_with_their_credits() {
        let stub = Stub::start(|_| {
            let post = |id: &str, html: &str, published: bool| {
                json!({"id": id, "title": "Goal!", "bodyHtml": html, "published": published,
                    "firstPublishedDate": "2027-01-02T15:20:00Z",
                    "attributes": {"keyEvent": true}})
            };
            let mut content = found("football/live/a-b", "Title");
            content["fields"] = json!({"headline": "Headline", "byline": "A Writer"});
            content["blocks"] = json!({"requestedBodyBlocks": {"body:latest:20": [
                post("1", "<p>Made up<script>no</script></p>", true),
                post("2", "<p>Text</p><iframe></iframe>", true),
                post("3", "<p>Draft</p>", false),
                {"odd": 1}
            ]}});
            let body = json!({"response": {"content": content}});
            (200, LEFT, body.to_string())
        });
        let (source, _status) = source(&stub);
        let (blog, posts) = source.posts("football/live/a-b").await.unwrap();
        assert_eq!(blog.headline, "Headline");
        assert_eq!(blog.byline.as_deref(), Some("A Writer"));
        assert!(blog.copyright.starts_with("© 2027 Guardian"));
        assert_eq!(blog.link, "https://example.com/football/live/a-b");
        assert_eq!(posts.len(), 2);
        assert_eq!(posts[0].blocks[0].spans[0].text, "Made up");
        assert!(posts[0].is_key_event && !posts[0].is_partial);
        assert!(posts[1].is_partial);
        assert_eq!(posts[0].published, 1_798_903_200);
        let bad = source.posts("a?api-key=other").await;
        assert_eq!(bad.err(), Some(WebFailure::Unusable));
        let requests = stub.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        assert!(requests[0].starts_with("GET /football/live/a-b?show-blocks=body%3Alatest%3A20"));
    }

    #[derive(Clone, Default)]
    pub struct Log(pub Arc<std::sync::Mutex<Vec<u8>>>);

    impl std::io::Write for Log {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn logs_hold_no_post_key_or_address() {
        let log = Log::default();
        let writer = log.clone();
        // The app logs only its own records.
        let ours = Targets::new().with_target(env!("CARGO_CRATE_NAME"), tracing::Level::TRACE);
        let layer = tracing_subscriber::fmt::layer().with_writer(move || writer.clone());
        let subscriber = tracing_subscriber::registry().with(layer.with_filter(ours));
        // With only one subscriber, another test that reaches a log call first turns it off for all.
        let _second = tracing::Dispatch::new(tracing_subscriber::registry());
        let _logging = tracing::subscriber::set_default(subscriber);
        let stub = Stub::start(|_| {
            let mut content = found("football/hidden", "Hidden title");
            let post = json!({"id": "1", "bodyHtml": "<p>Hidden text</p>", "published": true,
                "firstPublishedDate": "2027-01-02T15:20:00Z"});
            let blocks = json!([post, {"id": "Hidden", "bodyHtml": 1}]);
            content["blocks"] = json!({"requestedBodyBlocks": {"body:latest:20": blocks}});
            (
                200,
                LEFT,
                json!({"response": {"content": content}}).to_string(),
            )
        });
        let (source, _status) = source(&stub);
        let found = source.posts("football/hidden").await.unwrap();
        tracing::info!(?found, "even if it is logged by mistake");
        let log = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
        assert!(log.contains("match info request") && log.contains("unreadable post"));
        for hidden in ["idden", "secret", "127.0.0.1", "api-key"] {
            assert!(!log.contains(hidden), "{hidden}");
        }
    }

    #[tokio::test]
    async fn failures_never_hold_the_key() {
        let failures = [
            (401, LEFT, WebFailure::KeyRefused),
            (429, LEFT, WebFailure::Unusable),
            (429, NONE_LEFT, WebFailure::QuotaUsedUp),
            (500, "", WebFailure::Unusable),
        ];
        for (code, headers, failure) in failures {
            let stub = Stub::start(move |_| (code, headers, String::new()));
            let (source, mut status) = source(&stub);
            let result = source.posts("a").await;
            assert_eq!(result.err(), Some(failure));
            status.collect();
            let shown = format!("{:?}", status.problems.list[0].problem);
            assert!(!shown.contains("secret"));
        }
        let stub = Stub::start(|_| unreachable!());
        let (mut source, _status) = source(&stub);
        source.key = None;
        let result = source.posts("a").await;
        assert_eq!(result.err(), Some(WebFailure::NotConfigured));
    }
}
