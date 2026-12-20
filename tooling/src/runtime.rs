use crate::archive::{self, Kind, Member};
use anyhow::{ensure, Context, Result};
use regex::Regex;
use serde_json::json;
use sha1::{Digest, Sha1};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    path::Path,
};

pub const REV: &str = "b12359";
pub const UPSTREAM: &str = "b1b770d90d94cad9e9ea5b993bdbc383a522fb28";
pub struct Pin {
    pub target: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
    pub file: &'static str,
    pub sha: &'static str,
    pub libs: &'static [&'static str],
    pattern: &'static str,
}
pub const PINS: [Pin; 3] = [
    Pin {
        target: "x86_64-pc-windows-msvc",
        os: "windows",
        arch: "x64",
        file: "llama-b12359-bin-win-cpu-x64.zip",
        sha: "837c1655e87df3b66989f4be33a792a1399c785bf259038dc75c900096683e69",
        libs: &[
            "ggml.dll",
            "llama.dll",
            "llama-server-impl.dll",
            "llama-common.dll",
            "mtmd.dll",
            "libomp.dll",
            "LICENSE-LLVM-OpenMP",
        ],
        pattern: r"^(ggml(-[a-z0-9-]+)?|llama(-common|-server-impl)?|mtmd|libomp)\.dll$",
    },
    Pin {
        target: "aarch64-apple-darwin",
        os: "macos",
        arch: "arm64",
        file: "llama-b12359-bin-macos-arm64.tar.gz",
        sha: "82b00abc740160e1b9980e6cc79c117345fa34af058c80e6c0a69aa8ddccde75",
        libs: &[
            "libggml.1.dylib",
            "libllama.1.dylib",
            "libllama-server-impl.dylib",
            "libllama-common.1.dylib",
            "libmtmd.1.dylib",
        ],
        pattern: r"^lib(ggml(-[a-z0-9-]+)?|llama(-common|-server-impl)?|mtmd)(\.[0-9]+)*\.dylib$",
    },
    Pin {
        target: "x86_64-unknown-linux-gnu",
        os: "linux",
        arch: "x64",
        file: "llama-b12359-bin-ubuntu-x64.tar.gz",
        sha: "0bc1f091e8916102b6d8f2cf944233a620e90a0f856c72d0ce41150c65c2e72e",
        libs: &[
            "libggml.so.1",
            "libllama.so.1",
            "libllama-server-impl.so",
            "libllama-common.so.1",
            "libmtmd.so.1",
        ],
        pattern: r"^lib(ggml(-[a-z0-9-]+)?|llama(-common|-server-impl)?|mtmd)\.so(\.[0-9]+)*$",
    },
];
const NOTICES: [(&str, &str); 3] = [
    ("LICENSE", "e7dca554bcb802f98408383a864404e3aa4eacca"),
    (
        "LICENSE-jsonhpp",
        "b5a10275c1cdff6d2d1b4d84f51922d42499dec5",
    ),
    (
        "LICENSE-httplib",
        "3e5ed359a2bb16f52c383745c25f14bb7a81c9e4",
    ),
];

impl Pin {
    pub fn zip(&self) -> bool {
        self.os == "windows"
    }
    pub fn server(&self) -> &'static str {
        if self.zip() {
            "llama-server.exe"
        } else {
            "llama-server"
        }
    }
    pub fn prefix(&self) -> String {
        if self.zip() {
            String::new()
        } else {
            format!("llama-{REV}/")
        }
    }
}

pub fn create(path: &Path, data: &[u8], executable: bool) -> Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(if executable {
            0o755
        } else {
            0o644
        }))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    Ok(())
}

pub fn json_bytes(value: &serde_json::Value) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn resolve<'a>(
    files: &'a BTreeMap<String, Member>,
    mut name: &'a str,
    lib: &Regex,
) -> Result<&'a [u8]> {
    // At most eight visited nodes, including the regular file. A cycle
    // cannot resolve within this bound. No target is used as a disk path.
    for _ in 0..8 {
        let m = files.get(name).context("Missing alias target")?;
        match &m.kind {
            Kind::Regular => return Ok(&m.data),
            Kind::Symlink(to) if lib.is_match(to) => name = to,
            _ => anyhow::bail!("Invalid runtime alias"),
        }
    }
    anyhow::bail!("Runtime alias chain too long or cyclic")
}

