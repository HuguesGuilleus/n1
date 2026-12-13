use n1_html::{js, DirectHTML, Html, H, J, Q};
use n1_tool::DB;

use crate::op::compo::{fetcher_json, LOGIN_JS_CONNECTED, NEW_ELEMENT_JS, REFRESH_JS};
use crate::op::{can_read, can_write, compo, AppID, Entity, Lang, Organization, User};
use crate::{front, OpRequest, Result};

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
        + [H - "head" + front::HEAD + [H - "title" + lang.auth_admin_users]]
        + [H - "body"
            + compo::goto_main(lang)
            + [H - "header.fh.gap"
                + [H - "h1.bl" + lang.auth_admin_users]
                + compo::header_menu_logged(lang)
                + ""]
            + [H - "main id=main"
                + [H - "table"
                    + [H - "tr"
                        + [H - "th colspan=4" + lang.auth_user_name]
                        + [H - "th colspan=2" + lang.auth_linked_entity]
                        + [H - "th" + lang.auth_rights_orgadmin]
                        + [H - "th" + lang.auth_rights_fs]
                        + [H - "th" + lang.auth_rights_bio]
                        + [H - "th" + lang.auth_rights_wiki]
                        + ""]
                    + [H + || {
                        users.iter().map(|user| {
                            let rowspan = user.groups().count() + 3;
                            H + [H - "tr.mt.block"]
                                + [H - "tr"
                                    + [H - "td rowspan=" - rowspan
                                        + " @"
                                        + &user.name
                                        + " ["
                                        + user.itself.id
                                        + "]"
                                        + user
                                            .is_admin
                                            .then_some(H + " " + lang.auth_user_isadmin)
                                        + ""]
                                    + [H - "td.act.bg rowspan="
                                        - rowspan
                                        - " title="
                                        - Q(lang.auth_action_password_long)
                                        + lang.auth_action_password_short]
                                    + [H - "td.act.bg rowspan=" - rowspan
                                        + lang.auth_action_set_name]
                                    + [H - "td.act.bg rowspan=" - rowspan + lang.common_remove]
                                    + [H - "td colspan=2" + "="]
                                    + rights(lang, user.itself.access)
                                    + ""]
                                + [H - "tr"
                                    + if let Some(Entity::Organization(org)) =
                                        entities.get(&user.organization.id)
                                    {
                                        Some(
                                            H + [H - "td" + &org.name]
                                                + [H - "td.act.bg" + lang.auth_action_move]
                                                + rights(
                                                    lang,
                                                    *org.entities
                                                        .get(&user.itself.id)
                                                        .unwrap_or(&0),
                                                ),
                                        )
                                    } else {
                                        None
                                    }
                                    + ""]
                                + (|| {
                                    user.groups().map(|item| {
                                        H - "tr"
                                            + [H - "td" + entities.get(&item.id).map(|e| e.name())]
                                            + [H - "td.act.bg" + lang.auth_action_exit]
                                            + rights(lang, item.access)
                                    })
                                })
                                + [H - "tr"
                                    + [H - "td.act.bg colspan=2" + lang.auth_action_addgroup]]
                        })
                    }]]]
            + [H - "script" + js! {} + ""]
            + ""]];

    Ok(console.render_page())
}

pub async fn auth_admin_group(_: &impl DB, _: OpRequest<()>) -> Result<String> {
    Ok(String::from("todo"))
}

fn rights(lang: &Lang, access: u32) -> impl Html {
    let print_right = |app: AppID| {
        [H - "td.act.bg"
            + if can_write(access, app) {
                lang.common_write
            } else if can_read(access, app) {
                lang.common_read
            } else {
                lang.common_none
            }]
    };

    H + print_right(AppID::Officer)
        + print_right(AppID::FileSytem)
        + print_right(AppID::Bio)
        + print_right(AppID::Wiki)
}

