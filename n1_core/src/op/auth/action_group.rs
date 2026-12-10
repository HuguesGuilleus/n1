use std::collections::BTreeMap;
use std::collections::BTreeSet;

use n1_tool::DB;

use crate::ErrorStep;
use crate::OpRequest;
use crate::Result;
use crate::op::AppID;
use crate::op::Entity;
use crate::op::Group;
use crate::op::NewEntityDTO;
use crate::op::auth::save_entities;
use crate::op::check_entity_name_is_uniq;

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
    let group = get_group(&entities, r.dto)?;
    if group.organization != r.token.organization.id && !r.token.is_admin {
        return Err(ErrorStep::AuthForbiddenRead {
            owner: r.dto,
            app: crate::op::AppID::Officer,
        }
        .into());
    }
    Ok(group)
}

fn get_group(entities: &BTreeMap<u32, Entity>, id: u32) -> Result<Group> {
    match entities.get(&id) {
        Some(Entity::Group(group)) => Ok(group.clone()),
        Some(_) => Err(ErrorStep::ExpectGroupEntity { entity: id }.into()),
        None => Err(ErrorStep::NotFoundEntity { entity: id }.into()),
    }
}
