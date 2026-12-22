mod call;
mod js;
mod js_const;

pub use call::*;

pub trait Html {
    fn render(&self, buf: &mut String);

    fn render_page(&self) -> String {
        const DOCTYPE: &str = "<!DOCTYPE html>";
        let mut buf = String::with_capacity(DOCTYPE.len() + self.size());
        buf.push_str(DOCTYPE);
        self.render(&mut buf);
        buf
    }

    /// Evaluate the size of an render element.
    /// Can be oversize.
    fn size(&self) -> usize {
        100
    }
}

impl Html for String {
    fn render(&self, buf: &mut String) {
        self.as_str().render(buf);
    }
    fn size(&self) -> usize {
        self.as_str().size()
    }
}
impl Html for &String {
    fn render(&self, buf: &mut String) {
        self.as_str().render(buf);
    }
    fn size(&self) -> usize {
        self.as_str().size()
    }
}
impl Html for &str {
    fn render(&self, buf: &mut String) {
        for c in self.chars() {
            match c {
                '<' => buf.push_str("&lt;"),
                '>' => buf.push_str("&gt;"),
                '&' => buf.push_str("&amp;"),
                '"' => buf.push_str("&#34;"),
                '\'' => buf.push_str("&#39;"),
                _ => buf.push(c),
            }
        }
    }

    fn size(&self) -> usize {
        self.as_bytes()
            .iter()
            .map(|b| match b {
                b'<' => 5,
                b'>' => 5,
                b'&' => 5,
                b'\"' => 5,
                b'\'' => 5,
                _ => 1,
            })
            .sum()
    }
}

impl Html for bool {
    fn render(&self, buf: &mut String) {
        if *self {
            buf.push_str("true");
        } else {
            buf.push_str("false");
        }
    }

    fn size(&self) -> usize {
        if *self {
            "true".len()
        } else {
            "false".len()
        }
    }
}

/// HTML block direct injected in the output without escape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectHTML<'a>(pub &'a str);
impl<'a> Html for DirectHTML<'a> {
    fn render(&self, buf: &mut String) {
        buf.push_str(self.0);
    }
    fn size(&self) -> usize {
        self.0.len()
    }
}

/// JS ident or keyword, add space if need and write this.
pub struct DirectJSWord<'a>(pub &'a str);
impl<'a> Html for DirectJSWord<'a> {
    fn render(&self, buf: &mut String) {
        match buf.as_bytes().last() {
            Some(b'_' | b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z') => {
                buf.push(' ');
            }
            _ => {}
        }
        buf.push_str(self.0);
    }
    fn size(&self) -> usize {
        self.0.len()
    }
}

impl<T: Html> Html for Option<T> {
    fn render(&self, buf: &mut String) {
        if let Some(sub) = self {
            sub.render(buf);
        }
    }
    fn size(&self) -> usize {
        match self {
            Some(sub) => sub.size(),
            None => 0,
        }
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

impl Html for () {
    fn render(&self, _: &mut String) {}
    fn size(&self) -> usize {
        0
    }
}
impl<T0: Html, T1: Html> Html for (T0, T1) {
    fn render(&self, buf: &mut String) {
        self.0.render(buf);
        self.1.render(buf);
    }
    fn size(&self) -> usize {
        self.0.size() + self.1.size()
    }
}

macro_rules! impl_nb {
    ($t:ty) => {
        impl Html for $t {
            fn render(&self, buf: &mut String) {
                use std::fmt::Write;
                write!(buf, "{}", self).unwrap();
            }
        }
    };
}
impl_nb!(u8);
impl_nb!(u16);
impl_nb!(u32);
impl_nb!(u64);
impl_nb!(usize);
impl_nb!(i8);
impl_nb!(i16);
impl_nb!(i32);
impl_nb!(i64);
impl_nb!(isize);

impl<F: Fn() -> I, I: Iterator<Item = U>, U: Html> Html for F {
    fn render(&self, buf: &mut String) {
        for item in (self)() {
            item.render(buf);
        }
    }
    fn size(&self) -> usize {
        (self)().map(|item| item.size()).sum()
    }
}

pub struct HtmlFn<F: Fn(&mut String)> {
    pub render_fn: F,
    pub len: usize,
}

impl<F: Fn(&mut String)> Html for HtmlFn<F> {
    fn render(&self, buf: &mut String) {
        (self.render_fn)(buf);
    }
    fn size(&self) -> usize {
        self.len
    }
}

/* HTML Node */

#[derive(Debug)]
pub struct HtmlZero {}

pub const H: HtmlZero = HtmlZero {};

impl Html for HtmlZero {
    fn render(&self, _: &mut String) {}
    fn size(&self) -> usize {
        0
    }
}

impl std::ops::Sub<&'static str> for HtmlZero {
    type Output = HtmlNode<(), ()>;

    fn sub(self, tag: &'static str) -> Self::Output {
        Self::Output {
            tag,
            attr: (),
            child: (),
        }
    }
}

impl<T: Html> std::ops::Add<T> for HtmlZero {
    type Output = HtmlNode<(), T>;

