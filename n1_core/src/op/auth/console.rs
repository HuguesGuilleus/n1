use std::iter::once;

use n1_html::{H, Html, js};
use n1_tool::DB;

use crate::{
    OpRequest, Result, front,
    op::{AppID, Entity, User, can_read, compo},
};

pub async fn auth_admin_user(_: &impl DB, r: OpRequest<()>) -> Result<String> {
    r.token.check_isadmin()?;

    let entities = r.common.entities.read().await;
    let mut users: Vec<&User> = entities
        .values()
        .filter_map(|entity| match entity {
            Entity::User(user) => Some(user),
            _ => None,
        })
        .collect();
    users.sort_by_key(|user| &user.name);

    let lang = r.common.lang;
    let console = [H - "html lang=" - lang.code
        + [H - "head" + front::HEAD + [H - "title" + lang.auth_admin_global]]
        + [H - "body"
            + compo::goto_main(lang)
            + [H - "header.fh"
                + [H - "h1.bl" + lang.auth_admin_global]
                + compo::header_menu_logged(lang)
                + ""]
            + [H - "main id=main"
                + [H - "table"
                    + [H + || {
                        users.iter().map(|user| {
                            H + [H - "tr"
                                + [H - "td rowspan=" - (user.groups().count() + 1)
                                    + "#"
                                    + user.id
                                    + " @"
                                    + &user.name]
                                + [H - "td" + ""]
                                + [H - "td" + || once(can_read(user.access, AppID::Bio))]]
                                + || {
                                    user.groups().map(|group| {
                                        H - "tr"
                                            + [H - "td"
                                                + entities
                                                    .get(&group)
                                                    .unwrap_or(&Entity::None(0))
                                                    .name()]
                                            + [H - "td" + "$"]
                                    })
                                }
                        })
                    }]]]
            + [H - "script" + js! {} + ""]
            + ""]];

    Ok(console.render_page())
}

pub async fn auth_admin_group(_: &impl DB, _: OpRequest<()>) -> Result<String> {
    Ok(String::from("toodo"))
}
