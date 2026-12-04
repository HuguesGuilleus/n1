use n1_tool::DB;

use crate::{op::Entity, ErrorStep, OpRequest, Result};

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
