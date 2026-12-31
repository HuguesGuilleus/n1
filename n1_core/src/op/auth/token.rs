use serde::{Deserialize, Serialize};

use crate::op::AppID;
use crate::{ErrorStep, Result};

/// Information about who mak a requst.
/// If not conncted user, it is set to zero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    /// Own entity's rights.
    pub itself: TokenItem,
    /// Administrator rights.
    /// If true can have write access to all.
    pub is_admin: bool,
    /// Information about user's organization.
    pub organization: TokenItem,
    /// Rights to groups
    pub groups: [TokenItem; Token::EXTERNAL_LEN],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenItem {
    /// The entity identifier
    pub id: u32,
    /// Contain
    /// even bit set read=0 por write=1
    /// odd bits: 0 no access, 1: acces to read or write.
    pub access: u32,
}

impl Token {
    /// Token access length.
    /// The number of external entity (oragnisation or group) bellong to user.
    pub const EXTERNAL_LEN: usize = 30;

    pub fn new_admin() -> Self {
        let mut token = Self::default();
        token.itself.id = 1;
        token.is_admin = true;
        token
    }

    /// Check if the token is authenticated.
    /// Return [`ErrorStep::AuthNone`] if not authenticated.
    pub fn check_auth(&self) -> Result<()> {
        if self.itself.id == 0 {
            return ErrorStep::AuthNone.result();
        }
        Ok(())
    }

    /// Check if the token has admin access.
    pub fn check_isadmin(&self) -> Result<()> {
        self.check_auth()?;
        if !self.is_admin {
            return ErrorStep::AuthForbiddenAdmin.result();
        }
        Ok(())
    }

    /// Check if the token has read access to a specific group and app.
    pub fn check_access_read(&self, owner: u32, app: AppID) -> Result<()> {
        self.check_auth()?;
        if self.is_admin {
            return Ok(());
        }
        let access = self.get_access(owner);
        if can_read(access, app) {
            return Ok(());
        } else {
            return ErrorStep::AuthForbiddenRead { owner, app }.result();
        }
    }

    /// Check if the token has read access to a specific group and app.
    pub fn check_access_write(&self, owner: u32, app: AppID) -> Result<()> {
        self.check_auth()?;
        if self.is_admin {
            return Ok(());
        }
        let access = self.get_access(owner);
        if can_write(access, app) {
            return Ok(());
        } else {
            return ErrorStep::AuthForbiddenRead { owner, app }.result();
        }
    }

    /// Get access information about a spcific owner.
    fn get_access(&self, owner: u32) -> u32 {
        if self.itself.id == owner {
            return self.itself.access;
        } else if self.organization.id == owner {
            return self.organization.access;
        }
        for item in self.groups.iter() {
            if item.id == owner {
                return item.access;
            } else if item.id == 0 {
                break;
            }
        }
        0
    }
}

pub fn can_read(access: u32, app: AppID) -> bool {
    let access_app = get_right(access, app);
    access_app == 0b10 || access_app == 0b11
}

pub fn can_write(access: u32, app: AppID) -> bool {
    get_right(access, app) == 0b11
}

/// Return the access value for a specific rights.
/// 0 | 1 => None
/// 0b10 => read
/// 0b11 => write
pub fn get_right(access: u32, app: AppID) -> u32 {
    (access >> (app as u32 * 2)) & 0b11
}

impl Default for Token {
    fn default() -> Self {
        Self {
            is_admin: false,
            itself: TokenItem { id: 0, access: 0 },
            organization: TokenItem { id: 0, access: 0 },
            groups: [TokenItem { id: 0, access: 0 }; Token::EXTERNAL_LEN],
        }
    }
}

impl Default for TokenItem {
    fn default() -> Self {
        Self { id: 0, access: 0 }
    }
}

/// Merge all app rights into on u32 access.
pub fn merge_rights<const N: usize>(apps: [(AppID, bool); N]) -> u32 {
    let mut rights = 0;
    for (app, write) in apps {
        if write {
            rights |= 0b11 << (app as u32 * 2);
        } else {
            rights |= 0b10 << (app as u32 * 2);
        }
    }
    rights
}

#[test]
fn token_check_access_read() {
    assert_eq!(AppID::FileSytem as u32, 2);
    let mut token = Token {
        itself: TokenItem { id: 1, access: 0b11_00_00_00 },
        is_admin: false,
        organization: TokenItem { id: 0, access: 0 },
        groups: [TokenItem { id: 0, access: 0 }; Token::EXTERNAL_LEN],
    };
    token.groups[0].id = 5;
    token.groups[0].access = 0b10_00_00;
    assert!(token.check_access_read(1, AppID::Bio).is_ok());
    assert!(token.check_access_write(1, AppID::Bio).is_ok());
    assert!(token.check_access_read(5, AppID::FileSytem).is_ok());
    assert!(token.check_access_write(5, AppID::FileSytem).is_err());
    assert!(can_read(0b10_00_00, AppID::FileSytem));
    assert!(!can_write(0b10_00_00, AppID::FileSytem));
}
