use std::collections::BTreeMap;

use n1_tool::DB;

use crate::{
    ErrorStep, OpRequest, Result,
    op::{Entity, Name},
};

pub async fn auth_get_entity(_: &impl DB, r: OpRequest<u32>) -> Result<Entity> {
    r.token.check_isadmin()?;

    let entities = r.common.entities.read().await;
    Ok(entities
        .get(&r.dto)
        .ok_or_else(|| ErrorStep::NotFoundObject {
            owner: 0,
            object: r.dto,
            type_name: "entity",
        })?
        .clone())
}

/// Remove db and pages for an entity.
///
/// Do not remove the entity in the `common.entities` map.
pub async fn auth_rm_db(db: &impl DB, name: &Name, owner: u32) -> Result<()> {
    db.page_rm(&format!("/@{name}")).await?;
    db.fs_rm_owner(owner).await?;
    Ok(())
}

/// Check if the name is not present in any entities.
pub fn check_entity_name_is_uniq(entities: &BTreeMap<u32, Entity>, name: &Name) -> Result<()> {
    for (_, entity) in entities {
        if entity.name() == name {
            return Err(ErrorStep::AlreadyExistName { name: name.clone() }.into());
        }
    }
    Ok(())
}
