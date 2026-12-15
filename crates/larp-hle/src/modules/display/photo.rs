//! Offline Photo Mode. A successful screenshot means there is a complete
//! local PNG, not merely a pending request on the render thread.

use super::{HRESULT, This, c_void, put};
use crate::modules::xasync::E_INVALIDARG;
use std::fs::{self, File};
use std::io::{self, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows_sys::Win32::Storage::FileSystem::{MOVEFILE_WRITE_THROUGH, MoveFileExW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

// XAppCaptureTakeScreenshotResult, as checked by Microsoft's GDK interop tests:
// https://github.com/microsoft/XBOX-GDK-dotnet/blob/fccd82187d24384f166a0a843b2a9f9043eafc1e/tests/GDK.Net.Tests/CaptureContractTests.cs#L130-L134
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Receipt {
    local_id: [u8; 250],
    formats: u16,
}

const _: () = assert!(size_of::<Receipt>() == 252 && std::mem::offset_of!(Receipt, formats) == 250);
const EMPTY: Receipt = Receipt {
    local_id: [0; 250],
    formats: 0,
};
const SDR: u16 = 1;
const E_FAIL: HRESULT = 0x8000_4005u32 as i32;

fn folder() -> io::Result<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join("ViceVisor").join("Photos"))
        .ok_or_else(|| io::Error::other("Local AppData is unavailable"))
}

fn timestamp() -> String {
    // SAFETY: GetLocalTime writes the provided SYSTEMTIME.
    let now = unsafe {
        let mut now = std::mem::zeroed();
        GetLocalTime(&mut now);
        now
    };
    format!(
        "Vice-{:04}{:02}{:02}-{:02}{:02}{:02}-{:03}",
        now.wYear, now.wMonth, now.wDay, now.wHour, now.wMinute, now.wSecond, now.wMilliseconds
    )
}

// The temporary file and its destination share a directory. Unlike rename
// on Windows, moving with no REPLACE_EXISTING cannot clobber another photo.
fn publish(temp: &Path, path: &Path) -> io::Result<()> {
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let from = wide(temp);
    let to = wide(path);
    // SAFETY: both absolute paths are live, NUL-terminated UTF-16 strings.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_WRITE_THROUGH) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn save(dir: &Path, stamp: &str, bytes: &[u8]) -> io::Result<Receipt> {
    fs::create_dir_all(dir)?;
    for index in 0..100 {
        let id = if index == 0 {
            stamp.to_owned()
        } else {
            format!("{stamp}-{index:02}")
        };
        if id.len() >= EMPTY.local_id.len() {
            return Err(io::Error::other("photo ID too long"));
        }
        let path = dir.join(format!("{id}.png"));
        let temp = dir.join(format!("{id}.part"));
        if path.try_exists()? {
            continue;
        }
        let mut file = match File::create_new(&temp) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let written = file.write_all(bytes).and_then(|_| file.sync_all());
        drop(file);
        if let Err(e) = written.and_then(|_| publish(&temp, &path)) {
            let _ = fs::remove_file(&temp);
            if e.kind() == io::ErrorKind::AlreadyExists {
                continue;
            }
            return Err(e);
        }
        let mut receipt = EMPTY;
        receipt.local_id[..id.len()].copy_from_slice(id.as_bytes());
        receipt.formats = SDR;
        tracing::info!(path = %path.display(), bytes = bytes.len(), "Photo Mode: saved PNG");
        return Ok(receipt);
    }
    Err(io::Error::other("no free filename for this photo"))
}

fn capture() -> io::Result<Receipt> {
    // Bound concurrent readbacks, CPU encodes and disk writes to a single shot.
    static BUSY: Mutex<()> = Mutex::new(());
    let _guard = BUSY
        .try_lock()
        .map_err(|_| io::Error::other("photo already in progress"))?;
    let dir = folder()?;
    let stamp = timestamp();
    let bytes = larp_gpu::screenshot_png()?;
    save(&dir, &stamp, &bytes)
}

fn complete(out: *mut Receipt, take: impl FnOnce() -> io::Result<Receipt>) -> HRESULT {
    if out.is_null() {
        return E_INVALIDARG;
    }
    match take() {
        Ok(result) => put(out, result),
        Err(error) => {
            put(out, EMPTY);
            tracing::warn!(%error, "Photo Mode: screenshot not saved");
            match error.raw_os_error() {
                Some(code) if code > 0 => (0x8007_0000u32 | (code as u32 & 0xffff)) as i32,
                _ => E_FAIL,
            }
        }
    }
}

pub(super) extern "system" fn take_screenshot(
    _: This,
    _user: *const c_void,
    result: *mut c_void,
) -> HRESULT {
    complete(result.cast(), capture)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photo_errors_do_not_claim_a_file_or_consume_an_invalid_request() {
        assert_eq!(
            complete(std::ptr::null_mut(), || panic!("no result buffer")),
            E_INVALIDARG
        );
        let mut out = Receipt {
            local_id: [42; 250],
            formats: 3,
        };
        assert_eq!(
            complete(&mut out, || Err(io::Error::other("no frame"))),
            E_FAIL
        );
        assert_eq!(out, EMPTY);
        let denied = complete(&mut out, || Err(io::Error::from_raw_os_error(5)));
        assert_eq!(denied, 0x8007_0005u32 as i32);
        assert_eq!(out, EMPTY);
    }

    #[test]
    fn photo_commits_one_new_file_and_returns_its_id_only_on_success() {
        let dir =
            std::env::temp_dir().join(format!("vv-photo-{}-{}", std::process::id(), timestamp()));
        fs::create_dir(&dir).unwrap();
        let stamp = "Vice-20300101-235959-100";
        let first = dir.join(format!("{stamp}.png"));
        let partial = dir.join(format!("{stamp}-01.part"));
        let other = dir.join(format!("{stamp}-02.png"));
        let mut out = EMPTY;
        assert_eq!(complete(&mut out, || save(&dir, stamp, b"first")), 0);
        assert_eq!(out.formats, SDR);
        assert_eq!(&out.local_id[..stamp.len()], stamp.as_bytes());
        assert_eq!(out.local_id[stamp.len()], 0);
        fs::write(&partial, b"busy").unwrap();
        assert!(publish(&partial, &first).is_err());
        assert_eq!(complete(&mut out, || save(&dir, stamp, b"new")), 0);
        let name = format!("{stamp}-02\0");
        assert_eq!(&out.local_id[..name.len()], name.as_bytes());
        assert_eq!(fs::read(&first).unwrap(), b"first");
        assert_eq!(fs::read(&partial).unwrap(), b"busy");
        assert_eq!(fs::read(&other).unwrap(), b"new");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
        assert!(complete(&mut out, || save(&first, stamp, b"error")) < 0);
        assert_eq!(out, EMPTY);
        for file in [first, partial, other] {
            fs::remove_file(file).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }
}