fn add_notices(files: &mut BTreeMap<String, Member>) -> Result<()> {
    for (name, expected) in NOTICES {
        let path = crate::repo()
            .join("acceptance")
            .join(format!("llama-{REV}-{name}"));
        let notice = fs::read_to_string(path)?.replace("\r\n", "\n");
        let mut sha = Sha1::new();
        sha.update(format!("blob {}\0", notice.len()));
        sha.update(notice.as_bytes());
        ensure!(
            format!("{:x}", sha.finalize()) == expected,
            "Pinned notice mismatch"
        );
        if let Some(existing) = files.get(name) {
            ensure!(
                std::str::from_utf8(&existing.data)?.replace("\r\n", "\n") == notice,
                "Conflicting notice"
            );
        } else {
            files.insert(
                name.into(),
                Member {
                    path: name.into(),
                    kind: Kind::Regular,
                    data: notice.into_bytes(),
                },
            );
        }
    }
    Ok(())
}

pub fn stage(pin: &Pin, input: &Path, dest: &Path) -> Result<String> {
    let bytes = archive::pinned(input, pin.sha)?;
    stage_checked(pin, &bytes, dest)
}

fn stage_checked(pin: &Pin, bytes: &[u8], dest: &Path) -> Result<String> {
    let mut files = BTreeMap::new();
    let lib = Regex::new(pin.pattern)?;
    let prefix = pin.prefix();
    archive::visit(bytes, pin.zip(), |member| {
        let name = member.path.rsplit('/').next().unwrap();
        let library = lib.is_match(name);
        if library
            || name == pin.server()
            || name == "LICENSE-LLVM-OpenMP"
            || NOTICES.iter().any(|(n, _)| *n == name)
        {
            ensure!(
                name.len() <= 128 && member.path == format!("{prefix}{name}"),
                "Unexpected selected path"
            );
            ensure!(
                member.kind == Kind::Regular
                    || (!pin.zip() && library && matches!(member.kind, Kind::Symlink(_))),
                "Invalid selected member"
            );
            files.insert(name.to_owned(), member);
        }
        Ok(())
    })?;
    ensure!(
        files.contains_key(pin.server()) && pin.libs.iter().all(|n| files.contains_key(*n)),
        "Incomplete runtime"
    );
    add_notices(&mut files)?;
    let mut budget = archive::EXPANDED;
    let mut inventory = BTreeMap::new();
    for name in files.keys() {
        let data = resolve(&files, name, &lib)?;
        budget = budget
            .checked_sub(data.len() as u64)
            .context("Alias expansion limit")?;
        inventory.insert(name, archive::hash(data));
    }
    fs::create_dir(dest)?;
    for (name, hash) in &inventory {
        let path = dest.join(name);
        create(
            &path,
            resolve(&files, name, &lib)?,
            name.as_str() == pin.server(),
        )?;
        ensure!(archive::file_hash(&path)? == *hash, "Staged file mismatch");
    }
    let deps: Vec<_> = files
        .keys()
        .filter(|n| !n.starts_with("LICENSE") && n.as_str() != pin.server())
        .collect();
    let report = json_bytes(
        &json!({"schema":1,"revision":REV,"os":pin.os,"architecture":pin.arch,
        "backend":"cpu","executable":pin.server(),"archive":pin.file,"archive_sha256":pin.sha,
        "native_dependencies":deps,"files":inventory}),
    )?;
    ensure!(report.len() <= 1024 * 1024, "Oversized manifest");
    create(&dest.join("runtime-manifest.json"), &report, false)?;
    Ok(archive::hash(&report))
}

#[cfg(test)]
#[path = "fixtures.rs"]
mod fixtures;
