use n1_tool::DB;
use serde::Deserialize;

use crate::{
    op::{auth::save_entities, Entity},
    ErrorStep, OpRequest, Result, DTO,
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
        .check_access_write(user.organization.id, crate::op::AppID::Admin)?;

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
