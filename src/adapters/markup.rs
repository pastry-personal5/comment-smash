//! Reads the markup of a live post into our own few kinds of text. The markup is untrusted:
//! anything not listed here is dropped with all it holds, and reported.

use crate::domain::live_text::{Block, BlockKind, Span};

/// Elements whose text is shown without their styling.
const PLAIN: [&str; 15] = [
    "span", "abbr", "aside", "div", "section", "time", "small", "sup", "sub", "u", "s", "cite",
    "ul", "ol", "wbr",
];
/// Elements without content or an end.
const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track",
];
/// Elements whose content is not markup.
const RAW: [&str; 5] = ["script", "style", "textarea", "title", "noscript"];

/// The blocks, and whether something was left out that the viewer should know about.
pub fn read(markup: &str) -> (Vec<Block>, bool) {
    let mut reader = Reader::default();
    reader.read(markup);
    reader.end_block();
    (reader.blocks, reader.is_partial)
}

#[derive(Default)]
struct Reader {
    blocks: Vec<Block>,
    spans: Vec<Span>,
    kind: Option<BlockKind>,
    bold: u32,
    italic: u32,
    quote: u32,
    link: Option<String>,
    is_partial: bool,
}

impl Reader {
    fn read(&mut self, mut rest: &str) {
        while let Some(start) = rest.find('<') {
            self.text(&rest[..start]);
            rest = &rest[start..];
            if rest.starts_with("<!--") {
                rest = rest.find("-->").map_or("", |end| &rest[end + 3..]);
                continue;
            }
            let Some(tag) = Tag::read(rest) else {
                // A lone “<” is text.
                self.text("<");
                rest = &rest[1..];
                continue;
            };
            rest = &rest[tag.length..];
            if tag.is_end {
                self.end(&tag.name);
            } else if !self.start(&tag) {
                self.is_partial |= !matches!(tag.name.as_str(), "script" | "style");
                if !VOID.contains(&tag.name.as_str()) {
                    rest = after(rest, &tag.name);
                }
            }
        }
        self.text(rest);
    }

    /// Returns whether the element is one we show.
    fn start(&mut self, tag: &Tag) -> bool {
        match tag.name.as_str() {
            "p" | "div" | "aside" | "section" | "ul" | "ol" => self.end_block(),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => self.begin(BlockKind::Heading),
            "li" => self.begin(BlockKind::ListItem),
            "blockquote" => {
                self.end_block();
                self.quote += 1;
            }
            "br" => self.push("\n"),
            "hr" => self.end_block(),
            "strong" | "b" => self.bold += 1,
            "em" | "i" => self.italic += 1,
            "a" => {
                self.link = tag.link.clone().filter(|link| is_safe(link));
            }
            name => return PLAIN.contains(&name),
        }
        true
    }

    fn end(&mut self, name: &str) {
        match name {
            "p" | "div" | "aside" | "section" => self.end_block(),
            "ul" | "ol" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.end_block();
                self.kind = None;
            }
            "blockquote" => {
                self.end_block();
                self.quote = self.quote.saturating_sub(1);
            }
            "strong" | "b" => self.bold = self.bold.saturating_sub(1),
            "em" | "i" => self.italic = self.italic.saturating_sub(1),
            "a" => self.link = None,
            _ => {}
        }
    }

    fn begin(&mut self, kind: BlockKind) {
        self.end_block();
        self.kind = Some(kind);
    }

    fn end_block(&mut self) {
        let mut spans = std::mem::take(&mut self.spans);
        let usual = if self.quote > 0 {
            BlockKind::Quote
        } else {
            BlockKind::Paragraph
        };
        if let Some(last) = spans.last_mut() {
            last.text.truncate(last.text.trim_end().len());
        }
        if spans.iter().any(|span| !span.text.trim().is_empty()) {
            // Kept until there is text, because a list item can hold it in a paragraph.
            let kind = self.kind.take().unwrap_or(usual);
            self.blocks.push(Block { kind, spans });
        }
    }

    /// Adds text as a browser would show it: runs of white space count as one space.
    fn text(&mut self, raw: &str) {
        let mut shown = String::new();
        let mut after_space = self
            .spans
            .last()
            .is_none_or(|span| span.text.ends_with([' ', '\n']));
        for letter in decode(raw).chars() {
            // A no-break space is not one that browsers join.
            if letter.is_ascii_whitespace() {
                if !after_space {
                    shown.push(' ');
                }
                after_space = true;
            } else if !letter.is_control() {
                shown.push(letter);
                after_space = false;
            }
        }
        if !shown.is_empty() {
            self.push(&shown);
        }
    }

    fn push(&mut self, text: &str) {
        let (is_bold, is_italic) = (self.bold > 0, self.italic > 0);
        if let Some(last) = self.spans.last_mut()
            && (last.is_bold, last.is_italic, &last.link) == (is_bold, is_italic, &self.link)
        {
            last.text.push_str(text);
            return;
        }
        self.spans.push(Span {
            text: text.into(),
            is_bold,
            is_italic,
            link: self.link.clone(),
        });
    }
}

