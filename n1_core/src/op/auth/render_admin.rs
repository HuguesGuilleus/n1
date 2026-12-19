use n1_html::{H, Html, js};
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
    let console = [H - "html lang=" - lang.code
        + [H - "head" + front::HEAD + [H - "title" + lang.auth_admin_administrators]]
        + [H - "body"
            + compo::goto_main(lang)
            + [H - "header.fh.gap"
                + [H - "h1.bl" + lang.auth_admin_administrators]
                + compo::header_menu_logged(lang)
                + ""]
            + [H - "main id=main"
                + [H - "output id=out"]
                + [H - "ul.p0"
                    + (|| {
                        users.iter().map(|&user| {
                            H - "li.fh.gap.mv"
                                + [H - "span" + &user.name]
                                + [H - "span"
                                    + lang.auth_admin_isadmin
                                    + " "
                                    + if user.is_admin {
                                        lang.common_yes
                                    } else {
                                        lang.common_no
                                    }]
                                + [H - "button.bg onclick=s("
                                    - user.itself.id
                                    - ","
                                    - !user.is_admin
                                    - ")"
                                    + lang.auth_admin_toogle]
                        })
                    })
                    + ""]
                + ""]
            + [H - "script"
                + LOGIN_JS_CONNECTED
                + js!(
                    const
                        {html compo::fetcher_js(lang)},
                        s = (id, admin) => F(fetch(":auth.user.set.admin", {
                                method: "PUT",
                                body: JSON.stringify({id, admin})
                            }), out)
                )]
            + ""]
        + ""]
    .render_page();

    Ok(console)
}
