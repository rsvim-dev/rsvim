//! APIs for the `fs` module — the synchronous half.
//!
//! Every `*Sync` function plus `fs.close` and `fs.readDirClose`. The work
//! itself is in [`crate::js::binding::fs::internal`]; what happens here is
//! argument parsing, turning a `TheErr` into a javascript exception, and boxing
//! results into the shapes `fs.min.js` expects.
//!
//! An open file is a [`FileHandle`] class instance, not a resource id: the
//! javascript `fs.File` holds it, and the garbage collector closes a file the
//! script forgot to close. An open directory is a [`DirHandle`] for the same
//! reason.
//!
//! The promise-returning counterparts are in [`super::fs_async`].

pub mod internal;
use crate::js::binding::fs::internal::FsDirEntry;
use crate::js::binding::fs::internal::FsFile;
use crate::js::binding::fs::internal::FsMetadata;
use crate::js::binding::fs::internal::FsMkdirOptions;
use crate::js::binding::fs::internal::FsMkdirOptionsBuilder;
use crate::js::binding::fs::internal::FsOpenOptions;
use crate::js::binding::fs::internal::FsOpenOptionsBuilder;
use crate::js::binding::fs::internal::FsReadDir;
use crate::js::binding::fs::internal::FsSymlinkOptions;
use crate::js::binding::fs::internal::fs_link_s;
use crate::js::binding::fs::internal::fs_lstat_s;
use crate::js::binding::fs::internal::fs_mkdir_s;
use crate::js::binding::fs::internal::fs_open_s;
use crate::js::binding::fs::internal::fs_read_dir_next_s;
use crate::js::binding::fs::internal::fs_read_dir_s;
use crate::js::binding::fs::internal::fs_read_file_s;
use crate::js::binding::fs::internal::fs_read_s;
use crate::js::binding::fs::internal::fs_read_text_file_s;
use crate::js::binding::fs::internal::fs_stat_s;
use crate::js::binding::fs::internal::fs_symlink_s;
use crate::js::binding::fs::internal::fs_write_s;
use crate::js::binding::set_function_to;
use crate::js::converter::array_buffer_to_vec;
use crate::js::converter::copy_into_array_buffer;
use crate::js::converter::vec_to_array_buffer;
use crate::prelude::*;
use rquickjs::ArrayBuffer;
use rquickjs::Class;
use rquickjs::Constructor;
use rquickjs::Ctx;
use rquickjs::Exception;
use rquickjs::JsLifetime;
use rquickjs::Object;
use rquickjs::Result as JsResult;
use rquickjs::class::Trace;
use std::str::FromStr;
use std::sync::Arc;
use std::sync::Mutex;

#[cfg(test)]
mod internal_tests;

/// Native state of a javascript `fs.File`.
///
/// `file` is `None` once the file is closed. It is shared through an [`Arc`]
/// because `fs.read`/`fs.write` run on a blocking thread, which cannot borrow a
/// javascript value: they clone the [`Arc`] on the main thread instead. So
/// closing a file while such an operation is in flight is safe, the descriptor
/// is released when the operation finishes.
#[derive(Trace, JsLifetime)]
#[rquickjs::class]
pub struct FileHandle {
  #[qjs(skip_trace)]
  file: Option<Arc<FsFile>>,
}

impl FileHandle {
  pub fn instance<'js>(
    ctx: Ctx<'js>,
    file: FsFile,
  ) -> JsResult<Class<'js, FileHandle>> {
    Class::instance(
      ctx,
      FileHandle {
        file: Some(Arc::new(file)),
      },
    )
  }
}

/// The open file of `handle`, or a javascript error if it is already closed.
pub fn open_file<'js>(
  ctx: &Ctx<'js>,
  api: &str,
  handle: &Class<'js, FileHandle>,
) -> JsResult<Arc<FsFile>> {
  handle.try_borrow()?.file.clone().ok_or_else(|| {
    Exception::throw_message(ctx, &format!("{api}: file is already closed"))
  })
}

/// Native state of a javascript `fs.readDir`/`fs.readDirSync` iterator.
///
/// `dir` is `None` once the iterator is closed. Like [`FileHandle`] it is
/// shared through an [`Arc`] so `fs.readDirNext` can take it to a blocking
/// thread, and it is behind a [`Mutex`] because reading the next entry needs
/// `&mut`.
#[derive(Trace, JsLifetime)]
#[rquickjs::class]
pub struct DirHandle {
  #[qjs(skip_trace)]
  dir: Option<Arc<Mutex<FsReadDir>>>,
}

impl DirHandle {
  pub fn instance<'js>(
    ctx: Ctx<'js>,
    dir: FsReadDir,
  ) -> JsResult<Class<'js, DirHandle>> {
    Class::instance(
      ctx,
      DirHandle {
        dir: Some(Arc::new(Mutex::new(dir))),
      },
    )
  }
}

