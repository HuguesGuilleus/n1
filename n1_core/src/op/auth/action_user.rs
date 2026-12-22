use std::collections::BTreeMap;

use n1_tool::DB;
use serde::{Deserialize, Serialize};

use crate::op::auth::{edit_access, save_entities};
use crate::op::{
    AppID, Entity, Name, NewEntityDTO, SetNameDTO, Token, TokenItem, User, auth_rm_db,
    check_entity_name_is_uniq, get_mut_group, get_mut_org, get_org,
};
use crate::{DTO, ErrorStep, OpRequest, Result};

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct UserMoveDTO {
    user: u32,
    destination: u32,
}
impl DTO for UserMoveDTO {
    fn check(&self) -> crate::Result<()> {
        if self.user == 0 {
            ErrorStep::FieldZero { field: "user" }.result()?;
        } else if self.destination == 0 {
            ErrorStep::FieldZero {
                field: "destination",
            }
            .result()?;
        }
        Ok(())
    }
}
/// Move an user from on organization to an other.
pub async fn auth_user_move(db: &impl DB, r: OpRequest<UserMoveDTO>) -> Result<()> {
    r.token.check_auth()?;
    let mut entities = r.common.entities.write().await;

    // Check destination organization exist
    get_org(&entities, &r.token, r.dto.destination)?;

    // Get user
    let user = if let Some(Entity::User(user)) = entities.get_mut(&r.dto.user) {
        user
    } else {
        return Err(ErrorStep::NotFoundEntity { entity: r.dto.user }.into());
    };

    // Check the user is a organization administrator.
    r.token
        .check_access_write(user.organization.id, crate::op::AppID::Officer)?;

    // Apply change on user
    let previous_org = user.itself.id;
    if previous_org == r.dto.destination {
        return Ok(());
    }
    user.organization.id = r.dto.destination;

    // Update organizations
    if let Some(Entity::Organization(destination)) = entities.get_mut(&r.dto.destination) {
        destination.entities.insert(r.dto.user);
    }
    if let Some(Entity::Organization(origin)) = entities.get_mut(&previous_org) {
        origin.entities.remove(&r.dto.user);
    }

    save_entities(db, &entities).await?;

    Ok(())
}

pub async fn auth_user_new(db: &impl DB, r: OpRequest<NewEntityDTO>) -> Result<u32> {
    r.token
        .check_access_write(r.dto.organization, crate::op::AppID::Officer)?;

    let id = db.fs_new_owner().await?;

    let mut entities = r.common.entities.write().await;
    check_entity_name_is_uniq(&entities, &r.dto.name)?;

    let access = {
        let org = get_mut_org(&mut entities, &r.token, r.dto.organization)?;
        org.entities.insert(id);
        org.default_access
    };

    let mut user = User {
        itself: TokenItem { id, access },
        name: r.dto.name.clone(),
        password_key: [0u8; 64],
        password_hash: [0u8; 32],
        is_admin: false,
        organization: TokenItem {
            id: r.dto.organization,
            access: 0,
        },
        groups: [TokenItem::default(); Token::EXTERNAL_LEN],
    };
    user.set_password(db, r.dto.name.as_str()).await?;
    entities.insert(id, Entity::User(user));

    save_entities(db, &entities).await?;

    Ok(id)
}

