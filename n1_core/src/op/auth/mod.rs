//! Authntification module: types, login, logout, and administration of Entity.

mod action;
mod action_group;
mod action_org;
mod action_user;
mod auth_check;
mod login;
mod render_admin;
mod render_group;
mod render_org;
mod render_user;
mod token;

use std::collections::{BTreeMap, BTreeSet};

pub use action::*;
pub use action_group::*;
pub use action_org::*;
pub use action_user::*;
pub use auth_check::*;
use crypto::hmac::Hmac;
use crypto::mac::{Mac, MacResult};
use crypto::sha2::Sha256;
pub use login::*;
use n1_tool::DB;
pub use render_admin::*;
pub use render_group::*;
pub use render_org::*;
pub use render_user::*;
use serde::{Deserialize, Serialize};
pub use token::*;

use crate::op::{AppID, Name};
use crate::{Common, DTO, Error, ErrorStep, OpRequest, Result};

#[derive(Debug, PartialEq, Deserialize, Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Entity {
    /// A mega group containing multiple groups and users.
    Organization(Organization),
    /// One group.
    Group(Group),
    /// One user.
    User(User),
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
    #[serde(with = "serde_arrays")]
    pub password_key: [u8; 64],
    #[serde(with = "serde_arrays")]
    pub password_hash: [u8; 32],
    pub is_admin: bool,
    pub organization: TokenItem,
    pub groups: [TokenItem; Token::EXTERNAL_LEN],
}

impl Entity {
    pub fn id(&self) -> u32 {
        match self {
            Entity::Organization(org) => org.id,
            Entity::Group(group) => group.id,
            Entity::User(user) => user.itself.id,
        }
    }

    pub fn name(&self) -> &Name {
        match self {
            Entity::Organization(org) => &org.name,
            Entity::Group(group) => &group.name,
            Entity::User(user) => &user.name,
        }
    }

    pub fn organization_id(&self) -> u32 {
        match self {
            Entity::User(user) => user.organization.id,
            Entity::Group(group) => group.organization,
            Entity::Organization(org) => org.id,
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
}

impl User {
    // The all groups of a user. No sortd.
    pub fn groups(&self) -> impl Iterator<Item = TokenItem> {
        self.groups.iter().filter(|item| item.id != 0).copied()
    }

    pub async fn set_password(&mut self, db: &impl DB, password: &str) -> Result<()> {
        db.random(&mut self.password_key).await?;
        let mut h = Hmac::new(Sha256::new(), &self.password_key);
        h.input(password.as_bytes());
        h.raw_result(&mut self.password_hash);
        Ok(())
    }

    pub fn check_password(&self, password: &str) -> Result<()> {
        let mut h = Hmac::new(Sha256::new(), &self.password_key);
        h.input(password.as_bytes());
        if h.result() == MacResult::new(&self.password_hash) {
            Ok(())
        } else {
            return Err(ErrorStep::WrongLogin.into());
        }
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
                Entity::User(User { itself: TokenItem { id, .. }, .. }) => id,
            },
            entity,
        );
    });

    Ok(())
}

pub async fn save_entities(db: &impl DB, entities: &BTreeMap<u32, Entity>) -> Result<()> {
    let v: Vec<&Entity> = entities.values().collect();
    db.obj_set(0, AppID::Officer as u32, v).await.map_err(Error::from)
}

fn edit_access(access: &mut u32, app: AppID, val: u32) {
    *access &= !(0b11 << (app as u32 * 2));
    *access |= val << (app as u32 * 2);
}
