use std::collections::{BTreeMap, BTreeSet};

use n1_tool::DB;
use serde::Deserialize;

use crate::{
    op::{auth::save_entities, auth_rm_db, AppID, Entity, Name, Organization},
    ErrorStep, OpRequest, Result, DTO,
};

pub async fn auth_org_index(_: &impl DB, r: OpRequest<()>) -> Result<Vec<u32>> {
    r.token.check_isadmin()?;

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
    let org = get_org(&entities, r.token.organization.id)?;

    Ok(Organization {
        id: org.id,
        name: org.name.clone(),
        entities: BTreeSet::new(),
        default_access: 0,
        notice: org.notice.clone(),
    })
}

pub async fn auth_org_get_forofficer(_: &impl DB, r: OpRequest<()>) -> Result<Organization> {
    let id = r.token.organization.id;
    r.token.check_access_read(id, AppID::Officer)?;

    let entities = r.common.entities.read().await;
    get_org(&entities, id).cloned()
}

pub async fn auth_org_get_foradmin(_: &impl DB, r: OpRequest<u32>) -> Result<Organization> {
    r.token.check_isadmin()?;

    let entities = r.common.entities.read().await;
    get_org(&entities, r.dto).cloned()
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

    get_mut_org(&mut entities, r.dto.id)?.name = r.dto.name;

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
    r.token.check_access_read(r.dto.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    get_mut_org(&mut entities, r.dto.id)?.notice = r.dto.notice;

    save_entities(db, &entities).await?;

    Ok(())
}

pub async fn auth_org_remove(db: &impl DB, r: OpRequest<u32>) -> Result<()> {
    let mut entities = r.common.entities.write().await;

    for entity in get_org(&entities, r.dto)?.entities.clone() {
        if let Some(entity) = entities.remove(&entity) {
            auth_rm_db(db, entity.name(), entity.id()).await?;
        }
    }

    if let Some(org) = entities.remove(&r.dto) {
        auth_rm_db(db, org.name(), org.id()).await?;
    };

    save_entities(db, &entities).await?;

    Ok(())
}

fn get_org(entities: &BTreeMap<u32, Entity>, id: u32) -> Result<&Organization> {
    match entities.get(&id) {
        Some(Entity::Organization(org)) => Ok(org),
        Some(_) => Err(ErrorStep::ExpectOrganizationEntity { entity: id }.into()),
        None => Err(ErrorStep::NotFoundEntity { entity: id }.into()),
    }
}

fn get_mut_org(entities: &mut BTreeMap<u32, Entity>, id: u32) -> Result<&mut Organization> {
    match entities.get_mut(&id) {
        Some(Entity::Organization(org)) => Ok(org),
        Some(_) => Err(ErrorStep::ExpectOrganizationEntity { entity: id }.into()),
        None => Err(ErrorStep::NotFoundEntity { entity: id }.into()),
    }
}