/// The open directory of `handle`, or a javascript error if it is already
/// closed.
pub fn open_dir<'js>(
  ctx: &Ctx<'js>,
  api: &str,
  handle: &Class<'js, DirHandle>,
) -> JsResult<Arc<Mutex<FsReadDir>>> {
  handle.try_borrow()?.dir.clone().ok_or_else(|| {
    Exception::throw_message(
      ctx,
      &format!("{api}: directory is already closed"),
    )
  })
}

/// Turns a `TheErr` into a javascript exception.
fn throw(ctx: &Ctx<'_>, e: TheErr) -> rquickjs::Error {
  Exception::throw_message(ctx, &e.to_string())
}

/// Parses the options object `fs.open(path, options)` takes.
///
/// `fs.min.js` always passes a fully populated object (it spreads defaults over
/// the caller's argument), so a missing property here only happens when a test
/// calls the internal binding directly — fall back to the defaults then.
pub fn open_options<'js>(
  ctx: &Ctx<'js>,
  options: Option<Object<'js>>,
) -> JsResult<FsOpenOptions> {
  let mut builder = FsOpenOptionsBuilder::default();
  if let Some(object) = options {
    if let Some(v) = object.get::<&str, Option<bool>>("append")? {
      builder.append(v);
    }
    if let Some(v) = object.get::<&str, Option<bool>>("create")? {
      builder.create(v);
    }
    if let Some(v) = object.get::<&str, Option<bool>>("createNew")? {
      builder.create_new(v);
    }
    if let Some(v) = object.get::<&str, Option<bool>>("read")? {
      builder.read(v);
    }
    if let Some(v) = object.get::<&str, Option<bool>>("truncate")? {
      builder.truncate(v);
    }
    if let Some(v) = object.get::<&str, Option<bool>>("write")? {
      builder.write(v);
    }
  }
  builder.build().map_err(|e| {
    Exception::throw_message(ctx, &format!("fs.open: bad options: {}", e))
  })
}

/// Parses the options object `fs.mkdir(path, options)` takes.
pub fn mkdir_options<'js>(
  ctx: &Ctx<'js>,
  options: Option<Object<'js>>,
) -> JsResult<FsMkdirOptions> {
  let mut builder = FsMkdirOptionsBuilder::default();
  if let Some(object) = options {
    if let Some(v) = object.get::<&str, Option<bool>>("recursive")? {
      builder.recursive(v);
    }
    if let Some(v) = object.get::<&str, Option<i32>>("mode")? {
      builder.mode(v as u32);
    }
  }
  builder.build().map_err(|e| {
    Exception::throw_message(ctx, &format!("fs.mkdir: bad options: {}", e))
  })
}

/// Reject embedded NULs before type detection or junction creation, where
/// Windows would interpret the target as ending at the first NUL.
pub fn validate_symlink_paths(
  ctx: &Ctx<'_>,
  oldpath: &str,
  newpath: &str,
) -> JsResult<()> {
  for (name, path) in [("oldpath", oldpath), ("newpath", newpath)] {
    if path.contains('\0') {
      let ctor: Constructor = ctx.globals().get("TypeError")?;
      let message =
        format!("The argument '{name}' must be a string without null bytes");
      let error: Object = ctor.construct((message,))?;
      error.set("code", "ERR_INVALID_ARG_VALUE")?;
      return Err(ctx.throw(error.into_value()));
    }
  }
  Ok(())
}

/// Resolve the link type without changing the target stored in the link.
pub fn symlink_options(
  oldpath: &Path,
  newpath: &Path,
  options: Option<&str>,
) -> Result<FsSymlinkOptions, String> {
  if let Some(kind) = options {
    return FsSymlinkOptions::from_str(kind)
      .map_err(|_| format!("unknown type {kind:?}"));
  }
  if cfg!(windows) {
    let parent = newpath.parent().unwrap_or(Path::new(""));
    if parent.join(oldpath).is_dir() {
      return Ok(FsSymlinkOptions::Dir);
    }
  }
  Ok(FsSymlinkOptions::File)
}

/// `fs.openSync(path, options)`.
pub fn open_sync<'js>(
  ctx: Ctx<'js>,
  path: String,
  options: Option<Object<'js>>,
) -> JsResult<Class<'js, FileHandle>> {
  let options = open_options(&ctx, options)?;
  trace!("fs.openSync path:{:?}, options:{:?}", path, options);
  let file =
    fs_open_s(Path::new(&path), options).map_err(|e| throw(&ctx, e))?;
  FileHandle::instance(ctx, file)
}

