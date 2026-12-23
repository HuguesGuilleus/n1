use n1_html::{Call1, Call2, Call4, Call5, DirectHTML, H, Html, Q, js};
use n1_tool::DB;

use crate::op::compo::{REFRESH_JS, fetcher_json};
use crate::op::{
    AppID, Entity, Group, Lang, Name, TokenItem, User, can_read, can_write, compo, get_right,
};
use crate::{OpRequest, Result, front};

pub async fn auth_user_render(_: &impl DB, r: OpRequest<()>) -> Result<String> {
    r.token
        .check_access_write(r.token.organization.access, AppID::Officer)?;

    let entities = r.common.entities.read().await;

    let mut users: Vec<(&User, Vec<(TokenItem, &Name)>)> = entities
        .values()
        .filter(|entity| r.token.is_admin || entity.organization_id() == r.token.organization.id)
        .filter_map(|entity| match entity {
            Entity::User(user) => {
                let mut groups: Vec<(TokenItem, &Name)> = user
                    .groups()
                    .map(|item| {
                        (
                            item,
                            entities
                                .get(&item.id)
                                .map(|e| e.name())
                                .unwrap_or(&Name::DEFAULT),
                        )
                    })
                    .collect();
                groups.sort_by_key(|(_, name)| *name);
                Some((user, groups))
            }
            _ => None,
        })
        .collect();
    users.sort_by_key(|(user, _)| &user.name);

    let mut groups: Vec<&Group> = entities
        .values()
        .filter(|entity| r.token.is_admin || entity.organization_id() == r.token.organization.id)
        .filter_map(|entity| {
            if let Entity::Group(group) = entity {
                Some(group)
            } else {
                None
            }
        })
        .collect();
    groups.sort_by_key(|group| &group.name);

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
                + [H - "div id=out"]
                + [H - "div.fh.gap.mv"
                    + [H - "button.fut.bl onclick='popNewUser()'" + lang.auth_action_add_user]
                    + [H - "a id=refresh href=''" + lang.common_refresh]
                    + ""]
                + [
                    H - "div.g style='grid-template-columns:3fr repeat(3, 1fr) 3fr repeat(5, 1fr)'"
                        + [H - "div.gsub.bbb.p0"
                            + [H - "div.bbb style='grid-column:1/5'" + lang.auth_user_name]
                            + [H - "div.bbb style='grid-column:5/7'" + lang.auth_linked_entity]
                            + [H - "div.bbb" + lang.auth_rights_orgadmin]
                            + [H - "div.bbb" + lang.auth_rights_fs]
                            + [H - "div.bbb" + lang.auth_rights_bio]
                            + [H - "div.bbb" + lang.auth_rights_wiki]
                            + ""]
                        + (|| {
                            users.iter().map(|(u, groups)| {
                                let organization_name = entities
                                    .get(&u.organization.id)
                                    .map(|e| e.name())
                                    .unwrap_or(&Name::DEFAULT);
                                render_admin_user_for_user(lang, *u, organization_name, groups)
                            })
                        })
                        + "",
                ]
                + ""]
            + ""]
        + [H - "div.act.bb popover id=formNewUser"
            + [H - "label for=formNewUserName" + lang.auth_action_add_user_label]
            + [H - "input.bl.mv id=formNewUserName"]
            + [H - "div.fh.mt"
                + [H - "button.bl type=submit id=formNewUserSubmit" + lang.common_new]]
            + ""]
        + [H - "div.act.bb popover id=formPassword"
            + [H - "div" + "@" + [H - "span id=formPasswordName"]]
            + [H - "div" + lang.auth_action_password_desc]
            + [H - "div.fh.mt"
                + [H - "button.bl type=submit id=formPasswordSubmit"
                    + lang.auth_action_password_button]]
            + ""]
        + [H - "div.act.bb popover id=formRename"
            + [H - "div" + "@" + [H - "span id=formRenameName"]]
            + [H - "label.mv for=renameInput" + lang.auth_action_set_name_label]
            + [H - "input.bl.mv id=renameInput"]
            + [H - "div.fh.mt"
                + [H - "button.bl type=submit id=formSetnameSubmit" + lang.auth_action_set_name]]
            + ""]
        + [H - "div.act.bb popover id=formRemove"
            + [H - "div" + "@" + [H - "span id=formRemoveName"]]
            + [H - "div.fh.mt"
                + [H - "button.bl type=submit id=formRemoveSubmit" + lang.common_remove]]
            + ""]
        + [H - "div.act.bb popover id=formRights"
            + [H - "div" + "@" + [H - "span id=formRightsName"]]
            + [H - "fieldset.hv.mv"
                + [H - "div.fh.gap"
                    + [H - "input.m0.wauto type=radio name=formRights id=formRightsNone"]
                    + [H - "label for=formRightsNone" + lang.common_none]
                    + [H - "br"]]
                + [H - "div.fh.gap"
                    + [H - "input.m0.wauto type=radio name=formRights id=formRightsRead"]
                    + [H - "label for=formRightsRead" + lang.common_read]]
                + [H - "div.fh.gap"
                    + [H - "input.m0.wauto type=radio name=formRights id=formRightsWrite"]
                    + [H - "label for=formRightsWrite" + lang.common_write]]
                + ""]
            + [H - "div.fh.mt"
                + [H - "button.bl type=submit id=formRightsSubmit" + lang.common_save]]
            + ""]
        + [H - "div.act.bb popover id=formMove"
            + [H - "div" + "@" + [H - "span id=formMoveName"]]
            + [H - "label.mv for=formMoveDestination" + lang.auth_action_move_label]
            + [H - "input.bl.mv type=number id=formMoveDestination"]
            + [H - "div.fh.mt"
                + [H - "button.bl type=submit id=formMoveSubmit" + lang.auth_action_move]]
            + ""]
        + [H - "div.act.bb popover id=formGroupAdd"
            + [H - "div" + "@" + [H - "span id=formGroupAddName"]]
            + [H - "fieldset.hv.mv"
                + (|| {
                    groups.iter().map(|group| {
                        H - "div.fh.gap.mv"
                            + [H - "input.m0.wauto type=radio namee=formGroupAdd onclick="
                                - Call1("formGroupAddSet", group.id)
                                - " for=formGroupAdd_"
                                - group.id]
                            + [H - "label for=formGroupAdd_" - group.id
                                + &group.name
                                + " ["
                                + group.id
                                + "]"]
                    })
                })
                + ""]
            + [H - "div.fh.mt"
                + [
                    H - "button.bl type=submit id=formGroupAddSubmit" + lang.auth_action_add_group
                ]]
            + ""]
        + [H - "div.act.bb popover id=formGroupRm"
            + [H - "div" + "@" + [H - "span id=formGroupRmName"]]
            + [H - "div.mv"
                + lang.auth_action_user_group_rm_label
                + " "
                + [H - "span id=formGroupRmGroup"]]
            + [H - "div.fh.mt"
                + [H - "button.bl type=submit id=formGroupRmSubmit"
                    + lang.auth_action_user_group_rm]]
            + ""]
        + [H - "script"
            + js! {
                const
                    {html fetcher_json(lang)},
                    {html REFRESH_JS},
                    popNewUser = _ => {
                        formNewUser.showPopover();
                        formNewUserSubmit.onclick = _ => {
                            formNewUser.hidePopover();
                            J("/:auth.user.new", {
                                name: formNewUserName.value,
                                organization: {extern r.token.organization.id},
                            }, out);
                        };
                    },
                    popPassword = (id, name) => {
                        formPassword.showPopover();
                        formPasswordName.innerText = name;
                        formPasswordSubmit.onclick = _ => {
                            formPassword.hidePopover();
                            J("/:auth.user.reset.password", id, out);
                        };
                    },
                    popRename = (id, name) => {
                        formRename.showPopover();
                        renameInput.value = formRenameName.innerText = name;
                        formSetnameSubmit.onclick = _ => {
                            formRename.hidePopover();
                            J("/:auth.user.set.name", {id, name:renameInput.value}, out);
                        };
                    },
                    popRemove = (id, name) => {
                        formRemove.showPopover();
                        formRemoveName.innerText = name;
                        formRemoveSubmit.onclick = _ => {
                            formRemove.hidePopover();
                            J("/:auth.user.rm", id, out);
                        };
                    },
                    popRights = (user, target, name, app, access) => {
                        formRights.showPopover();
                        formRightsName.innerText = name;
                        formRightsNone.checked = access == 0;
                        formRightsRead.checked = access == 2;
                        formRightsWrite.checked = access == 3;
                        formRightsSubmit.onclick = _ => {
                            formRights.hidePopover();
                            J("/:auth.user.set.access", {
                                user,
                                target,
                                app,
                                access: formRightsNone.checked ? 0 : (formRightsRead.checked ? 2 : 3 ),
                            }, out);
                        };
                    },
                    popMove = (user, name) => {
                        formMove.showPopover();
                        formMoveName.innerText = name;
                        formMoveDestination.value = 0;
                        formMoveSubmit.onclick = _ => {
                            formMove.hidePopover();
                            J("/:auth.user.move", {user, destination: parseInt(formMoveDestination.value)}, out);
                        };
                    },
                    popGroupAdd = (user, user_name) => {
                        formGroupAdd.showPopover();
                        formGroupAddName.innerText = user_name;
                        formGroupAddSubmit.onclick = _ => {
                            formGroupAdd.hidePopover();
                            J("/:auth.user.group.add", {user, group:formGroupAddValue}, out)
                        };
                    },
                    formGroupAddSet = value => formGroupAddValue = value,
                    popGroupRm = (user, user_name, group, group_name) => {
                        formGroupRm.showPopover();
                        formGroupRmName.innerText = user_name;
                        formGroupRmGroup.innerText = group_name;
                        formGroupRmSubmit.onclick = _ => {
                            formGroupRm.hidePopover();
                            J("/:auth.user.group.rm", {user, group}, out)
                        };
                    };
                    let formGroupAddValue = 0;
            }
            + ""]
        + ""];

    Ok(console.render_page())
}