#[derive(Debug, Serialize)]
pub struct UserDTO {
    pub id: u32,
    pub access: u32,
    pub name: Name,
    pub organization_id: u32,
    pub organization_access: u32,
    pub is_admin: bool,
    pub groups: Vec<TokenItem>,
}
pub async fn auth_user_get(_: &impl DB, r: OpRequest<u32>) -> Result<UserDTO> {
    if r.dto != r.token.itself.id {
        r.token
            .check_access_read(r.token.organization.id, AppID::Officer)?;
    }

    let entities = r.common.entities.read().await;
    let user = get_user(&entities, &r.token, r.dto)?;
    check_same_org(&r.token, user)?;

    let groups = user
        .groups
        .iter()
        .filter(|g| g.id != 0)
        .cloned()
        .collect::<Vec<_>>();

    Ok(UserDTO {
        id: user.itself.id,
        access: user.itself.access,
        name: user.name.clone(),
        organization_id: user.organization.id,
        organization_access: user.organization.access,
        is_admin: user.is_admin,
        groups,
    })
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct UserEditAcessDTO {
    /// The identifier of the user whose access is being edited.
    pub user: u32,
    /// The identifier of the target app (itself, group or organization)
    pub target: u32,
    /// The identifier of the target app
    pub app: AppID,
    /// The access level to be set for the target app.
    /// 0 => none
    /// 2 => read
    /// 3 => write
    pub access: u32,
}
impl DTO for UserEditAcessDTO {
    fn check(&self) -> crate::Result<()> {
        if self.user == 0 {
            ErrorStep::FieldZero { field: "user" }.result()?;
        } else if self.target == 0 {
            ErrorStep::FieldZero { field: "target" }.result()?;
        } else if self.app == AppID::None {
            ErrorStep::FieldZero { field: "app" }.result()?;
        }
        match self.access {
            0 | 2 | 3 => {}
            _ => ErrorStep::UnknownAccess {
                access: self.access,
            }
            .result()?,
        }
        Ok(())
    }
}
/// Edit the user access for one app for one target.
pub async fn auth_user_set_access(db: &impl DB, r: OpRequest<UserEditAcessDTO>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    let group_result = get_mut_group(&mut entities, &r.token, r.dto.target).map(|_| ());

    let user = get_mut_user(&mut entities, &r.token, r.dto.user)?;
    check_same_org(&r.token, user)?;
    if user.itself.id == r.dto.target {
        edit_access(&mut user.itself.access, r.dto.app, r.dto.access);
    } else if user.organization.id == r.dto.target {
        edit_access(&mut user.organization.access, r.dto.app, r.dto.access);
    } else {
        group_result?;
        if let Some(item) = user
            .groups
            .iter_mut()
            .filter(|item| item.id == r.dto.target || item.id == 0)
            .next()
        {
            edit_access(&mut item.access, r.dto.app, r.dto.access);
            if item.id == 0 {
                item.id = r.dto.target;
                get_mut_group(&mut entities, &r.token, r.dto.target)?
                    .users
                    .insert(r.dto.user);
            }
        } else {
            return Err(ErrorStep::NoLeftSpaceForGroup {}.into());
        }
    }

    save_entities(db, &entities).await?;

    Ok(())
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Deserialize)]
pub struct SetAdminDTO {
    pub id: u32,
    pub admin: bool,
}
impl DTO for SetAdminDTO {
    fn check(&self) -> Result<()> {
        if self.id == 0 {
            return Err(ErrorStep::FieldZero { field: "id" }.into());
        }
        Ok(())
    }
}
pub async fn auth_user_set_admin(db: &impl DB, r: OpRequest<SetAdminDTO>) -> Result<()> {
    r.token.check_isadmin()?;

    let mut entities = r.common.entities.write().await;

    let user = get_mut_user(&mut entities, &r.token, r.dto.id)?;
    user.is_admin = r.dto.admin;

    save_entities(db, &entities).await?;

    Ok(())
}

pub async fn auth_user_set_name(db: &impl DB, r: OpRequest<SetNameDTO>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    check_entity_name_is_uniq(&entities, &r.dto.name)?;

    let user = get_mut_user(&mut entities, &r.token, r.dto.id)?;
    check_same_org(&r.token, user)?;

    user.name = r.dto.name.clone();

    save_entities(db, &entities).await?;

    Ok(())
}

pub async fn auth_user_set_password(db: &impl DB, r: OpRequest<String>) -> Result<()> {
    r.token.check_auth()?;

    let mut entities = r.common.entities.write().await;
    let user = get_mut_user(&mut entities, &Token::new_admin(), r.token.itself.id)?;

    user.set_password(db, &r.dto).await?;

    save_entities(db, &entities).await?;

    Ok(())
}