pub async fn auth_organization_render(_: &impl DB, r: OpRequest<()>) -> Result<String> {
    r.token.check_isadmin()?;

    let entities = r.common.entities.read().await;
    let mut organizations: Vec<&Organization> = entities
        .values()
        .flat_map(|entity| match entity {
            Entity::Organization(org) => Some(org),
            _ => None,
        })
        .collect();
    organizations.sort_by_key(|org| &org.name);

    let lang = r.common.lang;
    let console = [H - "html lang=" - lang.code
        + [H - "head" + front::HEAD + [H - "title" + lang.auth_admin_organization]]
        + [H - "body"
            + compo::goto_main(lang)
            + [H - "header.fh.gap"
                + [H - "h1.bl" + lang.auth_admin_organization]
                + compo::header_menu_logged(lang)
                + ""]
            + [H - "main id=main"
                + [H - "div.fh.gap"
                    + [H - "button.bl onclick=neworg()" + lang.auth_org_new]
                    + [H - "a id=refresh href=''" + lang.common_refresh]
                    +""]
                + [H - "div.mv id=out"]
                + [H - "ul.p0"
                    + (|| {
                        organizations.iter().map(|&org| {
                            H - "li.bb.mv"
                                + [H - "div.fh.gap"
                                    + &org.name
                                    + [H - "button.link.bg onclick='setname("
                                        - org.id
                                        - ","
                                        - Q(&org.name)
                                        - DirectHTML(")'")
                                        + lang.auth_action_set_name]
                                    + [H - "button.link.bg onclick='setnotice("
                                    - org.id - "," - J(org.notice.as_str()) - DirectHTML(")'") + lang.auth_org_notice]
                                    + [H - "button.link.bg onclick=rm(" - org.id - ")" + lang.common_remove]
                                    + ""]
                                + [H - "pre.mt" + &org.notice]
                        })
                    })
                    + ""]
                + ""]
            + ""]
        + [H - "script"
            + LOGIN_JS_CONNECTED
            + js! {
                const {html fetcher_json(lang)},
                    {html REFRESH_JS},
                    {html NEW_ELEMENT_JS},
                    neworg = _ => {
                        let i;
                        const form = N(".b0.p0", {popover: "auto"},
                            N("form.bb.act.fv.gap", {
                                onsubmit(e) {
                                    e.preventDefault();
                                    form.remove();
                                    J("/:auth.org.new", i.value, out);
                                },
                            },
                            N("label", {"for": "i"}, {html Q(lang.auth_org_new)}),
                            i = N("input.bl", {id: "i", type: "text", required: true}),
                            N(".fh", 0, N("button.bg.bl", {type: "submit"}, {html Q(lang.common_new)})),
                        ));
                        document.body.append(form);
                        form.showPopover();
                        i.focus();
                    },
                    setnotice = (id, notice) => {
                        let i;
                        const form = N(".b0.p0", {popover: "auto"},
                            N("form.bb.act.fv.gap", {
                                onsubmit(e) {
                                    e.preventDefault();
                                    form.remove();
                                    J("/:auth.org.set.notice", {
                                        id,
                                        notice: i.value
                                    }, out);
                                },
                            },
                            {html Q(lang.auth_org_notice)},
                            i = N("textarea.bl", {value: notice, required: true}),
                            N(".fh", 0, N("button.bg.bl", {type: "submit"}, {html Q(lang.common_save)})),
                        ));
                        document.body.append(form);
                        form.showPopover();
                        i.focus();
                    },
                    setname = (id, name) => {
                        let i;
                        const form = N(".b0.p0", {popover: "auto"},
                            N("form.bb.act.fv.gap", {
                                onsubmit(e) {
                                    e.preventDefault();
                                    form.remove();
                                    J("/:auth.org.set.name", {
                                        id,
                                        name: i.value
                                    }, out);
                                },
                            },
                            {html Q(lang.auth_action_set_name)},
                            i = N("input.bl", {type: "text", value: name, required: true}),
                            N(".fh", 0, N("button.bg.bl", {type: "submit"}, {html Q(lang.common_save)})),
                        ));
                        document.body.append(form);
                        form.showPopover();
                        i.focus();
                    },
                    rm = id => {
                        const form = N(".b0.p0", {popover: "auto"},
                            N(".bb.act.fv.gap", 0,
                                N("label", {"for": "i"}, {html Q(lang.common_remove_confirm)}),
                                    N(".fh", 0, N("button.bg.bl", {
                                        id: "i",
                                        onclick(e) {
                                            form.remove();
                                            J("/:auth.org.rm", id, out);
                                        },
                                    }, {html Q(lang.common_remove)})),
                                )
                        );
                        document.body.append(form);
                        form.showPopover();
                    };
            }
            +""]
        + ""]
    .render_page();

    Ok(console)
}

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