/// `fs.close(handle)`.
///
/// Drops the handle's share of the file. An `fs.read`/`fs.write` still in
/// flight keeps its own share, so the descriptor is closed when it finishes.
pub fn close<'js>(
  ctx: Ctx<'js>,
  handle: Class<'js, FileHandle>,
) -> JsResult<()> {
  let file = handle.try_borrow_mut()?.file.take();
  match file {
    Some(file) => {
      trace!("fs.close:{:?}", file.path());
      Ok(())
    }
    None => Err(Exception::throw_message(
      &ctx,
      "fs.close: file is already closed",
    )),
  }
}

/// `fs.readSync(handle, buffer)`.
///
/// Reads at most `buffer.byteLength` bytes into the caller's array buffer and
/// returns the count.
pub fn read_sync<'js>(
  ctx: Ctx<'js>,
  handle: Class<'js, FileHandle>,
  buffer: ArrayBuffer<'js>,
) -> JsResult<i32> {
  let file = open_file(&ctx, "fs.readSync", &handle)?;
  let size = buffer.len();
  trace!("fs.readSync file:{:?}, size:{}", file.path(), size);

  let data = fs_read_s(&file, size).map_err(|e| throw(&ctx, e))?;

  let n = copy_into_array_buffer(&buffer, &data).ok_or_else(|| {
    Exception::throw_message(&ctx, "fs.readSync: detached buffer")
  })?;
  Ok(n as i32)
}

/// `fs.writeSync(handle, buffer)`.
pub fn write_sync<'js>(
  ctx: Ctx<'js>,
  handle: Class<'js, FileHandle>,
  buffer: ArrayBuffer<'js>,
) -> JsResult<i32> {
  let file = open_file(&ctx, "fs.writeSync", &handle)?;
  let data = array_buffer_to_vec(&ctx, buffer.into_value())?;
  trace!("fs.writeSync file:{:?}, len:{}", file.path(), data.len());
  let n = fs_write_s(&file, &data).map_err(|e| throw(&ctx, e))?;
  Ok(n as i32)
}

/// `fs.readDirSync(path)`.
pub fn read_dir_sync<'js>(
  ctx: Ctx<'js>,
  path: String,
) -> JsResult<Class<'js, DirHandle>> {
  trace!("fs.readDirSync:{:?}", path);
  let dir = fs_read_dir_s(Path::new(&path)).map_err(|e| throw(&ctx, e))?;
  DirHandle::instance(ctx, dir)
}

/// `fs.readDirNextSync(handle)`.
///
/// Returns `undefined` once the iterator is exhausted, which `fs.min.js` turns
/// into `{done: true}`.
pub fn read_dir_next_sync<'js>(
  ctx: Ctx<'js>,
  handle: Class<'js, DirHandle>,
) -> JsResult<Option<Object<'js>>> {
  let dir = open_dir(&ctx, "fs.readDirNextSync", &handle)?;
  let mut dir = lock!(dir);
  match fs_read_dir_next_s(&mut dir) {
    Some(Ok(entry)) => Ok(Some(dir_entry_to_object(&ctx, &entry)?)),
    Some(Err(e)) => Err(throw(&ctx, e)),
    None => Ok(None),
  }
}

/// `fs.readDirClose(handle)`.
pub fn read_dir_close<'js>(handle: Class<'js, DirHandle>) -> JsResult<()> {
  trace!("fs.readDirClose");
  handle.try_borrow_mut()?.dir.take();
  Ok(())
}

pub fn metadata_to_object<'js>(
  ctx: &Ctx<'js>,
  meta: &FsMetadata,
) -> JsResult<Object<'js>> {
  let object = Object::new(ctx.clone())?;
  object.set("accessed", meta.accessed)?;
  object.set("created", meta.created)?;
  object.set("modified", meta.modified)?;
  object.set("isDir", meta.is_dir)?;
  object.set("isFile", meta.is_file)?;
  object.set("isSymlink", meta.is_symlink)?;
  object.set("len", meta.len)?;
  object.set("readOnly", meta.read_only)?;
  object.set("fileAttributes", meta.file_attributes)?;
  object.set("creationTime", meta.creation_time)?;
  object.set("lastAccessTime", meta.last_access_time)?;
  object.set("lastWriteTime", meta.last_write_time)?;
  object.set("fileSize", meta.file_size)?;
  object.set("dev", meta.dev)?;
  object.set("ino", meta.ino)?;
  object.set("mode", meta.mode)?;
  object.set("nlink", meta.nlink)?;
  object.set("uid", meta.uid)?;
  object.set("gid", meta.gid)?;
  object.set("rdev", meta.rdev)?;
  object.set("size", meta.size)?;
  object.set("atime", meta.atime)?;
  object.set("atimeNsec", meta.atime_nsec)?;
  object.set("mtime", meta.mtime)?;
  object.set("mtimeNsec", meta.mtime_nsec)?;
  object.set("ctime", meta.ctime)?;
  object.set("ctimeNsec", meta.ctime_nsec)?;
  object.set("blksize", meta.blksize)?;
  object.set("blocks", meta.blocks)?;
  Ok(object)
}

