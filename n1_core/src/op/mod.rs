pub mod auth;
pub mod bio;
mod compo;
mod dto;
mod error_print;
pub mod fs;
pub mod home;
mod lang;
mod lang_en;
mod lang_fr;
pub mod menu;
mod name;
pub mod wiki;

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use n1_tool::DB;
use serde_repr::Deserialize_repr;
use serde_repr::Serialize_repr;
use tokio::sync::Mutex;
use tokio::sync::RwLock;

use crate::ErrorStep;
use crate::Result;
pub use auth::*;
pub use dto::*;
pub use error_print::*;
pub use lang::*;
pub use lang_en::LANG_EN;
pub use lang_fr::LANG_FR;
pub use name::Name;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize_repr, Deserialize_repr, Default)]
#[repr(u8)]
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
        let entity = entities
            .get(&id)
            .ok_or(ErrorStep::NotFoundEntity { entity: id })?;
        if entity.is_none() {
            ErrorStep::ExpectRealEntity { entity: id }.result()?
        }
        Ok(entity.clone())
    }

    pub async fn get_entity_name(&self, id: u32) -> Result<Name> {
        let entities = self.entities.read().await;
        let entity = entities
            .get(&id)
            .ok_or(ErrorStep::NotFoundEntity { entity: id })?;
        if entity.is_none() {
            ErrorStep::ExpectRealEntity { entity: id }.result()?
        }
        Ok(entity.name().clone())
    }
}

pub struct LockMap<T>(Mutex<BTreeMap<u32, Arc<RwLock<T>>>>);

impl<T: Default> LockMap<T> {
    /// Get data of a specific user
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

pub async fn render_page_entity(db: &impl DB, common: &Common, id: u32) -> Result<()> {
    let entities = common.entities.read().await;
    let entity = entities.get(&id).ok_or_else(|| ErrorStep::NotFoundObject {
        owner: 0,
        object: id,
        type_name: "entity",
    })?;

    let b = db.obj_get(id, AppID::Bio as u32).await?;
    bio::generate_one_page(db, common, entity.name(), &b).await?;

    wiki::render_pub_entity(db, common, &entity).await?;

    Ok(())
}
