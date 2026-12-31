use n1_html::Html;
use n1_tool::proto_http::StatusHTTP;

use crate::{Error, front};

/// Print the error in in HTML.
pub fn print_error_html(err: Error, status: StatusHTTP) -> String {
    let page = (
        "html lang=en",
        ("head", front::HEAD),
        (
            "body.msg",
            (
                "main.w.fv.gap",
                ("h1.bl", status.as_str()),
                || err.0.iter().map(|s| ("div", format!("--- {s:?}"))),
                (
                    "div.fh.gap",
                    ("a.bl href=/_ ", "Menu"),
                    ("a.bl href=/_auth_login", "Login"),
                    ("a.bl href=/_auth_logout", "Logout"),
                ),
            ),
            ("div", "\u{00A0}"),
        ),
    );

    page.render_page()
}