pub fn dir_entry_to_object<'js>(
  ctx: &Ctx<'js>,
  entry: &FsDirEntry,
) -> JsResult<Object<'js>> {
  let object = Object::new(ctx.clone())?;
  object.set("name", entry.name.clone())?;
  object.set("isDir", entry.is_dir)?;
  object.set("isFile", entry.is_file)?;
  object.set("isSymlink", entry.is_symlink)?;
  Ok(object)
}

/// `fs.readFileSync(path)`.
pub fn read_file_sync<'js>(
  ctx: Ctx<'js>,
  path: String,
) -> JsResult<ArrayBuffer<'js>> {
  let data = fs_read_file_s(Path::new(&path)).map_err(|e| throw(&ctx, e))?;
  vec_to_array_buffer(ctx.clone(), data)
}

/// `fs.readTextFileSync(path)`.
pub fn read_text_file_sync<'js>(
  ctx: Ctx<'js>,
  path: String,
) -> JsResult<String> {
  fs_read_text_file_s(Path::new(&path)).map_err(|e| throw(&ctx, e))
}

/// `fs.lstatSync(path)`.
pub fn lstat_sync<'js>(ctx: Ctx<'js>, path: String) -> JsResult<Object<'js>> {
  let meta = fs_lstat_s(Path::new(&path)).map_err(|e| throw(&ctx, e))?;
  metadata_to_object(&ctx, &meta)
}

/// `fs.statSync(path)`.
pub fn stat_sync<'js>(ctx: Ctx<'js>, path: String) -> JsResult<Object<'js>> {
  let meta = fs_stat_s(Path::new(&path)).map_err(|e| throw(&ctx, e))?;
  metadata_to_object(&ctx, &meta)
}

/// `fs.symlinkSync(oldpath, newpath, options)`.
pub fn symlink_sync<'js>(
  ctx: Ctx<'js>,
  oldpath: String,
  newpath: String,
  options: Option<String>,
) -> JsResult<()> {
  validate_symlink_paths(&ctx, &oldpath, &newpath)?;
  let oldpath = Path::new(&oldpath);
  let newpath = Path::new(&newpath);
  let options =
    symlink_options(oldpath, newpath, options.as_deref()).map_err(|e| {
      Exception::throw_range(&ctx, &format!("fs.symlinkSync: {e}"))
    })?;
  fs_symlink_s(oldpath, newpath, options).map_err(|e| throw(&ctx, e))
}

/// `fs.linkSync(oldpath, newpath)`.
pub fn link_sync<'js>(
  ctx: Ctx<'js>,
  oldpath: String,
  newpath: String,
) -> JsResult<()> {
  fs_link_s(Path::new(&oldpath), Path::new(&newpath))
    .map_err(|e| throw(&ctx, e))
}

/// `fs.mkdirSync(path, options)`.
pub fn mkdir_sync<'js>(
  ctx: Ctx<'js>,
  path: String,
  options: Option<Object<'js>>,
) -> JsResult<()> {
  let options = mkdir_options(&ctx, options)?;
  fs_mkdir_s(Path::new(&path), options).map_err(|e| throw(&ctx, e))
}

/// Installs the `fs_*` built-ins on `internal`.
pub fn install<'js>(ctx: &Ctx<'js>, internal: &Object<'js>) -> JsResult<()> {
  set_function_to(ctx, internal, "fs_open_sync", open_sync)?;
  set_function_to(ctx, internal, "fs_close", close)?;
  set_function_to(ctx, internal, "fs_read_sync", read_sync)?;
  set_function_to(ctx, internal, "fs_write_sync", write_sync)?;
  set_function_to(ctx, internal, "fs_read_dir_sync", read_dir_sync)?;
  set_function_to(ctx, internal, "fs_read_dir_next_sync", read_dir_next_sync)?;
  set_function_to(ctx, internal, "fs_read_dir_close", read_dir_close)?;
  set_function_to(ctx, internal, "fs_read_file_sync", read_file_sync)?;
  set_function_to(
    ctx,
    internal,
    "fs_read_text_file_sync",
    read_text_file_sync,
  )?;
  set_function_to(ctx, internal, "fs_lstat_sync", lstat_sync)?;
  set_function_to(ctx, internal, "fs_stat_sync", stat_sync)?;
  set_function_to(ctx, internal, "fs_symlink_sync", symlink_sync)?;
  set_function_to(ctx, internal, "fs_link_sync", link_sync)?;
  set_function_to(ctx, internal, "fs_mkdir_sync", mkdir_sync)?;
  Ok(())
}
