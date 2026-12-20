use std::collections::{BTreeMap, BTreeSet};

use n1_tool::DB;
use serde::Deserialize;

use crate::op::auth::{edit_access, save_entities};
use crate::op::{AppID, Entity, Name, Organization, Token, auth_rm_db, check_entity_name_is_uniq};
use crate::{DTO, ErrorStep, OpRequest, Result};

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
    let org = get_org(&entities, &r.token, r.token.organization.id)?;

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
    get_org(&entities, &r.token, id).cloned()
}

pub async fn auth_org_get_foradmin(_: &impl DB, r: OpRequest<u32>) -> Result<Organization> {
    r.token.check_isadmin()?;

    let entities = r.common.entities.read().await;
    get_org(&entities, &r.token, r.dto).cloned()
}

pub async fn auth_org_new(db: &impl DB, r: OpRequest<Name>) -> Result<u32> {
    r.token.check_isadmin()?;

    let id = db.fs_new_owner().await?;
    let mut entities = r.common.entities.write().await;
    check_entity_name_is_uniq(&entities, &r.dto)?;

    let notice = r.dto.to_string();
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
            ErrorStep::FieldZero { field: "id" }.result()?;
        }
        Ok(())
    }
}
pub async fn auth_org_set_name(db: &impl DB, r: OpRequest<EditNameDTO>) -> Result<()> {
    r.token.check_isadmin()?;

    let mut entities = r.common.entities.write().await;
    check_entity_name_is_uniq(&entities, &r.dto.name)?;

    get_mut_org(&mut entities, &r.token, r.dto.id)?.name = r.dto.name;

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
            ErrorStep::FieldZero { field: "notice" }.result()?;
        }
        Ok(())
    }
}
pub async fn auth_org_set_notice(db: &impl DB, r: OpRequest<EditNoticeDTO>) -> Result<()> {
    r.token.check_access_write(r.dto.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    get_mut_org(&mut entities, &r.token, r.dto.id)?.notice = r.dto.notice;

    save_entities(db, &entities).await?;

    Ok(())
}

#[derive(Debug, Deserialize, Clone)]
pub struct EditDefaultaccessDTO {
    /// Organization ID
    id: u32,
    /// The app ID
    app: AppID,
    /// Access level
    /// `0b00` => none
    /// `0b10` => read
    /// `0b11` => write
    access: u32,
}
impl DTO for EditDefaultaccessDTO {
    fn check(&self) -> Result<()> {
        if self.id == 0 {
            ErrorStep::FieldZero { field: "id" }.result()?;
        } else if AppID::None == self.app {
            ErrorStep::FieldZero { field: "app" }.result()?;
        }
        match self.access {
            0b00 | 0b10 | 0b11 => {}
            _ => ErrorStep::UnknownAccess {
                access: self.access,
            }
            .result()?,
        }
        Ok(())
    }
}
pub async fn auth_org_edit_defaultaccess(
    db: &impl DB,
    r: OpRequest<EditDefaultaccessDTO>,
) -> Result<()> {
    r.token.check_access_write(r.dto.id, AppID::Officer)?;

    let mut entities = r.common.entities.write().await;
    let org = get_mut_org(&mut entities, &r.token, r.dto.id)?;
    edit_access(&mut org.default_access, r.dto.app, r.dto.access);

    save_entities(db, &entities).await?;
    Ok(())
}

pub async fn auth_org_rm(db: &impl DB, r: OpRequest<u32>) -> Result<()> {
    let mut entities = r.common.entities.write().await;

    for entity in get_org(&entities, &r.token, r.dto)?.entities.clone() {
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

pub fn get_org<'a>(
    entities: &'a BTreeMap<u32, Entity>,
    token: &Token,
    id: u32,
) -> Result<&'a Organization> {
    let org = entities
        .get(&id)
        .ok_or_else(|| ErrorStep::NotFoundEntity { entity: id })?;

    if token.check_access_read(org.id(), AppID::Officer).is_err() {
        return Err(ErrorStep::NotFoundEntity { entity: id }.into());
    }

    match org {
        Entity::Organization(org) => Ok(org),
        _ => Err(ErrorStep::ExpectOrganizationEntity { entity: id }.into()),
    }
}

pub fn get_mut_org<'a>(
    entities: &'a mut BTreeMap<u32, Entity>,
    token: &Token,
    id: u32,
) -> Result<&'a mut Organization> {
    let org = entities
        .get_mut(&id)
        .ok_or_else(|| ErrorStep::NotFoundEntity { entity: id })?;

    if token.check_access_read(org.id(), AppID::Officer).is_err() {
        return Err(ErrorStep::NotFoundEntity { entity: id }.into());
    }

    match org {
        Entity::Organization(org) => Ok(org),
        _ => Err(ErrorStep::ExpectOrganizationEntity { entity: id }.into()),
    }
}
