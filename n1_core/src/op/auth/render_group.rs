use n1_html::{Call2, Html, js};
use n1_tool::DB;

use crate::op::{AppID, Entity, Group, compo};
use crate::{OpRequest, Result, front};

pub async fn auth_group_render(_: &impl DB, r: OpRequest<()>) -> Result<String> {
    r.token.check_access_write(r.token.organization.id, AppID::Officer)?;

    let entities = r.common.entities.read().await;
    let groups = {
        let mut groups: Vec<&Group> = entities
            .values()
            .filter_map(|entity| match entity {
                Entity::Group(group) => Some(group),
                _ => None,
            })
            .collect();
        groups.sort_by_key(|group| &group.name);
        groups
    };

    let lang = r.common.lang;
    let org = r.token.organization.id;
    let page = (
        ("html lang=", lang.code),
        ("head", front::HEAD, ("title", lang.auth_admin_groups)),
        (
            "body",
            compo::goto_main(lang),
            ("header.fh.gap", ("h1.bl", lang.auth_admin_groups), compo::header_menu_logged(lang)),
            ("div.m id=out", ()),
            (
                "div.fh.gap.m",
                ("button.bl.fut onclick='newGroupForm.showPopover()'", lang.auth_group_new),
                compo::refresh(lang),
            ),
            (
                "main id=main",
                ("div.g style='grid-template-columns:auto auto auto'", || {
                    groups.iter().map(|group| {
                        (
                            "div.bbb.gsub.mv.p0",
                            ("div.bbb.bl", "@", &group.name),
                            (
                                (
                                    "button.bbb.fut.bl onclick=",
                                    Call2("rename", group.id, group.name.as_str()),
                                ),
                                lang.common_rename,
                            ),
                            (
                                (
                                    "button.bbb.fut.bl onclick=",
                                    Call2("remove", group.id, group.name.as_str()),
                                ),
                                lang.common_remove,
                            ),
                        )
                    })
                }),
            ),
            (
                "div.act.bb popover id=newGroupForm",
                ("label for=newGroupName", lang.auth_group_new),
                ("input.bl.mv required id=newGroupName", ()),
                ("div.fh", ("button.bl onclick=newGroupSend()", lang.common_new)),
            ),
            (
                "div.act.bb popover id=newGroupRename",
                ("input.bl.mv required id=newGroupRenameName", ()),
                ("div.fh", ("button.bl id=newGroupRenameSend", lang.common_rename)),
            ),
            (
                "div.act.bb popover id=newGroupRemove",
                ("div.mv id=newGroupRemoveName", ()),
                ("div.fh", ("button.bl id=newGroupRemoveSend", lang.common_remove)),
            ),
        ),
        (
            "script",
            compo::LOGIN_JS_CONNECTED,
            js! {
                const
                {html compo::fetcher_json(lang)},
                {html compo::REFRESH_JS },
                    newGroupSend = _ => newGroupForm.hidePopover() |
                        J("/:auth.group.new", {organization:{extern org}, name:newGroupName.value}, out),
                    rename = (id, name) => {
                        newGroupRename.showPopover();
                        newGroupRenameName.value = name;
                        newGroupRenameSend.onclick = _ => {
                            newGroupRename.hidePopover();
                            J("/:auth.group.set.name", {id, name:newGroupRenameName.value}, out);
                        }
                    },
                    remove = (id, name) => {
                        newGroupRemove.showPopover();
                        newGroupRemoveName.innerText = "@" + name,
                        newGroupRemoveSend.onclick = _ => {
                            newGroupRemove.hidePopover();
                            J("/:auth.group.rm", id, out);
                        }
                    }
            },
        ),
    );

    Ok(page.render_page())
}
