use pulldown_cmark::{Event, Options, Parser, Tag};
use rune::{Color, Span};

pub fn render(
    source: &str,
    caret: Option<usize>,
    accent: Color,
    tint: Color,
    muted: Color,
) -> Vec<Span> {
    let line = caret.map(|i| {
        let start = source[..i].rfind('\n').map_or(0, |n| n + 1);
        let end = source[i..].find('\n').map_or(source.len(), |n| n + i);
        start..=end
    });
    let mut spans = Vec::new();
    let parser = Parser::new_ext(source, Options::ENABLE_TASKLISTS);
    for (event, range) in parser.into_offset_iter() {
        let a = range.start;
        let raw = source[range].trim_end_matches(['\r', '\n']);
        let b = a + raw.len();
        let span = Span::new(a, b);
        let mut marker = |start, end| {
            if start >= end {
                return;
            }
            let syntax = Span::new(start, end).color(muted);
            spans.push(if line.as_ref().is_some_and(|l| l.contains(&start)) {
                syntax
            } else {
                syntax.size(0.1).color(Color::default())
            });
        };
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                let n = raw.len() - raw.trim_start_matches('#').len();
                let start = if n > 0 {
                    a + n + usize::from(raw[n..].starts_with(' '))
                } else {
                    a
                };
                marker(a, start);
                spans.push(Span::new(start, b).bold().size(match level as u8 {
                    1 => 22.,
                    2 => 19.,
                    _ => 16.,
                }));
            }
            Event::Start(tag @ (Tag::Strong | Tag::Emphasis)) => {
                let strong = matches!(tag, Tag::Strong);
                let n = if strong { 2 } else { 1 };
                marker(a, a + n);
                marker(b - n, b);
                let inner = Span::new(a + n, b - n);
                spans.push(if strong { inner.bold() } else { inner.italic() });
            }
            Event::Code(_) => {
                let n = raw.bytes().take_while(|c| *c == b'`').count();
                marker(a, a + n);
                marker(b - n, b);
                spans.push(Span::new(a + n, b - n).mono().color(accent).bg(tint, 2.));
            }
            Event::Start(Tag::CodeBlock(_)) => spans.push(span.mono().bg(tint, 2.)),
            Event::Start(Tag::BlockQuote(_)) => spans.push(span.italic().color(muted)),
            Event::Start(Tag::Link { .. }) => spans.push(span.color(accent).underline(accent)),
            Event::TaskListMarker(done) => {
                spans.push(span.bold().color(if done { muted } else { accent }))
            }
            _ => {}
        }
    }
    spans
}
