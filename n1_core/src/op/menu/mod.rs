use std::collections::BTreeSet;

use n1_html::{Html, H};
use n1_tool::DB;

use crate::op::{compo, AppID, Entity, EntityAndObjectNullDTO, Lang, Name, Token};
use crate::{front, ErrorStep, OpRequest, Result};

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
            entities
                .get(&r.token.itself.id)
                .map(Entity::name)
                .unwrap_or(&Name::DEFAULT)
                .clone(),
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
            return Err(ErrorStep::ExpectOrganizationEntity {
                entity: r.token.organization.id,
            }
            .into());
        };
        for id in ids {
            names.push((
                id,
                entities
                    .get(&id)
                    .map(Entity::name)
                    .unwrap_or(&Name::DEFAULT)
                    .clone(),
            ));
        }
        names[1..].sort_by(|(_, name1), (_, name2)| name1.cmp(name2));
        (notice, names)
    };

    // Generate one rights for an entity (self or group's user)
    fn rights(lang: &Lang, token: &Token, owner: u32, name: &Name) -> impl Html {
        [H + ""
            + [H - "h2" + "@" + name + " [" + owner + "]"]
            + [H - "div.fh.gap"
                + token
                    .check_access_read(owner, AppID::Bio)
                    .is_ok()
                    .then(|| H - "a.bl href=/_bio/" - owner + lang.bio)
                + token
                    .check_access_read(owner, AppID::FileSytem)
                    .is_ok()
                    .then(|| {
                        H - "a.bl href=/_fs/" - EntityAndObjectNullDTO { owner, object: 0 }
                            + lang.fs
                    })
                + token
                    .check_access_read(owner, AppID::Wiki)
                    .is_ok()
                    .then(|| H - "a.bl href=/_wiki/" - owner + lang.wiki)
                + ""]
            + ""]
    }

    // Page generation
    let lang = r.common.lang;
    Ok([H - "html lang=" - lang.code
        + [H - "head" + front::HEAD + [H - "title" + lang.common_menu]]
        + [H - "body"
            + [H - "header.fh.gap"
                + [H - "h1.bl" + " @" + &names[0].1 + " " + lang.common_menu]
                + compo::header_menu_logged(lang)]
            + [H - "main.w"
                + [H - "pre.bb" + &notice]
                + [H + || {
                    names
                        .iter()
                        .map(|(id, name)| rights(lang, &r.token, *id, name))
                }]
                + r.token.is_admin.then(|| {
                    [H + [H - "h2" + lang.common_administor]
                        + [H - "div.fh.gap"
                            + [H - "a.bl href=_home" + lang.common_home]
                            + [H - "a.bl href=_auth_admin" + lang.auth_admin_administrators]
                            + [H - "a.bl href=_auth_admin_user" + lang.auth_admin_users]
                            + [H - "a.bl href=_auth_admin_group" + lang.auth_admin_groups]
                            + [H - "a.bl href=_auth_organization" + lang.auth_admin_organization]
                            + ""]
                        + ""]
                })
                + ""]
            + ""]
        + [H - "script" + compo::LOGIN_JS_CONNECTED]
        + ""]
    .render_page())
}