struct Tag {
    /// In lower case.
    name: String,
    is_end: bool,
    link: Option<String>,
    /// How much of the markup it takes.
    length: usize,
}

impl Tag {
    /// Reads the tag at the start of the markup.
    fn read(markup: &str) -> Option<Self> {
        let inner = markup.strip_prefix('<')?;
        let (is_end, inner) = match inner.strip_prefix('/') {
            Some(inner) => (true, inner),
            None => (false, inner),
        };
        if !inner.starts_with(|first: char| first.is_ascii_alphabetic()) {
            return None;
        }
        // A “>” inside a quoted value does not end the tag.
        let mut quote = None;
        let end = inner.char_indices().find_map(|(at, letter)| {
            match quote {
                Some(open) if open == letter => quote = None,
                Some(_) => {}
                None if letter == '>' => return Some(at),
                None if matches!(letter, '"' | '\'') => quote = Some(letter),
                None => {}
            }
            None
        })?;
        let content = &inner[..end];
        let is_name = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
        let name_end = content.find(|letter| !is_name(letter));
        let (name, attributes) = content.split_at(name_end.unwrap_or(content.len()));
        Some(Self {
            name: name.to_ascii_lowercase(),
            is_end,
            link: attribute(attributes, "href").map(|link| decode(link).trim().to_owned()),
            length: markup.len() - inner.len() + end + 1,
        })
    }
}

/// The value of an attribute that is in quotes.
fn attribute<'a>(mut attributes: &'a str, wanted: &str) -> Option<&'a str> {
    while let Some(equals) = attributes.find('=') {
        let name = attributes[..equals].split_whitespace().last();
        let value = attributes[equals + 1..].trim_start();
        let quote = value.chars().next().filter(|q| matches!(q, '"' | '\''))?;
        let (value, rest) = value[1..].split_once(quote)?;
        if name.is_some_and(|name| name.eq_ignore_ascii_case(wanted)) {
            return Some(value);
        }
        attributes = rest;
    }
    None
}

/// What follows the element that was just opened. Without its end, nothing does.
fn after<'a>(markup: &'a str, name: &str) -> &'a str {
    let is_raw = RAW.contains(&name);
    let mut depth = 1;
    let mut rest = markup;
    while let Some(start) = rest.find('<') {
        rest = &rest[start..];
        let Some(tag) = Tag::read(rest) else {
            rest = &rest[1..];
            continue;
        };
        rest = &rest[tag.length..];
        if tag.name == name {
            if tag.is_end {
                depth -= 1;
            } else if !is_raw {
                depth += 1;
            }
            if depth == 0 {
                return rest;
            }
        }
    }
    ""
}

/// Only links that `open` shows in a browser.
pub fn is_safe(link: &str) -> bool {
    reqwest::Url::parse(link).is_ok_and(|url| url.scheme() == "https" && url.has_host())
}

