use std::ops::Sub;

use crate::Html;

impl Html for () {
    fn render(&self, _: &mut String) {}
    fn size(&self) -> usize {
        0
    }
}

/* LEGACY VBERSION */

#[derive(Debug)]
pub struct HtmlZero {}

pub const H: HtmlZero = HtmlZero {};

impl Html for HtmlZero {
    fn render(&self, _: &mut String) {}
    fn size(&self) -> usize {
        0
    }
}

impl Sub<&'static str> for HtmlZero {
    type Output = HtmlNode<(), ()>;

    fn sub(self, tag: &'static str) -> Self::Output {
        Self::Output { tag, attr: (), child: () }
    }
}

impl<T: Html> std::ops::Add<T> for HtmlZero {
    type Output = HtmlNode<(), T>;

    fn add(self, rhs: T) -> Self::Output {
        Self::Output { tag: "", attr: (), child: rhs }
    }
}

pub struct HtmlNode<A: Html, T: Html> {
    pub tag: &'static str,
    pub attr: A,
    pub child: T,
}

impl<A: Html, B: Html, T: Html> Sub<B> for HtmlNode<A, T> {
    type Output = HtmlNode<H2<A, B>, T>;

    fn sub(self, rhs: B) -> Self::Output {
        Self::Output { tag: self.tag, attr: H2 { a: self.attr, b: rhs }, child: self.child }
    }
}

impl<A: Html, T: Html, U: Html> std::ops::Add<U> for HtmlNode<A, T> {
    type Output = HtmlNode<A, H2<T, U>>;

    fn add(self, rhs: U) -> Self::Output {
        Self::Output { tag: self.tag, attr: self.attr, child: H2 { a: self.child, b: rhs } }
    }
}

impl<A: Html, T: Html> Html for HtmlNode<A, T> {
    fn render(&self, buf: &mut String) {
        if self.tag == "" {
            return self.child.render(buf);
        }

        let (tags, attr) = self.tag.split_at(self.tag.find(" ").unwrap_or(self.tag.len()));
        let mut tags_iter = tags.split('.').peekable();
        let tag = tags_iter.next().unwrap();

        buf.push('<');
        buf.push_str(tag);
        if let Some(first_class) = tags_iter.next() {
            if tags_iter.peek().is_some() {
                buf.push_str(" class=\"");
                buf.push_str(first_class);
                for class in tags_iter {
                    buf.push(' ');
                    buf.push_str(class);
                }
                buf.push('"');
            } else {
                buf.push_str(" class=");
                buf.push_str(first_class);
            }
        }
        buf.push_str(attr);
        if self.attr.size() > 0 {
            self.attr.render(buf);
        }
        buf.push('>');

        self.child.render(buf);

        match tag {
            // Source: https://html.spec.whatwg.org/multipage/syntax.html#elements-2
            "area" | "base" | "br" | "col" | "embed" | "hr" | "img" | "input" | "link" | "meta"
            | "source" | "track" | "wbr" => {}
            "html" | "body" => {} // we chose to not close these tag
            _ => {
                buf.push_str("</");
                buf.push_str(tag);
                buf.push('>');
            }
        }
    }
    fn size(&self) -> usize {
        self.tag.len() + "< class=\"\"></>".len() + self.attr.size() + self.child.size()
    }
}

pub struct H2<A: Html, B: Html> {
    pub a: A,
    pub b: B,
}

impl<A: Html, B: Html> H2<A, B> {
    pub fn new(a: A, b: B) -> Self {
        H2 { a, b }
    }
}

impl<A: Html, B: Html> Html for H2<A, B> {
    fn render(&self, buf: &mut String) {
        self.a.render(buf);
        self.b.render(buf);
    }
    fn size(&self) -> usize {
        self.a.size() + self.b.size()
    }
}

impl<T: Html> Html for &[T] {
    fn render(&self, buf: &mut String) {
        for item in *self {
            item.render(buf);
        }
    }
    fn size(&self) -> usize {
        self.iter().map(|item| item.size()).sum()
    }
}
impl<T: Html> Html for [T; 1] {
    fn render(&self, buf: &mut String) {
        self[0].render(buf);
    }
    fn size(&self) -> usize {
        self[0].size()
    }
}

#[test]
fn html_test() {
    assert_eq!(
        [H - "html" + [H - "title.c" + r#""Fran & Freddie's Diner" <tasty@example.com>"#]]
            .render_page(),
        "<!DOCTYPE html><html><title class=c>&#34;Fran &amp; Freddie&#39;s Diner&#34; &lt;tasty@example.com&gt;</title>"
    )
}
