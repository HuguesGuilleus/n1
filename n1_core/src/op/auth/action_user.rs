use n1_tool::DB;
use serde::Deserialize;

use crate::{
    DTO, ErrorStep, OpRequest, Result,
    op::{
        Entity, Name, Token, TokenItem, User, auth::save_entities, check_entity_name_is_uniq,
        get_mut_org,
    },
};

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct UserMoveDTO {
    user: u32,
    destination: u32,
}
impl DTO for UserMoveDTO {
    fn check(&self) -> crate::Result<()> {
        if self.user == 0 {
            ErrorStep::FieldZero { name: "user" }.result()?;
        } else if self.destination == 0 {
            ErrorStep::FieldZero {
                name: "destination",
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
    if let Some(Entity::Organization(_)) = entities.get(&r.dto.destination) {
        // ok
    } else {
        return Err(ErrorStep::NotFoundEntity {
            entity: r.dto.destination,
        }
        .into());
    }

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

#[derive(Debug, Clone, Deserialize)]
pub struct NewUserDTO {
    name: Name,
    organization: u32,
}
impl DTO for NewUserDTO {
    fn check(&self) -> crate::Result<()> {
        if self.organization == 0 {
            ErrorStep::FieldZero {
                name: "organization",
            }
            .result()?;
        }
        Ok(())
    }
}
pub async fn auth_user_new(db: &impl DB, r: OpRequest<NewUserDTO>) -> Result<u32> {
    r.token
        .check_access_write(r.dto.organization, crate::op::AppID::Officer)?;

    let id = db.fs_new_owner().await?;

    let mut entities = r.common.entities.write().await;
    check_entity_name_is_uniq(&entities, &r.dto.name)?;

    let access = {
        let org = get_mut_org(&mut entities, r.dto.organization)?;
        org.entities.insert(id);
        org.default_access
    };

    let password = r.dto.name.to_string();
    let user = Entity::User(User {
        itself: TokenItem { id, access },
        name: r.dto.name.clone(),
        password,
        is_admin: false,
        organization: TokenItem {
            id: r.dto.organization,
            access: 0,
        },
        groups: [TokenItem::default(); Token::EXTERNAL_LEN],
    });
    entities.insert(id, user);

    save_entities(db, &entities).await?;

    Ok(id)
}
