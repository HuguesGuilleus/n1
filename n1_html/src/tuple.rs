use crate::Html;

macro_rules! html_tuple {
    [  ( $($n:tt)* ) $($t:ident)* ] => {
        /// Write the markup and then each value without separator.
        impl<M: Markup $(, $t: Html)*> Html for (M $(, $t)*) {
            fn render(&self, buf: &mut String) {
                let tag = self.0.open(buf);
                $( self.$n.render(buf); )*
                tag_close(tag, buf);
            }
            fn size(&self) -> usize {
                self.0.markup_size() + self.1.size()
            }
        }
    };
}
html_tuple!((1) T1);
html_tuple!((1 2) T1 T2);
html_tuple!((1 2 3) T1 T2 T3);
html_tuple!((1 2 3 4) T1 T2 T3 T4);
html_tuple!((1 2 3 4 5) T1 T2 T3 T4 T5);
html_tuple!((1 2 3 4 5 6) T1 T2 T3 T4 T5 T6);
html_tuple!((1 2 3 4 5 6 7) T1 T2 T3 T4 T5 T6 T7);
html_tuple!((1 2 3 4 5 6 7 8) T1 T2 T3 T4 T5 T6 T7 T8);
html_tuple!((1 2 3 4 5 6 7 8 9) T1 T2 T3 T4 T5 T6 T7 T8 T9);
html_tuple!((1 2 3 4 5 6 7 8 9 10) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10);
html_tuple!((1 2 3 4 5 6 7 8 9 10 11) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11);
html_tuple!((1 2 3 4 5 6 7 8 9 10 11 12) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12);
html_tuple!((1 2 3 4 5 6 7 8 9 10 11 12 13) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13);
html_tuple!((1 2 3 4 5 6 7 8 9 10 11 12 13 14) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13 T14);
html_tuple!((1 2 3 4 5 6 7 8 9 10 11 12 13 14 15) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13 T14 T15);
html_tuple!((1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13 T14 T15 T16);

pub trait Markup {
    /// Write the tag
    fn open(&self, buf: &mut String) -> &'static str;

    /// Approxmimation of tag size.
    fn markup_size(&self) -> usize;
}

/// Write the markup with format: `tag.class1.class2... attribute1 attribute2...`
/// And return the tag.
impl Markup for &'static str {
    fn open(&self, buf: &mut String) -> &'static str {
        let tag = tag_open(self, buf);
        if tag != "" {
            buf.push('>');
        }
        tag
    }
    fn markup_size(&self) -> usize {
        self.len() * 2 + " class=\"\" ".len()
    }
}

macro_rules! markup_tuple {
    [  ( $($n:tt)* ) $($t:ident)* ] => {
        /// Same format [`&static str`] but write atribute 1... in the markup.
        impl<$($t:$crate::Html),*> Markup for (&'static str $(, $t)*) {
            fn open(&self, buf: &mut String) -> &'static str {
                let tag = tag_open(self.0, buf);
                $( self.$n.render(buf); )*
                if tag != "" {
                    buf.push('>');
                }
                tag
            }
            fn markup_size(&self) -> usize {
                self.0.len() * 2 + "< class=\"\">".len()
                $(+ self.$n.size() )*
            }
        }
	};
}
markup_tuple!((1) T1);
markup_tuple!((1 2) T1 T2);
markup_tuple!((1 2 3) T1 T2 T3);
markup_tuple!((1 2 3 4) T1 T2 T3 T4);
markup_tuple!((1 2 3 4 5) T1 T2 T3 T4 T5);
markup_tuple!((1 2 3 4 5 6) T1 T2 T3 T4 T5 T6);
markup_tuple!((1 2 3 4 5 6 7) T1 T2 T3 T4 T5 T6 T7);
markup_tuple!((1 2 3 4 5 6 7 8) T1 T2 T3 T4 T5 T6 T7 T8);
markup_tuple!((1 2 3 4 5 6 7 8 9) T1 T2 T3 T4 T5 T6 T7 T8 T9);
markup_tuple!((1 2 3 4 5 6 7 8 9 10) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10);
markup_tuple!((1 2 3 4 5 6 7 8 9 10 11) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11);
markup_tuple!((1 2 3 4 5 6 7 8 9 10 11 12) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12);
markup_tuple!((1 2 3 4 5 6 7 8 9 10 11 12 13) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13);
markup_tuple!((1 2 3 4 5 6 7 8 9 10 11 12 13 14) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13 T14);
markup_tuple!((1 2 3 4 5 6 7 8 9 10 11 12 13 14 15) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13 T14 T15);
markup_tuple!((1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10 T11 T12 T13 T14 T15 T16);

pub fn tag_open(tag: &'static str, buf: &mut String) -> &'static str {
    if tag == "" {
        return "";
    }

    let (tags, attr) = tag.split_at(tag.find(" ").unwrap_or(tag.len()));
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

    tag
}

pub fn tag_close(tag: &'static str, buf: &mut String) {
    match tag {
        "" => {}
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
