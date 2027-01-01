//! All types and operations (action and render)

pub mod auth;
pub mod bio;
mod compo;
mod dto;
mod error_print;
mod errs;
pub mod front;
pub mod fs;
pub mod home;
mod lang;
mod lang_fr;
pub mod menu;
mod name;
pub mod wiki;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub use ErrorStep;
pub use auth::{Entity, Token};
pub use dto::*;
pub use error_print::*;
pub use errs::{Result, *};
pub use lang::*;
pub use lang_fr::LANG_FR;
use n1_db::DB;
pub use name::Name;
use serde_repr::{Deserialize_repr, Serialize_repr};
use tokio::sync::{Mutex, RwLock};

/// The application identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr, Default)]
#[repr(u8)]
#[non_exhaustive]
pub enum AppID {
    #[default]
    None = 0,
    Officer = 1,
    FileSytem = 2,
    Bio = 3,
    Wiki = 4,
}

impl TryFrom<u8> for AppID {
    type Error = ErrorStep;
    fn try_from(v: u8) -> std::result::Result<Self, Self::Error> {
        match v {
            0 => Ok(AppID::None),
            1 => Ok(AppID::Officer),
            2 => Ok(AppID::FileSytem),
            3 => Ok(AppID::Bio),
            4 => Ok(AppID::Wiki),
            _ => Err(ErrorStep::NotFoundApp { app: v }),
        }
    }
}

/// Requst information. Used with a [`DB`] to call each action or render.
pub struct OpRequest<D: DTO> {
    pub common: Arc<Common>,
    pub token: Token,
    pub dto: D,
}

/// Common value shared between all operations.
pub struct Common {
    pub lang: &'static Lang,

    pub entities: RwLock<BTreeMap<u32, Entity>>,
    pub shadow: RwLock<BTreeSet<u32>>,
    pub fs: LockMap<fs::FSState>,
    pub wiki: LockMap<wiki::WikiState>,
}

impl Common {
    pub async fn new(db: &impl DB) -> Result<Self> {
        let c = Common {
            lang: &LANG_FR,
            entities: RwLock::new(BTreeMap::new()),
            shadow: RwLock::new(BTreeSet::new()),
            fs: LockMap(Mutex::new(BTreeMap::new())),
            wiki: LockMap(Mutex::new(BTreeMap::new())),
        };

        auth::init(db, &c).await?;
        home::init(db, &c).await?;

        bio::generate_all_pages(db, &c).await?;
        fs::init(db, &c).await?;
        wiki::render_pub_all(db, &c).await?;

        Ok(c)
    }

    pub async fn get_entity(&self, id: u32) -> Result<Entity> {
        let entities = self.entities.read().await;
        let entity = entities.get(&id).ok_or(ErrorStep::NotFoundEntity { entity: id })?;
        Ok(entity.clone())
    }

    pub async fn get_entity_name(&self, id: u32) -> Result<Name> {
        let entities = self.entities.read().await;
        let entity = entities.get(&id).ok_or(ErrorStep::NotFoundEntity { entity: id })?;
        Ok(entity.name().clone())
    }
}

/// A async Map indexed by entity id.
pub struct LockMap<T>(Mutex<BTreeMap<u32, Arc<RwLock<T>>>>);

impl<T: Default> LockMap<T> {
    /// Get data of a specific user. If not exist, the data is created and saved.
    pub async fn get(&self, owner: u32) -> Result<Arc<RwLock<T>>> {
        let mut guard = self.0.lock().await;
        let arc = match guard.get(&owner) {
            Some(arc) => arc.clone(),
            None => {
                let arc = Arc::new(RwLock::new(T::default()));
                guard.insert(owner, arc.clone());
                arc
            }
        };
        Ok(arc)
    }
}

/// Call all function that generate cached pages for a specific entity.
pub async fn render_page_entity(db: &impl DB, common: &Common, id: u32) -> Result<()> {
    let entities = common.entities.read().await;
    let entity = entities.get(&id).ok_or_else(|| ErrorStep::NotFoundEntity { entity: id })?;

    let b = db.obj_get(id, AppID::Bio as u32).await?;
    bio::generate_one_page(db, common, entity.name(), &b).await?;

    wiki::render_pub_entity(db, common, &entity).await?;

    Ok(())
}
