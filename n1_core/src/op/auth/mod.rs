mod action;
mod action_group;
mod action_org;
mod action_user;
mod auth_check;
mod console;
pub mod login;
mod token;

pub use action::*;
pub use action_group::*;
pub use action_org::*;
pub use action_user::*;
pub use auth_check::*;
pub use console::*;
pub use token::*;

use std::collections::{BTreeMap, BTreeSet};

use n1_tool::DB;
use serde::{Deserialize, Serialize};

use crate::{
    Common, DTO, Error, OpRequest, Result,
    op::{AppID, Name},
};

#[derive(Debug, PartialEq, Deserialize, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Entity {
    /// A mega group containing multiple groups and users.
    Organization(Organization),
    /// One group.
    Group(Group),
    /// One user.
    User(User),
    /// Old entity id reserved.
    None(u32),
}

#[derive(Debug, PartialEq, Deserialize, Clone, Serialize)]
pub struct Organization {
    pub id: u32,
    pub name: Name,
    pub entities: BTreeSet<u32>,
    pub default_access: u32,
    pub notice: String,
}

#[derive(Debug, PartialEq, Deserialize, Clone, Serialize)]
pub struct Group {
    pub id: u32,
    pub name: Name,
    pub organization: u32,
    pub users: BTreeSet<u32>,
}

#[derive(Debug, PartialEq, Deserialize, Clone, Serialize)]
pub struct User {
    pub itself: TokenItem,
    pub name: Name,
    pub password: String,
    pub is_admin: bool,
    pub organization: TokenItem,
    pub groups: [TokenItem; Token::EXTERNAL_LEN],
}

impl Entity {
    pub fn id(&self) -> u32 {
        match self {
            Entity::Organization(org) => org.id,
            Entity::Group(group) => group.id,
            Entity::None(id) => *id,
            Entity::User(user) => user.itself.id,
        }
    }

    pub fn name(&self) -> &Name {
        match self {
            Entity::Organization(org) => &org.name,
            Entity::Group(group) => &group.name,
            Entity::User(user) => &user.name,
            Entity::None(_) => &Name::DEFAULT,
        }
    }

    pub fn organization_id(&self) -> u32 {
        match self {
            Entity::User(user) => user.organization.id,
            Entity::Group(group) => group.organization,
            Entity::Organization(org) => org.id,
            _ => 0,
        }
    }

    pub fn is_org(&self) -> bool {
        match self {
            Entity::Organization(_) => true,
            _ => false,
        }
    }

    pub fn is_group(&self) -> bool {
        match self {
            Entity::Group(_) => true,
            _ => false,
        }
    }

    pub fn is_user(&self) -> bool {
        match self {
            Entity::User(_) => true,
            _ => false,
        }
    }

    pub fn is_none(&self) -> bool {
        match self {
            Entity::None(_) => true,
            _ => false,
        }
    }
}

impl Default for Entity {
    fn default() -> Self {
        Entity::None(0)
    }
}

impl User {
    pub fn groups(&self) -> impl Iterator<Item = TokenItem> {
        self.groups.iter().filter(|item| item.id != 0).copied()
    }
}

/// Load entities informations.
pub async fn init(db: &impl DB, common: &Common) -> Result<()> {
    let entities: Vec<Entity> = db.obj_get(0, AppID::Officer as u32).await?;
    let mut entities_map = common.entities.write().await;
    entities.into_iter().for_each(|entity| {
        entities_map.insert(
            match entity {
                Entity::Organization(Organization { id, .. }) => id,
                Entity::Group(Group { id: gid, .. }) => gid,
                Entity::None(id) => id,
                Entity::User(User {
                    itself: TokenItem { id, .. },
                    ..
                }) => id,
            },
            entity,
        );
    });

    Ok(())
}

async fn save_entities(db: &impl DB, entities: &BTreeMap<u32, Entity>) -> Result<()> {
    let v: Vec<&Entity> = entities.values().collect();
    db.obj_set(0, AppID::Officer as u32, v)
        .await
        .map_err(Error::from)
}

fn edit_access(access: &mut u32, app: AppID, val: u32) {
    *access &= !(0b11 << (app as u32 * 2));
    *access |= val << (app as u32 * 2);
}
