use std::collections::BTreeSet;

use n1_tool::DB;

use crate::OpRequest;
use crate::Result;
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
            gid: id,
            name: r.dto.name,
            users: BTreeSet::new(),
            organization: r.dto.organization,
        }),
    );

    save_entities(db, &entities).await?;

    Ok(id)
}