    fn add(self, rhs: T) -> Self::Output {
        Self::Output {
            tag: "",
            attr: (),
            child: rhs,
        }
    }
}

pub struct HtmlNode<A: Html, T: Html> {
    tag: &'static str,
    attr: A,
    child: T,
}

impl<A: Html, T: Html, U: Html> std::ops::Sub<U> for HtmlNode<A, T> {
    type Output = HtmlNode<(A, U), T>;

    fn sub(self, rhs: U) -> Self::Output {
        Self::Output {
            tag: self.tag,
            attr: (self.attr, rhs),
            child: self.child,
        }
    }
}

impl<A: Html, T: Html, U: Html> std::ops::Add<U> for HtmlNode<A, T> {
    type Output = HtmlNode<A, (T, U)>;

    fn add(self, rhs: U) -> Self::Output {
        Self::Output {
            tag: self.tag,
            attr: self.attr,
            child: (self.child, rhs),
        }
    }
}

impl<A: Html, T: Html> Html for HtmlNode<A, T> {
    fn render(&self, buf: &mut String) {
        if self.tag == "" {
            return self.child.render(buf);
        }

        let (tags, attr) = self
            .tag
            .split_at(self.tag.find(" ").unwrap_or(self.tag.len()));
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

pub struct FnIterator<F, I, T>
where
    F: Fn() -> I,
    I: Iterator<Item = T>,
    T: Html,
{
    pub f: F,
}
impl<F, I, T> Html for FnIterator<F, I, T>
where
    F: Fn() -> I,
    I: Iterator<Item = T>,
    T: Html,
{
    fn render(&self, buf: &mut String) {
        for v in (self.f)() {
            v.render(buf);
        }
    }
    fn size(&self) -> usize {
        (self.f)().map(|v| v.size()).sum()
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

/// Add quote and escape content.
/// Use it for markup attribute.
pub struct Q<H: Html>(pub H);

impl<H: Html> Html for Q<H> {
    fn render(&self, buf: &mut String) {
        buf.push('"');
        self.0.render(buf);
        buf.push('"');
    }

    fn size(&self) -> usize {
        2 + self.0.size()
    }
}

/// Encode the value as JSON.
pub struct J<T>(pub T);

impl Html for J<bool> {
    fn render(&self, buf: &mut String) {
        buf.push_str(if self.0 { "true" } else { "false" });
    }
    fn size(&self) -> usize {
        if self.0 {
            4
        } else {
            5
        }
    }
}

impl Html for J<&str> {
    fn render(&self, buf: &mut String) {
        buf.push('"');
        for b in self.0.chars() {
            match b {
                '\\' => buf.push_str("\\\\"),
                '\n' => buf.push_str("\\n"),
                '\r' => buf.push_str("\\r"),
                '\t' => buf.push_str("\\t"),
                '"' => buf.push_str("\x22"),
                '<' => buf.push_str("\x3C"),
                '>' => buf.push_str("\x3E"),
                '&' => buf.push_str("\x26"),
                _ => buf.push(b),
            }
        }
        buf.push('"');
    }
    fn size(&self) -> usize {
        self.0
            .chars()
            .map(|c| match c {
                '\\' => 2,
                '\n' => 3,
                '\r' => 3,
                '\t' => 3,
                '"' => 3,
                '<' => 3,
                '>' => 3,
                '&' => 3,
                _ => 1,
            })
            .sum::<usize>()
            + 2
    }
}

impl Html for J<DirectHTML<'static>> {
    fn render(&self, buf: &mut String) {
        buf.push('"');
        self.0.render(buf);
        buf.push('"');
    }
    fn size(&self) -> usize {
        self.0.size() + 2
    }
}

macro_rules! impl_j_nb {
    ($t:ty) => {
        impl Html for J<$t> {
            fn render(&self, buf: &mut String) {
                use std::fmt::Write;
                write!(buf, "{}", self.0).unwrap();
            }
            fn size(&self) -> usize {
                self.0.ilog10() as usize + 1
            }
        }
    };
}
impl_j_nb!(u8);
impl_j_nb!(u16);
impl_j_nb!(u32);
impl_j_nb!(u64);
impl_j_nb!(usize);
impl_j_nb!(i8);
impl_j_nb!(i16);
impl_j_nb!(i32);
impl_j_nb!(i64);
impl_j_nb!(isize);

/// Wrap a value and assert that it implements the `Html` trait.
/// This is useful for ensuring that a value can be rendered as HTML within the `js!` macro.
pub struct AssertHtml<T: Html>(pub T);

impl<T: Html> Html for AssertHtml<T> {
    fn render(&self, buf: &mut String) {
        self.0.render(buf);
    }
    fn size(&self) -> usize {
        self.0.size()
    }
}