/// Reads the few entities that text in UTF-8 still needs. Others stay as they are.
fn decode(text: &str) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        decoded.push_str(&rest[..start]);
        rest = &rest[start..];
        let letter = rest[1..].split_once(';').and_then(|(name, after)| {
            let letter = match name {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                "nbsp" => '\u{a0}',
                "ndash" => '–',
                "mdash" => '—',
                "hellip" => '…',
                "lsquo" => '‘',
                "rsquo" => '’',
                "ldquo" => '“',
                "rdquo" => '”',
                _ => {
                    let number = name.strip_prefix('#')?;
                    let code = match number.strip_prefix(['x', 'X']) {
                        Some(number) => u32::from_str_radix(number, 16),
                        None => number.parse(),
                    };
                    char::from_u32(code.ok()?)?
                }
            };
            Some((letter, after))
        });
        match letter {
            Some((letter, after)) => {
                decoded.push(letter);
                rest = after;
            }
            None => {
                decoded.push('&');
                rest = &rest[1..];
            }
        }
    }
    decoded + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One line for each block, with marks for what its spans are.
    fn shown(markup: &str) -> (Vec<String>, bool) {
        let (blocks, is_partial) = read(markup);
        let lines = blocks.iter().map(|block| {
            let spans = block.spans.iter().map(|span| {
                let mut text = span.text.clone();
                if span.is_bold {
                    text = format!("*{text}*");
                }
                if span.is_italic {
                    text = format!("_{text}_");
                }
                match &span.link {
                    Some(link) => format!("[{text}]({link})"),
                    None => text,
                }
            });
            let mark = match block.kind {
                BlockKind::Paragraph => "",
                BlockKind::Heading => "# ",
                BlockKind::ListItem => "- ",
                BlockKind::Quote => "> ",
            };
            format!("{mark}{}", spans.collect::<String>())
        });
        (lines.collect(), is_partial)
    }

    #[test]
    fn text_keeps_its_words_and_styles() {
        let (lines, is_partial) = shown(
            "<h2>Half  time</h2>\n<p><strong>67 min:</strong> A <em>very</em> long\n ball &amp; \
             a&nbsp;shot.<br/>Next &lt;line&gt; &#8211; &unknown; &</p><ul><li>One</li><li><b>Two\
             </b></li></ul><blockquote class=\"quoted\"><p>Said so</p></blockquote>End",
        );
        let expected = [
            "# Half time",
            "*67 min:* A _very_ long ball & a\u{a0}shot.\nNext <line> – &unknown; &",
            "- One",
            "- *Two*",
            "> Said so",
            "End",
        ];
        assert_eq!(lines, expected);
        assert!(!is_partial);
    }

    #[test]
    fn a_place_to_break_a_word_hides_nothing() {
        let (lines, is_partial) = shown("<p>One<wbr>word</p><p>After</p>");
        assert_eq!(lines, ["Oneword", "After"]);
        assert!(!is_partial);
    }

    #[test]
    fn a_paragraph_in_a_list_item_keeps_its_bullet() {
        let markup = "<ul> <li><p>One</p></li> <li></li></ul><p>After</p>";
        assert_eq!(shown(markup).0, ["- One", "After"]);
    }

    #[test]
    fn scripts_styles_and_unsafe_links_are_dropped() {
        let (lines, is_partial) = shown(
            "<p>Safe<script>if (a < b) { alert('<p>no</p>') }</script><style>p { x: y }</style> \
             <a href='javascript:alert(1)'>one</a> <a href=\"http://example.com/\">two</a> \
             <a title=\"a > b\" href=\"https://example.com/?a=1&amp;b=2\">three</a> \
             <a href=\"file:///etc\">four</a><!-- <p>hidden</p> --></p>",
        );
        let expected = ["Safe one two [three](https://example.com/?a=1&b=2) four"];
        assert_eq!(lines, expected);
        // Nothing that the viewer would miss.
        assert!(!is_partial);
    }

    #[test]
    fn content_that_cannot_be_shown_is_left_out_whole_and_reported() {
        for hidden in [
            "<figure><img src=\"https://x\"><figcaption>no</figcaption></figure>",
            "<table><tr><td>no<table></table></td></tr></table>",
            "<iframe src=\"https://x\">no</iframe>",
            "<gu-atom data-x='<p>'>no</gu-atom>",
            "<img alt=\"no\">",
            "<link href=\"https://x\">",
        ] {
            let (lines, is_partial) = shown(&format!("<p>Before</p>{hidden}<p>After</p>"));
            assert_eq!(lines, ["Before", "After"], "{hidden}");
            assert!(is_partial, "{hidden}");
        }
    }

    #[test]
    fn broken_markup_ends_without_a_crash() {
        for markup in [
            "<",
            "<p",
            "</",
            "<p>é<",
            "<figure><p>x",
            "</p></b></a>é",
            "<a href=\"é",
            "<!--",
            "&#xFFFFFFFF;",
            "&;",
            "1 < 2",
        ] {
            shown(markup);
        }
        assert_eq!(shown("1 < 2 & 3").0, ["1 < 2 & 3"]);
        assert_eq!(shown("a<figure><p>x"), (vec!["a".to_owned()], true));
    }
}