fn render_admin_user_for_user(
    lang: &Lang,
    user: &User,
    organization_name: &Name,
    groups: &[(TokenItem, &Name)],
) -> impl Html {
    let row = 4 + groups.len();
    let user_line = H
        + [H - "div.bbb style=grid-row:1/" - row
            + " @"
            + &user.name
            + " ["
            + user.itself.id
            + "]"
            + user.is_admin.then_some(H + " " + lang.auth_user_isadmin)]
        + [H - "button.bbb.bl.fut onclick="
            - Call2("popPassword", user.itself.id, user.name.as_str())
            - DirectHTML(" title=")
            - Q(lang.auth_action_password_long)
            - " style=grid-row:1/"
            - row
            + lang.auth_action_password_short]
        + [H - "button.bbb.bl.fut onclick="
            - Call2("popRename", user.itself.id, user.name.as_str())
            - " style=grid-row:1/"
            - row
            + lang.auth_action_set_name]
        + [H - "button.bbb.bl.fut onclick="
            - Call2("popRemove", user.itself.id, user.name.as_str())
            - " style=grid-row:1/"
            - row
            + lang.common_remove]
        + [H - "div.bbb.blank style=grid-column:5/7" + "\u{00A0}"]
        + rights(lang, user, user.itself.id, false, user.itself.access);
    let organization_line =
        H + [H - "div.bbb" + "@" + organization_name + " [" + user.organization.id + "]"]
            + [H - "button.bl.bbb.fut onclick="
                - Call2("popMove", user.itself.id, user.name.as_str())
                + lang.auth_action_move]
            + rights(
                lang,
                user,
                user.organization.id,
                true,
                user.organization.access,
            );
    fn print_group(lang: &Lang, user: &User, group: TokenItem, group_name: &Name) -> impl Html {
        H + [H - "div.bbb" + "@" + group_name + " [" + group.id + "]"]
            + [H - "button.bbb.bl.fut onclick="
                - Call4(
                    "popGroupRm",
                    user.itself.id,
                    user.name.as_str(),
                    group.id,
                    group_name.as_str(),
                )
                + lang.auth_action_user_group_rm]
            + rights(lang, user, group.id, false, group.access)
    }
    let attach = H
        + [H - "button.bbb.bl.fut style='grid-column:5/7' onclick="
            - Call2("popGroupAdd", user.itself.id, user.name.as_str())
            + lang.auth_action_add_group]
        + [H - "div.bbb.blank style='grid-column:7/-1'" + "\u{00A0}"];
    H + [H - "div.gsub.bbb.p0.mt"
        + user_line
        + organization_line
        + (move || {
            groups
                .iter()
                .map(|(g, name)| print_group(lang, user, *g, name))
        })
        + attach
        + ""]
}

fn rights(lang: &Lang, user: &User, target: u32, is_org: bool, access: u32) -> impl Html {
    let print_right = |app: AppID| {
        [H - "button.bbb.bl.fut onclick="
            - Call5(
                "popRights",
                user.itself.id,
                target,
                user.name.as_str(),
                app as u8,
                get_right(access, app),
            )
            + if can_write(access, app) {
                lang.common_write
            } else if can_read(access, app) {
                lang.common_read
            } else {
                lang.common_none
            }]
    };

    H + is_org.then(|| print_right(AppID::Officer))
        + (!is_org).then(|| H - "div.bbb.blank" + "\u{00A0}")
        + print_right(AppID::FileSytem)
        + print_right(AppID::Bio)
        + print_right(AppID::Wiki)
}
