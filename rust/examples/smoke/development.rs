//! Shared Windows development admission checks.
use super::identity::plain;
use anyhow::{ensure, Result};
use std::{
    fs::{File, OpenOptions},
    os::windows::fs::OpenOptionsExt,
    path::Path,
};
pub(super) fn loader(root: &Path) -> Result<()> {
    use std::os::windows::ffi::OsStringExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemDirectoryW(path: *mut u16, size: u32) -> u32;
    }
    let mut buf = [0u16; 32768];
    let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    ensure!(n > 0 && n < buf.len(), "system directory");
    let actual = std::ffi::OsString::from_wide(&buf[..n]);
    let expected = root.join("System32");
    ensure!(
        expected.as_os_str().eq_ignore_ascii_case(&actual),
        "unexpected loader path"
    );
    plain(&expected)?;
    ensure!(
        expected.canonicalize()? == Path::new(&actual).canonicalize()?,
        "loader identity"
    );
    Ok(())
}

// A copied record or driver still uses the same bound model directory.
// Consume before spawning and never remove the marker, even on failure.
pub(super) fn claim(model: &Path, id: &str, record: &str, driver: &str) -> Result<File> {
    use std::io::Write;
    let path = model.with_file_name(format!("tinybuilder-development-{id}.used"));
    let mut marker = OpenOptions::new()
        .create_new(true)
        .write(true)
        .share_mode(0)
        .open(path)?;
    writeln!(marker, "{id} {record} {driver}")?;
    marker.sync_all()?;
    Ok(marker)
}
