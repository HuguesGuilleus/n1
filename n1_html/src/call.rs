use crate::{DirectHTML, Html};

macro_rules! call {
    ($name:ident ( $($n:tt)+ ) $($t:ident )+ ) => {
        pub struct $name<$($t: HtmlJson),+>(pub &'static str, $(pub $t),+);

        impl<$($t: HtmlJson),+> Html for $name<$($t),+> {
            fn render(&self, buf: &mut String) {
                buf.push_str("'");
                buf.push_str(self.0);
                buf.push_str("(");

                $(
                    self.$n.json(buf);
                    buf.push_str(",");
                )+

                buf.pop();
                buf.push_str(")'");
            }
            fn size(&self) -> usize {
                2 + self.0.len() + 1 $( + self.$n.json_size() + 1 )+ -1 + 2
            }
        }
    };
}

call!(Call1 (1) T1);
call!(Call2 (1 2) T1 T2);
call!(Call3 (1 2 3) T1 T2 T3);
call!(Call4 (1 2 3 4) T1 T2 T3 T4);
call!(Call5 (1 2 3 4 5 ) T1 T2 T3 T4 T5);
call!(Call6 (1 2 3 4 5 6) T1 T2 T3 T4 T5 T6);
call!(Call7 (1 2 3 4 5 6 7) T1 T2 T3 T4 T5 T6 T7);
call!(Call8 (1 2 3 4 5 6 7 8) T1 T2 T3 T4 T5 T6 T7 T8);
call!(Call9 (1 2 3 4 5 6 7 8 9) T1 T2 T3 T4 T5 T6 T7 T8 T9);
call!(Call10 (1 2 3 4 5 6 7 8 9 10) T1 T2 T3 T4 T5 T6 T7 T8 T9 T10);

/// Produce safe JSON value to inject into HTML.
pub trait HtmlJson {
    fn json(&self, buf: &mut String);
    fn json_size(&self) -> usize {
        1000
    }
}

impl HtmlJson for bool {
    fn json(&self, buf: &mut String) {
        if *self {
            buf.push_str("true");
        } else {
            buf.push_str("false");
        }
    }
    fn json_size(&self) -> usize {
        if *self { 4 } else { 5 }
    }
}

impl HtmlJson for &str {
    fn json(&self, buf: &mut String) {
        buf.push('"');
        for b in self.chars() {
            match b {
                '\\' => buf.push_str("\\\\"),
                '\n' => buf.push_str("\\n"),
                '\r' => buf.push_str("\\r"),
                '\t' => buf.push_str("\\t"),
                '"' => buf.push_str("\\x22"),
                '<' => buf.push_str("\\x3C"),
                '>' => buf.push_str("\\x3E"),
                '&' => buf.push_str("\\x26"),
                _ => buf.push(b),
            }
        }
        buf.push('"');
    }
    fn json_size(&self) -> usize {
        // let mut acc =
        self.chars()
            .map(|c| match c {
                '"' => 2,
                '\\' => 2,
                '\n' => 2,
                '\r' => 2,
                '\t' => 2,
                '<' => 4,
                '>' => 4,
                '&' => 4,
                _ => 1,
            })
            .sum::<usize>()
            + 2
    }
}

impl HtmlJson for DirectHTML<'static> {
    fn json(&self, buf: &mut String) {
        buf.push_str(self.0);
    }
}

macro_rules! impl_json_nb {
    ($t:ty) => {
        impl HtmlJson for $t {
            fn json(&self, buf: &mut String) {
                use std::fmt::Write;
                write!(buf, "{}", *self).unwrap();
            }
            fn json_size(&self) -> usize {
                #[allow(unused_comparisons)]
                if *self == 0 {
                    1
                } else if *self < 0 {
                    1 + (self - 1).ilog10() as usize + 1
                } else {
                    self.ilog10() as usize + 1
                }
            }
        }
    };
}
impl_json_nb!(u8);
impl_json_nb!(u16);
impl_json_nb!(u32);
impl_json_nb!(u64);
impl_json_nb!(usize);
impl_json_nb!(i8);
impl_json_nb!(i16);
impl_json_nb!(i32);
impl_json_nb!(i64);
impl_json_nb!(isize);

#[test]
fn test() {
    let mut buf = String::new();
    Call4("foo", 1, true, "<>", DirectHTML("event")).render(&mut buf);
    assert_eq!(r#"'foo(1,true,"\x3C\x3E",event)'"#, buf.as_str());
}
