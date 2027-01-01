use std::collections::BTreeSet;

use n1_db::DB;
use n1_html::{Html, js};

use crate::auth::{Entity, Token};
use crate::{
    AppID, EntityAndObjectNullDTO, ErrorStep, Lang, Name, OpRequest, Result, compo, front,
};

pub async fn menu_render(_: &impl DB, r: OpRequest<()>) -> Result<String> {
    r.token.check_auth()?;

    // Get list of group of the user
    let mut ids: BTreeSet<u32> = BTreeSet::new();
    for item in r.token.groups.iter().filter(|item| item.id != 0) {
        ids.insert(item.id);
    }
    let (notice, names) = {
        let mut names: Vec<(u32, Name)> = Vec::with_capacity(2 + ids.len());
        let entities = r.common.entities.read().await;
        names.push((
            r.token.itself.id,
            entities.get(&r.token.itself.id).map(Entity::name).unwrap_or(&Name::DEFAULT).clone(),
        ));
        names.push((
            r.token.organization.id,
            entities
                .get(&r.token.organization.id)
                .map(Entity::name)
                .unwrap_or(&Name::DEFAULT)
                .clone(),
        ));
        let notice;
        if let Some(Entity::Organization(org)) = entities.get(&r.token.organization.id) {
            notice = org.notice.clone();
        } else {
            return Err(
                ErrorStep::ExpectOrganizationEntity { entity: r.token.organization.id }.into()
            );
        };
        for id in ids {
            names.push((id, entities.get(&id).map(Entity::name).unwrap_or(&Name::DEFAULT).clone()));
        }
        names[1..].sort_by(|(_, name1), (_, name2)| name1.cmp(name2));
        (notice, names)
    };

    // Generate one rights for an entity (self or group's user)
    fn rights(lang: &Lang, token: &Token, owner: u32, name: &Name) -> impl Html {
        (
            "",
            ("h2", "@", name, " [", owner, "]"),
            (
                "div.fh.gap",
                token
                    .check_access_read(owner, AppID::Bio)
                    .is_ok()
                    .then(|| (("a.bl href=/_bio/", owner), lang.bio)),
                token.check_access_read(owner, AppID::FileSytem).is_ok().then(|| {
                    (("a.bl href=/_fs/", EntityAndObjectNullDTO { owner, object: 0 }), lang.fs)
                }),
                token
                    .check_access_read(owner, AppID::Wiki)
                    .is_ok()
                    .then(|| (("a.bl href=/_wiki/", owner), lang.wiki)),
            ),
        )
    }

    // Page generation
    let lang = r.common.lang;
    let page = (
        ("html lang=", lang.code),
        ("head", front::HEAD, ("title", lang.common_menu)),
        (
            "body",
            compo::goto_main(lang),
            (
                "header.fh.gap",
                ("h1.bl", " @", &names[0].1, " ", lang.common_menu),
                compo::header_menu_logged(lang),
            ),
            (
                "main.w id=main",
                (
                    "div.fh.gap",
                    ("a.bl href=''", lang.menu_legend_anchor),
                    ("button.bl onclick='act.hidden=!1'", lang.menu_legend_action),
                    ("div.fut.bl onclick='popLegend.showPopover()'", lang.menu_legend_pop),
                    compo::refresh(lang),
                    ("div.bl id=act hidden", "Hello World!"),
                ),
                ("pre.bb", &notice),
                || names.iter().map(|(id, name)| rights(lang, &r.token, *id, name)),
                r.token.is_admin.then(|| {
                    (
                        "",
                        ("h2", lang.common_administor),
                        (
                            "div.fh.gap",
                            ("a.bl href=_home", lang.common_home),
                            ("a.bl href=_auth_admin", lang.auth_admin_administrators),
                            ("a.bl href=_auth_group", lang.auth_admin_groups),
                            ("a.bl href=_auth_user", lang.auth_admin_users),
                            ("a.bl href=_auth_organization", lang.auth_admin_organization),
                        ),
                    )
                }),
            ),
        ),
        ("div.act.bb popover id=popLegend", lang.menu_legend_pop_desc),
        (
            "script",
            compo::LOGIN_JS_CONNECTED,
            js! {
                refresh.dataset.r = 0;
            },
        ),
    );

    Ok(page.render_page())
}
