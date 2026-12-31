//! Live posts about a match. They are only ever shown: their text is never logged, saved or
//! sent anywhere, so nothing here prints or serializes it.

use std::sync::Arc;

/// How long after the match posts are still asked for.
const AFTER_MATCH: i64 = 10 * 60;
/// How long to wait for another post.
const WITHOUT_POSTS: i64 = 60 * 60;

/// The article that holds the posts.
#[derive(Clone, PartialEq, Eq)]
pub struct Blog {
    /// The source's own ID.
    pub id: String,
    pub headline: String,
    pub byline: Option<String>,
    pub copyright: String,
    /// An HTTPS address.
    pub link: String,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Post {
    pub id: String,
    /// Seconds since 1970.
    pub published: i64,
    pub title: Option<String>,
    pub is_key_event: bool,
    pub blocks: Vec<Block>,
    /// Something in the post cannot be shown here, such as an image.
    pub is_partial: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub spans: Vec<Span>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Paragraph,
    Heading,
    ListItem,
    Quote,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub is_bold: bool,
    pub is_italic: bool,
    /// An HTTPS address.
    pub link: Option<String>,
}

impl std::fmt::Debug for Blog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Blog")
    }
}

impl std::fmt::Debug for Post {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Post")
    }
}

/// Adds the newest posts, which are all that the blog has since its oldest one of them. An edited
/// post replaces its earlier version, and one that is gone from the blog goes here too.
pub fn merge(posts: &[Arc<Post>], newest: Vec<Post>) -> Vec<Arc<Post>> {
    let Some(oldest) = newest.iter().map(|post| post.published).min() else {
        return posts.to_vec();
    };
    let is_new = |post: &Post| newest.iter().any(|new| new.id == post.id);
    let kept = posts
        .iter()
        .filter(|post| post.published < oldest && !is_new(post));
    let mut all: Vec<_> = kept.cloned().collect();
    all.extend(newest.into_iter().map(Arc::new));
    all.sort_by(|a, b| b.published.cmp(&a.published).then(b.id.cmp(&a.id)));
    all
}

/// Whether to stop asking for posts. `over_since` is when the match was first seen to be over.
pub fn is_finished(over_since: Option<i64>, newest_post: Option<i64>, now: i64) -> bool {
    over_since.is_some_and(|over| now - over >= AFTER_MATCH)
        || newest_post.is_some_and(|post| now - post >= WITHOUT_POSTS)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A made-up post. Real ones must not be kept.
    pub fn post(id: &str, published: i64, text: &str) -> Post {
        Post {
            id: id.into(),
            published,
            title: None,
            is_key_event: false,
            blocks: vec![Block {
                kind: BlockKind::Paragraph,
                spans: vec![Span {
                    text: text.into(),
                    ..Span::default()
                }],
            }],
            is_partial: false,
        }
    }

    fn texts(posts: &[Arc<Post>]) -> String {
        let texts = posts
            .iter()
            .map(|post| post.blocks[0].spans[0].text.as_str());
        texts.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn edited_posts_are_replaced_and_deleted_ones_go() {
        let first = merge(
            &[],
            vec![
                post("a", 1, "one"),
                post("b", 2, "two"),
                post("c", 3, "three"),
            ],
        );
        assert_eq!(texts(&first), "three two one");
        // Post c was edited, and b is no longer in the blog between a and c.
        let newest = vec![
            post("d", 4, "four"),
            post("c", 3, "THREE"),
            post("e", 2, "new"),
        ];
        let second = merge(&first, newest);
        assert_eq!(texts(&second), "four THREE new one");
        assert_eq!(texts(&merge(&second, Vec::new())), "four THREE new one");
    }

    #[test]
    fn requests_stop_after_the_match_or_a_long_silence() {
        assert!(!is_finished(None, None, 9999));
        assert!(!is_finished(Some(1000), Some(1500), 1599));
        assert!(is_finished(Some(1000), Some(1500), 1600));
        assert!(!is_finished(None, Some(1000), 4599));
        assert!(is_finished(None, Some(1000), 4600));
    }

    #[test]
    fn printing_a_post_shows_none_of_it() {
        assert_eq!(format!("{:?}", post("secret", 1, "secret")), "Post");
    }
}
