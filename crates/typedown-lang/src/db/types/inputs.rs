//! Input types for the incremental database

use std::{collections::HashMap, fs, io, path::PathBuf, time::SystemTime};

use crate::db::TypedownDatabase;
use typedown_incremental::query_input;

use typedown_types::{file_stream::FileStream, stream::Utf8Stream};

/// File metadata
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileMetadata {
  /// Last modification time
  pub mtime: SystemTime,
  /// Creation time
  pub ctime: SystemTime,
}

impl Default for FileMetadata {
  fn default() -> Self {
    Self {
      mtime: SystemTime::UNIX_EPOCH,
      ctime: SystemTime::UNIX_EPOCH,
    }
  }
}

impl FileMetadata {
  pub fn mtime_epoch_secs(&self) -> u64 {
    self
      .mtime
      .duration_since(SystemTime::UNIX_EPOCH)
      .map(|duration| duration.as_secs())
      .unwrap_or(0)
  }

  pub fn ctime_epoch_secs(&self) -> u64 {
    self
      .ctime
      .duration_since(SystemTime::UNIX_EPOCH)
      .map(|duration| duration.as_secs())
      .unwrap_or(0)
  }
}

/// Types of file-handle: path-based or editor-managed content
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FileHandle {
  /// A file on disk with metadata
  Path(PathBuf, FileMetadata),
  /// Content provided directly by the editor buffer, with a virtual file path
  Content(PathBuf, String, FileMetadata),
}

impl FileHandle {
  pub fn open(&self) -> io::Result<Box<dyn Utf8Stream>> {
    match self {
      FileHandle::Path(path, _) => {
        let file = fs::File::open(path)?;
        Ok(Box::new(FileStream::new(file)))
      }
      FileHandle::Content(_, content, _) => {
        let cursor = io::Cursor::new(content.as_bytes().to_vec());
        Ok(Box::new(FileStream::new(cursor)))
      }
    }
  }

  /// Return the path for this handle
  pub fn path(&self) -> Option<&PathBuf> {
    match self {
      FileHandle::Path(path, _) => Some(path),
      FileHandle::Content(path, _, _) => Some(path),
    }
  }

  /// Read the full file content as a String without going through Utf8Stream
  pub fn read_to_string(&self) -> io::Result<String> {
    match self {
      FileHandle::Path(path, _) => fs::read_to_string(path),
      FileHandle::Content(_, content, _) => Ok(content.clone()),
    }
  }

  /// Return the metadata for this handle
  pub fn metadata(&self) -> &FileMetadata {
    match self {
      FileHandle::Path(_, metadata) | FileHandle::Content(_, _, metadata) => metadata,
    }
  }
}

/// A file input struct
#[query_input(TypedownDatabase)]
pub struct File {
  #[return_ref]
  handle: FileHandle,
}

/// A project input struct representing files in a project
/// `files` maps each tracked path to its stable `File` ID
/// It only changes when files are added or removed, not when their content changes
#[query_input(TypedownDatabase)]
pub struct Project {
  #[return_ref]
  root_dir: PathBuf,
  #[return_ref]
  files: HashMap<PathBuf, File>,
  custom_component_contract: Option<File>,
}
