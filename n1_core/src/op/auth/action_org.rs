use std::collections::BTreeSet;

use n1_tool::DB;
use serde::Deserialize;

use crate::{
    DTO, ErrorStep, OpRequest, Result,
    op::{AppID, Entity, Name, Organization, auth::save_entities},
};

pub async fn auth_org_index(_: &impl DB, r: OpRequest<()>) -> Result<Vec<u32>> {
    let entities = r.common.entities.read().await;

    Ok(entities
        .iter()
        .filter_map(|(_, e)| {
            if let Entity::Organization(org) = e {
                Some(org.id)
            } else {
                None
            }
        })
        .collect())
}

/// Get organisation information without entities index.
/// Used by alluser.
pub async fn auth_org_get_foruser(_: &impl DB, r: OpRequest<()>) -> Result<Organization> {
    r.token.check_auth()?;

    let entities = r.common.entities.read().await;

    let org_id = r.token.organization.id;
    let org = if let Some(Entity::Organization(org)) = entities.get(&org_id) {
        org
    } else {
        return Err(ErrorStep::ExpectOrganizationEntity { entity: org_id }.into());
    };

    Ok(Organization {
        id: org.id,
        name: org.name.clone(),
        entities: BTreeSet::new(),
        default_access: 0,
        notice: org.notice.clone(),
    })
}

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

    let notice = r.dto.to_string();
    let id = db.fs_new_owner().await?;
    entities.insert(
        id,
        Entity::Organization(Organization {
            id,
            name: r.dto,
            entities: BTreeSet::new(),
            default_access: 0,
            notice,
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

#[derive(Debug, Deserialize)]
pub struct EditNoticeDTO {
    id: u32,
    notice: String,
}
impl DTO for EditNoticeDTO {
    fn check(&self) -> Result<()> {
        if self.id == 0 {
            ErrorStep::FieldZero { name: "notice" }.result()?;
        }
        Ok(())
    }
}
pub async fn auth_org_edit_notice(db: &impl DB, r: OpRequest<EditNoticeDTO>) -> Result<()> {
    r.token.check_access_write(r.dto.id, AppID::Admin)?;

    let mut entities = r.common.entities.write().await;
    match entities.get_mut(&r.dto.id) {
        None => {
            return Err(ErrorStep::NotFoundObject {
                owner: 0,
                object: r.dto.id,
                type_name: "entity-organization",
            }
            .into());
        }
        Some(Entity::Organization(org)) => {
            org.notice = r.dto.notice;
        }
        Some(_) => return Err(ErrorStep::ExpectOrganizationEntity { entity: r.dto.id }.into()),
    };

    save_entities(db, &entities).await?;

    Ok(())
}

pub async fn auth_org_remove(db: &impl DB, r: OpRequest<u32>) -> Result<()> {
    let mut entities = r.common.entities.write().await;

    entities.remove(&r.dto);
    // remove all connected entity

    save_entities(db, &entities).await?;

    Ok(())
}
