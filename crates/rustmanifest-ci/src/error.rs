// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

//! Error type shared by the generator and its filesystem helpers.

use std::{error, fmt, io, path::PathBuf};

use masterror::AppError;

/// Failures raised while generating or editing CI files.
#[derive(Debug)]
pub enum CiError {
    /// A file could not be read or written.
    Io {
        /// File involved in the failure.
        path:   PathBuf,
        /// Underlying operating-system error.
        source: io::Error
    },
    /// The requested job is not part of the catalog.
    UnknownJob {
        /// Job name supplied by the caller.
        name: String
    },
    /// A generated file already exists and overwriting was not requested.
    AlreadyExists {
        /// File that already exists.
        path: PathBuf
    },
    /// The job reference was not found in the main workflow file.
    MissingMarker {
        /// Main workflow file that was inspected.
        path: PathBuf,
        /// Job whose reference was missing.
        job:  String
    },
    /// No main workflow file was found for automatic provider detection.
    NoConfigFound {
        /// Repository root that was inspected.
        root: PathBuf
    }
}

impl fmt::Display for CiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io {
                path,
                source
            } => write!(f, "cannot access {}: {source}", path.display()),
            Self::UnknownJob {
                name
            } => write!(f, "unknown job {name:?}"),
            Self::AlreadyExists {
                path
            } => write!(f, "file already exists: {}", path.display()),
            Self::MissingMarker {
                path,
                job
            } => {
                write!(f, "job {job:?} has no reference in {}", path.display())
            }
            Self::NoConfigFound {
                root
            } => write!(
                f,
                "no CI configuration found under {}; run init first",
                root.display()
            )
        }
    }
}

impl error::Error for CiError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Io {
                source, ..
            } => Some(source),
            Self::UnknownJob {
                ..
            }
            | Self::AlreadyExists {
                ..
            }
            | Self::MissingMarker {
                ..
            }
            | Self::NoConfigFound {
                ..
            } => None
        }
    }
}

impl From<CiError> for AppError {
    fn from(error: CiError) -> Self {
        let message = error.to_string();
        match error {
            CiError::Io {
                source, ..
            } => Self::internal(message).with_context(source),
            CiError::UnknownJob {
                ..
            }
            | CiError::AlreadyExists {
                ..
            }
            | CiError::MissingMarker {
                ..
            }
            | CiError::NoConfigFound {
                ..
            } => Self::bad_request(message)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{CiError, error, io};

    #[test]
    fn unknown_job_has_no_source() {
        let err = CiError::UnknownJob {
            name: "nope".to_owned()
        };
        assert!(error::Error::source(&err).is_none());
        assert!(err.to_string().contains("nope"));
    }

    #[test]
    fn io_error_has_a_source() {
        let err = CiError::Io {
            path:   "ci.yml".into(),
            source: io::Error::new(io::ErrorKind::NotFound, "gone")
        };
        assert!(error::Error::source(&err).is_some());
        assert!(err.to_string().contains("ci.yml"));
    }

    #[test]
    fn every_variant_renders_and_converts() {
        let variants = [
            CiError::Io {
                path:   "ci.yml".into(),
                source: io::Error::new(io::ErrorKind::PermissionDenied, "denied")
            },
            CiError::AlreadyExists {
                path: "ci.yml".into()
            },
            CiError::MissingMarker {
                path: "ci.yml".into(),
                job:  "fmt".to_owned()
            },
            CiError::NoConfigFound {
                root: ".".into()
            }
        ];
        for err in variants {
            assert_ne!(err.to_string(), "");
            let _source = error::Error::source(&err);
            let app: masterror::AppError = err.into();
            assert_ne!(app.to_string(), "");
        }
    }
}
