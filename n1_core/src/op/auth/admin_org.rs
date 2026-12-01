use std::collections::BTreeMap;

use n1_tool::DB;
use serde::Deserialize;

use crate::{
    DTO, ErrorStep, OpRequest, Result,
    op::{Entity, Name, Organization, auth::save_entities},
};

pub async fn auth_org_new(db: &impl DB, r: OpRequest<Name>) -> Result<u32> {
    r.token.check_isadmin()?;

    let mut entities = r.common.entities.write().await;
    if entities
        .iter()
        .find(|(_, entity)| entity.name() == &r.dto)
        .is_some()
    {
        ErrorStep::AlreadyExist {}.result()?;
    }

    let id = db.fs_new_owner().await?;
    entities.insert(
        id,
        Entity::Organization(Organization {
            id,
            name: r.dto,
            entities: BTreeMap::new(),
            default_access: 0,
        }),
    );
    save_entities(db, &entities).await?;

    Ok(id)
}

#[derive(Debug, Deserialize)]
pub struct EditNameDTO {
    id: u32,
    name: Name,
}
impl DTO for EditNameDTO {
    fn check(&self) -> Result<()> {
        if self.id == 0 {
            ErrorStep::FieldZero { name: "id" }.result()?;
        }
        Ok(())
    }
}
pub async fn auth_org_edit_name(db: &impl DB, r: OpRequest<EditNameDTO>) -> Result<()> {
    r.token.check_isadmin()?;

    let mut entities = r.common.entities.write().await;
    if entities
        .iter()
        .find(|(_, entity)| entity.name() == &r.dto.name)
        .is_some()
    {
        ErrorStep::AlreadyExist {}.result()?;
    }

    match entities.get_mut(&r.dto.id) {
        Some(Entity::Organization(org)) => {
            org.name = r.dto.name;
        }
        Some(_) => {
            ErrorStep::ExpectOrganizationEntity { entity: r.dto.id }.result()?;
        }
        None => {
            ErrorStep::NotFoundEntity { entity: r.dto.id }.result()?;
        }
    }

    // TODO: remove existing page and regenerate.
    save_entities(db, &entities).await?;

    Ok(())
}
