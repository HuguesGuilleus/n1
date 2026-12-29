use n1_html::{Call2, Html, js};
use n1_tool::DB;

use crate::op::Entity;
use crate::op::compo::{self, LOGIN_JS_CONNECTED};
use crate::{OpRequest, Result, front};

pub async fn auth_admin_render(_: &impl DB, r: OpRequest<()>) -> Result<String> {
    r.token.check_isadmin()?;

    let entities = r.common.entities.read().await;
    let mut users: Vec<_> = entities
        .iter()
        .filter_map(|entity| match entity.1 {
            Entity::User(user) => Some(user),
            _ => None,
        })
        .collect();
    users.sort_by_key(|user| &user.name);

    let lang = r.common.lang;
    let page = (
        ("html lang=", lang.code),
        ("head", front::HEAD, ("title", lang.auth_admin_administrators)),
        (
            "body",
            compo::goto_main(lang),
            (
                "header.fh.gap",
                ("h1.bl", lang.auth_admin_administrators),
                compo::header_menu_logged(lang),
            ),
            (
                "main id=main",
                ("div.mv id=out", ""),
                ("div.fh", compo::refresh(lang)),
                ("ul.p0 style='grid-template-columns: auto auto auto 1fr'", || {
                    users.iter().map(|&user| {
                        (
                            "li.mv.fh.p0.bbb.wfit",
                            ("div.bbb", "@", &user.name),
                            (
                                "div.bbb",
                                lang.auth_admin_isadmin,
                                " ",
                                if user.is_admin { lang.common_yes } else { lang.common_no },
                            ),
                            (
                                (
                                    "button.bg.bbb onclick=",
                                    Call2("s", user.itself.id, !user.is_admin),
                                ),
                                lang.auth_admin_toogle,
                            ),
                        )
                    })
                }),
            ),
        ),
        (
            "script",
            LOGIN_JS_CONNECTED,
            js!(
                const
                    {html compo::fetcher_json(lang)},
                    {html compo::REFRESH_JS},
                    s = (id, admin) => J(":auth.user.set.admin", {id, admin}, out)
            ),
        ),
    );

    Ok(page.render_page())
}
