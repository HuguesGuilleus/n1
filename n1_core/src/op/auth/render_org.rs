use n1_html::{DirectHTML, H, Html, J, Q, js};
use n1_tool::DB;

use crate::op::compo::{self, LOGIN_JS_CONNECTED, NEW_ELEMENT_JS, REFRESH_JS, fetcher_json};
use crate::op::{Entity, Organization};
use crate::{OpRequest, Result, front};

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
                                + [H - "pre.m0.mt" + &org.notice]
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
