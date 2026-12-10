use std::collections::BTreeMap;
use std::collections::BTreeSet;

use n1_tool::DB;
use serde::Deserialize;

use crate::DTO;
use crate::ErrorStep;
use crate::OpRequest;
use crate::Result;
use crate::op::AppID;
use crate::op::Entity;
use crate::op::Group;
use crate::op::Name;
use crate::op::NewEntityDTO;
use crate::op::Token;
use crate::op::auth::save_entities;
use crate::op::auth_rm_db;
use crate::op::check_entity_name_is_uniq;
use crate::op::get_mut_org;
use crate::op::get_org;
use crate::op::render_page_entity;

/// Add new group for an organization.
/// Token must have write access to the organization.
pub async fn auth_group_new(db: &impl DB, r: OpRequest<NewEntityDTO>) -> Result<u32> {
    r.token
        .check_access_write(r.dto.organization, crate::op::AppID::Officer)?;

    let id = db.fs_new_owner().await?;

    let mut entities = r.common.entities.write().await;
    check_entity_name_is_uniq(&entities, &r.dto.name)?;

    entities.insert(
        id,
        crate::op::Entity::Group(crate::op::Group {
            id,
            name: r.dto.name,
            users: BTreeSet::new(),
            organization: r.dto.organization,
        }),
    );

    save_entities(db, &entities).await?;

    Ok(id)
}

pub async fn auth_group_get(_: &impl DB, r: OpRequest<u32>) -> Result<Group> {
    r.token
        .check_access_read(r.token.organization.id, AppID::Officer)?;

    let entities = r.common.entities.read().await;
    let group = get_group(&entities, &r.token, r.dto)?;
    if group.organization != r.token.organization.id && !r.token.is_admin {
        return Err(ErrorStep::AuthForbiddenRead {
            owner: r.dto,
            app: crate::op::AppID::Officer,
        }
        .into());
    }
    Ok(group)
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct SetNameDTO {
    /// The group ID.
    pub id: u32,
    /// New name for the group.
    pub name: Name,
}
impl DTO for SetNameDTO {
    fn check(&self) -> Result<()> {
        if self.id == 0 {
            return Err(ErrorStep::FieldZero { name: "id" }.into());
        }
        Ok(())
    }
}
pub async fn auth_group_set_name(db: &impl DB, r: OpRequest<SetNameDTO>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    check_entity_name_is_uniq(&entities, &r.dto.name)?;

    let group = get_mut_group(&mut entities, &r.token, r.dto.id)?;
    db.page_rm(&format!("/@{}", r.dto.name)).await?;
    group.name = r.dto.name;

    save_entities(db, &entities).await?;

    drop(entities);
    render_page_entity(db, &r.common, r.dto.id).await?;

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct MoveDTO {
    /// ID of the group
    pub id: u32,
    /// New organization ID.
    pub organization: u32,
}
impl DTO for MoveDTO {
    fn check(&self) -> Result<()> {
        if self.id == 0 {
            return Err(ErrorStep::FieldZero { name: "id" }.into());
        } else if self.organization == 0 {
            return Err(ErrorStep::FieldZero {
                name: "organization",
            }
            .into());
        }
        Ok(())
    }
}
/// Transfert a group to another organization.
pub async fn auth_group_move(db: &impl DB, r: OpRequest<MoveDTO>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    get_org(&entities, r.dto.organization)?;

    let group = get_mut_group(&mut entities, &r.token, r.dto.id)?;
    let origin_organization = group.organization;
    r.token
        .check_access_write(origin_organization, AppID::Officer)?;
    group.organization = r.dto.organization;

    get_mut_org(&mut entities, origin_organization)?
        .entities
        .remove(&r.dto.id);

    get_mut_org(&mut entities, r.dto.organization)?
        .entities
        .insert(r.dto.id);

    save_entities(db, &entities).await?;

    Ok(())
}

pub async fn auth_group_rm(db: &impl DB, r: OpRequest<u32>) -> Result<()> {
    r.token
        .check_access_write(r.token.organization.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    let group = get_mut_group(&mut entities, &r.token, r.dto)?;
    let org_id = group.organization;
    let name = group.name.clone();

    get_mut_org(&mut entities, org_id)?.entities.remove(&r.dto);
    entities.remove(&r.dto);

    save_entities(db, &entities).await?;
    auth_rm_db(db, &name, r.dto).await?;

    Ok(())
}

fn get_group(entities: &BTreeMap<u32, Entity>, token: &Token, id: u32) -> Result<Group> {
    let entity = entities
        .get(&id)
        .ok_or_else(|| ErrorStep::NotFoundEntity { entity: id })?;

    // Check that user have rad access.
    // We change to NotFoundEntity to not reveal group existence info.
    token
        .check_access_read(entity.organization_id(), AppID::Officer)
        .map_err(|_| ErrorStep::NotFoundEntity { entity: id })?;

    match entity {
        Entity::Group(group) => Ok(group.clone()),
        _ => Err(ErrorStep::ExpectGroupEntity { entity: id }.into()),
    }
}

fn get_mut_group<'a>(
    entities: &'a mut BTreeMap<u32, Entity>,
    token: &Token,
    id: u32,
) -> Result<&'a mut Group> {
    let entity = entities
        .get_mut(&id)
        .ok_or_else(|| ErrorStep::NotFoundEntity { entity: id })?;

    // Check that user have write access.
    // We change to NotFoundEntity to not reveal group existence info.
    token
        .check_access_write(entity.organization_id(), AppID::Officer)
        .map_err(|_| ErrorStep::NotFoundEntity { entity: id })?;

    match entity {
        Entity::Group(group) => Ok(group),
        _ => Err(ErrorStep::ExpectGroupEntity { entity: id }.into()),
    }
}
