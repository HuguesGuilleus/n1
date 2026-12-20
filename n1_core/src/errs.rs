use std::fmt::Display;
use std::io;
use std::num::ParseIntError;
use std::str::Utf8Error;

use n1_tool::DBError;

use crate::op::{AppID, Name};

pub type Result<T> = std::result::Result<T, Error>;

/// The error stack.
/// Index 0 is the lower operation error.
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
    /// Create a new error from a slices of error.
    pub fn new<const N: usize>(steps: [ErrorStep; N]) -> Self {
        let mut v = Vec::with_capacity(N);
        for s in steps.into_iter() {
            v.push(s);
        }
        Self(v)
    }

    pub fn push(mut self, context: impl Into<ErrorStep>) -> Self {
        self.0.push(context.into());
        self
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
        write!(f, "fail")?;
        for step in &self.0 {
            write!(f, ": {:?}", step)?;
        }
        Ok(())
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum ErrorStep {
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
        field: &'static str,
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
                | DBError::DBInternal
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
}

impl From<DBError> for Error {
    fn from(err: DBError) -> Self {
        Error(vec![ErrorStep::DB(err)])
    }
}
