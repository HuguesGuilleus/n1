use std::fmt::Display;
use std::io;
use std::num::ParseIntError;
use std::str::Utf8Error;

use n1_tool::DBError::{self, DBInternal};

use crate::op::{AppID, Name, Token};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub struct Error(pub Vec<ErrorStep>);

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ErrorCategory {
    AuthForbidden,
    AuthNone,
    BadRequest,
    Internal,
    NotFound,
}

impl Error {
    pub fn new<const N: usize>(steps: [ErrorStep; N]) -> Self {
        let mut v = Vec::new();
        for s in steps.into_iter() {
            v.push(s);
        }
        Self(v)
    }

    pub fn push(mut self, context: impl Into<ErrorStep>) -> Self {
        self.0.push(context.into());
        self
    }

    pub fn push_result(mut self, context: impl Into<ErrorStep>) -> Result<()> {
        self.0.push(context.into());
        Err(self)
    }

    pub fn category(&self) -> ErrorCategory {
        self.0
            .get(0)
            .map(|step| step.category())
            .unwrap_or(ErrorCategory::Internal)
    }
}

impl From<ErrorStep> for Error {
    fn from(value: ErrorStep) -> Self {
        Error(vec![value])
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for step in &self.0 {
            write!(f, "{}: ", step.to_string())?;
        }
        Ok(())
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum ErrorStep {
    Action(&'static str),
    AlreadyExistName {
        name: Name,
    },
    AlreadyConnected,
    AuthForbiddenAdmin,
    AuthForbiddenRead {
        owner: u32,
        app: AppID,
    },
    AuthForbiddenWrite {
        owner: u32,
        app: AppID,
    },
    AuthNone,
    DB(DBError),
    DBDataNotString {
        owner: u32,
        object: u32,
        err: Utf8Error,
    },
    BodyRead(io::Error),
    BodyDecode(serde_json::Error),
    ExpectRealEntity {
        entity: u32,
    },
    ExpectGroupEntity {
        entity: u32,
    },
    ExpectOrganizationEntity {
        entity: u32,
    },
    ExpectUserEntity {
        entity: u32,
    },
    FieldEmpty {
        name: &'static str,
    },
    FieldParsing {
        name: &'static str,
    },
    FieldZero {
        name: &'static str,
    },
    IncoherentFS {
        owner: u32,
        id: u32,
    },
    NameEmpty,
    NameInvalid,
    NameTooLong {
        len: usize,
    },
    NeedNoData,
    NoLeftSpaceForGroup,
    NotFoundEntity {
        entity: u32,
    },
    NotFoundHandler,
    NotFoundObject {
        owner: u32,
        object: u32,
        type_name: &'static str,
    },
    NotFoundApp {
        app: u8,
    },
    ParsingBody {
        err: serde_json::Error,
    },
    Parsing2Integer,
    ParsingInteger {
        err: ParseIntError,
    },
    PathPartEmpty,
    PathPartDots,
    PathPartIsDirectory {
        id: u32,
    },
    PathPartIsFile {
        id: u32,
    },
    UnknownAccess {
        access: u32,
    },
    WrongLogin,
}

impl ErrorStep {
    pub fn result(self) -> Result<()> {
        Err(Error(vec![self]))
    }

    pub fn category(&self) -> ErrorCategory {
        match self {
            ErrorStep::Action(..) => ErrorCategory::BadRequest,
            ErrorStep::AlreadyConnected => ErrorCategory::AuthForbidden,
            ErrorStep::AlreadyExistName { .. } => ErrorCategory::BadRequest,
            ErrorStep::AuthNone => ErrorCategory::AuthNone,
            ErrorStep::AuthForbiddenAdmin => ErrorCategory::AuthForbidden,
            ErrorStep::AuthForbiddenRead { .. } => ErrorCategory::AuthForbidden,
            ErrorStep::AuthForbiddenWrite { .. } => ErrorCategory::AuthForbidden,
            ErrorStep::BodyRead(..) => ErrorCategory::BadRequest,
            ErrorStep::BodyDecode(..) => ErrorCategory::BadRequest,
            ErrorStep::DB(DBError::ClientConnexion) => ErrorCategory::BadRequest,
            ErrorStep::DB(
                DBError::Decode(..)
                | DBError::Encode(..)
                | DBError::GetTime
                | DBInternal
                | DBError::Io(..)
                | DBError::MagicNumber { .. }
                | DBError::RandomIOFail(..),
            ) => ErrorCategory::Internal,
            ErrorStep::DB(DBError::NotFoundID { .. } | DBError::NotFoundPath { .. }) => {
                ErrorCategory::NotFound
            }
            ErrorStep::DBDataNotString { .. } => ErrorCategory::Internal,
            ErrorStep::ExpectRealEntity { .. } => ErrorCategory::BadRequest,
            ErrorStep::ExpectGroupEntity { .. } => ErrorCategory::BadRequest,
            ErrorStep::ExpectOrganizationEntity { .. } => ErrorCategory::BadRequest,
            ErrorStep::ExpectUserEntity { .. } => ErrorCategory::BadRequest,
            ErrorStep::FieldEmpty { .. } => ErrorCategory::BadRequest,
            ErrorStep::FieldParsing { .. } => ErrorCategory::BadRequest,
            ErrorStep::FieldZero { .. } => ErrorCategory::BadRequest,
            ErrorStep::IncoherentFS { .. } => ErrorCategory::Internal,
            ErrorStep::NameEmpty => ErrorCategory::BadRequest,
            ErrorStep::NameInvalid => ErrorCategory::BadRequest,
            ErrorStep::NameTooLong { .. } => ErrorCategory::BadRequest,
            ErrorStep::NeedNoData => ErrorCategory::BadRequest,
            ErrorStep::NoLeftSpaceForGroup => ErrorCategory::BadRequest,
            ErrorStep::NotFoundApp { .. } => ErrorCategory::NotFound,
            ErrorStep::NotFoundEntity { .. } => ErrorCategory::NotFound,
            ErrorStep::NotFoundHandler => ErrorCategory::NotFound,
            ErrorStep::NotFoundObject { .. } => ErrorCategory::NotFound,
            ErrorStep::ParsingBody { .. } => ErrorCategory::BadRequest,
            ErrorStep::Parsing2Integer => ErrorCategory::BadRequest,
            ErrorStep::ParsingInteger { .. } => ErrorCategory::BadRequest,
            ErrorStep::PathPartDots => ErrorCategory::BadRequest,
            ErrorStep::PathPartEmpty => ErrorCategory::BadRequest,
            ErrorStep::PathPartIsDirectory { .. } => ErrorCategory::BadRequest,
            ErrorStep::PathPartIsFile { .. } => ErrorCategory::BadRequest,
            ErrorStep::UnknownAccess { .. } => ErrorCategory::BadRequest,
            ErrorStep::WrongLogin => ErrorCategory::NotFound,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            ErrorStep::Action(action) => format!("in action {}", action),
            ErrorStep::AlreadyConnected => "already connected".to_string(),
            ErrorStep::AlreadyExistName { name } => format!("{:?} already exist", name),
            ErrorStep::AuthNone => "need auth".to_string(),
            ErrorStep::AuthForbiddenAdmin => "access forbidden for non-admin".to_string(),
            ErrorStep::AuthForbiddenRead { owner, app } => {
                format!(
                    "forbidden read access to {owner} for app {} {app:?}",
                    *app as u8
                )
            }
            ErrorStep::AuthForbiddenWrite { owner, app } => {
                format!(
                    "forbidden write access to {owner} for app {} {app:?}",
                    *app as u8
                )
            }
            ErrorStep::BodyRead(err) => format!("read body fail: {}", err),
            ErrorStep::BodyDecode(err) => format!("decode body fail: {}", err),
            ErrorStep::DB(DBError::ClientConnexion) => "client connexion is broken".to_string(),
            ErrorStep::DB(DBError::Decode(err)) => format!("Decode client data: {}", err),
            ErrorStep::DB(DBError::Encode(err)) => format!("Encode client data: {}", err),
            ErrorStep::DB(DBError::GetTime) => format!("get time from system"),
            ErrorStep::DB(DBError::DBInternal) => format!("database internal error"),
            ErrorStep::DB(DBError::Io(kind)) => format!("io error: {:?}", kind),
            ErrorStep::DB(DBError::MagicNumber { got, expected }) => {
                format!("wrong magic number: got {:?}, expected {:?}", got, expected)
            }
            ErrorStep::DB(DBError::NotFoundID { owner, object }) => {
                format!("not found owner={owner} object={object}")
            }
            ErrorStep::DB(DBError::NotFoundPath { path }) => format!("not found path : {:?}", path),
            ErrorStep::DB(DBError::RandomIOFail(kind)) => format!("random io fail {kind}"),
            ErrorStep::DBDataNotString { owner, object, err } => {
                format!("DB data not string: owner={owner} object={object} err={err}")
            }
            ErrorStep::ExpectRealEntity { entity } => format!("expect {entity} is a real entity"),
            ErrorStep::ExpectGroupEntity { entity } => format!("expect {entity} is a group entity"),
            ErrorStep::ExpectOrganizationEntity { entity } => {
                format!("expect {entity} is an organization entity")
            }
            ErrorStep::ExpectUserEntity { entity } => format!("expect {entity} is a user entity"),
            ErrorStep::FieldZero { name } => format!("field {name:?} is zero"),
            ErrorStep::FieldParsing { name } => format!("parsing fail in field {name:?}"),
            ErrorStep::FieldEmpty { name } => format!("field {name:?} is empty"),
            ErrorStep::IncoherentFS { id, owner } => {
                format!("incoherent filesystem in owner={owner} with id={id}")
            }
            ErrorStep::NameEmpty => "name could not be empty".to_string(),
            ErrorStep::NameInvalid => "invalid name (contain spaces or underscores)".to_string(),
            ErrorStep::NameTooLong { len } => format!("name too long: {len}"),
            ErrorStep::NeedNoData => "need no data".to_string(),
            ErrorStep::NoLeftSpaceForGroup => {
                format!("no left space for group (max: {})", Token::EXTERNAL_LEN)
            }
            ErrorStep::NotFoundApp { app } => format!("not found app {app}"),
            ErrorStep::NotFoundEntity { entity } => format!("not found entity {entity}"),
            ErrorStep::NotFoundHandler => "not found handler for the this request".to_string(),
            ErrorStep::NotFoundObject {
                owner,
                object,
                type_name,
            } => format!("not found for owner={owner} object({type_name})={object}"),
            ErrorStep::Parsing2Integer => {
                "need `owner,object` format with two integers".to_string()
            }
            ErrorStep::ParsingBody { err } => format!("parsing JSON body: {err}"),
            ErrorStep::ParsingInteger { err } => format!("parsing integer: {err}"),
            ErrorStep::PathPartEmpty => "empty path part".to_string(),
            ErrorStep::PathPartDots => "invalid path part '.' or '..'".to_string(),
            ErrorStep::PathPartIsDirectory { id } => format!("part {id} is a directory"),
            ErrorStep::PathPartIsFile { id } => format!("part {id} is a regular file"),
            ErrorStep::UnknownAccess { access } => format!("unknown access {access:b}"),
            ErrorStep::WrongLogin => "wrong login".to_string(),
        }
    }
}

impl From<DBError> for Error {
    fn from(err: DBError) -> Self {
        Error(vec![ErrorStep::DB(err)])
    }
}
