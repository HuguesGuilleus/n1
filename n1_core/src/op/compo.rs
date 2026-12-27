//! Common components for the web interface.

use n1_html::{DirectHTML, H, Html, js, js_const};

use super::Lang;

/// Create link to `#main` for accessibility.
pub fn goto_main(lang: &Lang) -> impl Html {
    [H - "a.bl href=#main" + lang.common_gotomain]
}

/// Anchors for the header menu (at right).
/// Use with [`LOGIN_JS`] JS script.
pub fn header_menu(lang: &Lang) -> impl Html {
    [H + [H - "a.bl.mlauto.needNoAuth href=/_auth_login" + lang.login_title]
        + [H - "a.bl.mlauto.needAuth href=/_auth_logout" + lang.logout_title]
        + [H - "a.bl.needAuth href=/_" + lang.common_menu]]
}

/// Anchors for the header menu (at right).
/// Assume that user is logged.
/// No need additional script.
pub fn header_menu_logged(lang: &Lang) -> impl Html {
    [H + [H - "a.bl.mlauto href=/_auth_logout" + lang.logout_title]
        + [H - "a.bl.needAuth href=/_" + lang.common_menu]]
}

/// Create the refresh anchor.
pub fn refresh(lang: &Lang) -> impl Html {
    ("a id=refresh href=''", lang.common_refresh)
}

/// Add link to home page for the public page footer.
pub fn footer_home(lang: &Lang) -> impl Html {
    [H - "div.mv.fh" + [H - "a.bl href=/ " + lang.common_home]]
}

/// Pass on all time element to set their datetime and text with internationalized formatting.
pub const TIME_JS: DirectHTML = js_const! {
    document.querySelectorAll("time").forEach(_time => {
        const _date = new Date(parseInt(_time.innerText) * 1000);
        _time.datetime = _date.toJSON();
        _time.innerText = new Intl.DateTimeFormat(document.documentElement.lang, {
            dateStyle: "full",
            timeStyle: "long"
        }).format(_date);
    });
};

/// Add to js to manage user authentication state.
pub const LOGIN_JS: DirectHTML = js_const! {
    document.body.dataset.auth=this.auth=!!localStorage.getItem("auth");
    new BroadcastChannel("auth").onmessage = _ => location.reload();
};

/// Add JS to manage login/logout event.
pub const LOGIN_JS_CONNECTED: DirectHTML = js_const! {
    new BroadcastChannel("auth").onmessage = _ => location.reload();
};

/// Define `F` a JS function to handle request promise.
/// Define it within a constant declaration block.
///
/// Can use [`REFRESH_JS`].
pub fn fetcher_js(lang: &'static Lang) -> impl Html {
    js! {
        F = (p, o, B) => (
            typeof refreshSet === "undefined" ? (refreshSet = _ => {}) : 0,
            refreshSet(1),
            o.innerText = {extern lang.js_waiting},
            p.then(async r => {
                if (r.ok) return o.innerText = {extern lang.js_ok}, B ? r.blob() : r.json();
                else throw await r.text();
            }).catch(e => {
                o.innerText = {extern lang.js_error} + e;
                throw e;
            }).finally(_ => refreshSet(-1))
        )
    }
}

/// Define `J` a JS function to makee api request.
/// `await J("url", {...}, out)`
///
/// Like [`fetcher_js`] but for API requests.
/// Define it within a constant declaration.
/// Need [`REFRESH_JS`].
pub fn fetcher_json(lang: &'static Lang) -> impl Html {
    js! {
        J = (u, b, og, o) => (
            refreshSet(1),
            o = document.createElement("div"),
            og.append(o),
            o.innerText = u + " => " + {extern lang.js_waiting},
            fetch(u, {
                method: "PUT",
                headers: {
                    "Content-Type": "application/json"
                },
                body: JSON.stringify(b),
            }).then(async r => {
                if (r.ok) return o.innerText = u + " => " + {extern lang.js_ok}, r.json();
                else throw await r.text();
            }).catch(e => {
                o.innerText = u + " => " + {extern lang.js_error} + e;
                throw e;
            }).finally(_ => refreshSet(-1)),
        )
    }
}

// Set the variable `R` and `refreshSet`.
pub const REFRESH_JS: DirectHTML = js_const! {
    refreshSet = (
        globalThis.R = 0,
        (v) => refresh.dataset.r = (globalThis.R += v)
    )
};

pub const NEW_ELEMENT_JS: DirectHTML = js_const! {
    N = (type, o, ...c) => {
        const [t, ...n] = type.split({regexp "\\.(\\w+)"}),
            e = document.createElement(t || "div");
        e.classList.add(...n.filter(x => x));
        e.append(...c);
        Object.assign(e, o || {});
        return e;
    }
};