pub async fn auth_user_reset_password(db: &impl DB, r: OpRequest<u32>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    let user = get_mut_user(&mut entities, &r.token, r.dto)?;
    check_same_org(&r.token, user)?;

    user.set_password(db, user.name.clone().as_str()).await?;

    save_entities(db, &entities).await?;

    Ok(())
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct UserGroupLinkDTO {
    pub user: u32,
    pub group: u32,
}
impl DTO for UserGroupLinkDTO {
    fn check(&self) -> Result<()> {
        if self.user == 0 {
            return Err(ErrorStep::FieldZero { field: "user" }.into());
        } else if self.group == 0 {
            return Err(ErrorStep::FieldZero { field: "group" }.into());
        }
        Ok(())
    }
}
/// Add a user into a group.
/// The user will not have any access.
pub async fn auth_user_group_add(db: &impl DB, r: OpRequest<UserGroupLinkDTO>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    let _ = get_mut_group(&mut entities, &r.token, r.dto.group)?; // check if the user token have write access.

    let user = get_mut_user(&mut entities, &r.token, r.dto.user)?;
    *user
        .groups
        .iter_mut()
        .filter(|item| item.id == 0)
        .next()
        .ok_or(ErrorStep::NoLeftSpaceForGroup)? = TokenItem {
        id: r.dto.group,
        access: 0,
    };

    get_mut_group(&mut entities, &r.token, r.dto.group)?
        .users
        .insert(r.dto.user);

    save_entities(db, &entities).await?;

    Ok(())
}
/// Add a user into a group.
/// The user will not have any access.
pub async fn auth_user_group_rm(db: &impl DB, r: OpRequest<UserGroupLinkDTO>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    get_mut_group(&mut entities, &r.token, r.dto.group)?; // check if the user token have write access.

    let user = get_mut_user(&mut entities, &r.token, r.dto.user)?;
    *user
        .groups
        .iter_mut()
        .filter(|item| item.id == r.dto.group)
        .next()
        .ok_or(ErrorStep::NoLeftSpaceForGroup)? = TokenItem::default();

    get_mut_group(&mut entities, &r.token, r.dto.group)?
        .users
        .remove(&r.dto.user);

    save_entities(db, &entities).await?;

    Ok(())
}

pub async fn auth_user_rm(db: &impl DB, r: OpRequest<u32>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    let user = get_user(&mut entities, &r.token, r.dto)?;
    check_same_org(&r.token, user)?;
    let name = user.name.clone();
    let org = user.organization;
    let groups = user.groups;
    entities.remove(&r.dto);

    get_mut_org(&mut entities, &r.token, org.id)?
        .entities
        .remove(&r.dto);

    for group in groups.iter().filter(|item| item.id != 0) {
        get_mut_group(&mut entities, &r.token, group.id)?
            .users
            .remove(&r.dto);
    }

    save_entities(db, &entities).await?;
    drop(entities);

    auth_rm_db(db, &name, r.dto).await?;

    Ok(())
}

fn check_same_org(token: &Token, user: &User) -> Result<()> {
    if token.organization.id != user.organization.id && !token.is_admin {
        return Err(ErrorStep::AuthForbiddenAdmin.into());
    }
    Ok(())
}

pub fn get_user<'a>(
    entities: &'a BTreeMap<u32, Entity>,
    token: &Token,
    id: u32,
) -> Result<&'a User> {
    let entity = entities
        .get(&id)
        .ok_or_else(|| ErrorStep::NotFoundEntity { entity: id })?;

    if token.itself.id != id
        && token
            .check_access_read(entity.organization_id(), AppID::Officer)
            .is_err()
    {
        return Err(ErrorStep::NotFoundEntity { entity: id }.into());
    }

    match entity {
        Entity::User(user) => Ok(user),
        _ => return Err(ErrorStep::ExpectUserEntity { entity: id }.into()),
    }
}

pub fn get_mut_user<'a>(
    entities: &'a mut BTreeMap<u32, Entity>,
    token: &Token,
    id: u32,
) -> Result<&'a mut User> {
    let entity = entities
        .get_mut(&id)
        .ok_or_else(|| ErrorStep::NotFoundEntity { entity: id })?;

    if token
        .check_access_write(entity.organization_id(), AppID::Officer)
        .is_err()
    {
        return Err(ErrorStep::NotFoundEntity { entity: id }.into());
    }

    match entity {
        Entity::User(user) => Ok(user),
        _ => return Err(ErrorStep::ExpectUserEntity { entity: id }.into()),
    }
}
