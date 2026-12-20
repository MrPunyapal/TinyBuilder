use crate::{archive, runtime::*};
use anyhow::Result;
use flate2::{write::GzEncoder, Compression};
use std::{
    fs,
    io::{Cursor, Write},
};
use zip::{write::SimpleFileOptions, ZipWriter};

fn fixture(pin: &Pin, extra: &str, link: Option<&str>) -> Result<Vec<u8>> {
    let mut names = vec![pin.server(), "llama-cli"];
    names.extend(pin.libs);
    if !extra.is_empty() {
        names.push(extra);
    }
    if pin.zip() {
        let mut z = ZipWriter::new(Cursor::new(Vec::new()));
        for name in names {
            if name == pin.libs[0] && link.is_some() {
                z.add_symlink(name, link.unwrap_or_default(), SimpleFileOptions::default())?;
            } else {
                z.start_file(name, SimpleFileOptions::default())?;
                z.write_all(b"synthetic")?;
            }
        }
        return Ok(z.finish()?.into_inner());
    }
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    names.push(if pin.os == "linux" {
        "libggml.so.1.0.0"
    } else {
        "libggml.1.0.0.dylib"
    });
    for name in names {
        let path = pin.prefix() + name;
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        if name == pin.libs[0] {
            if let Some(target) = link {
                header.set_entry_type(tar::EntryType::Symlink);
                header.set_size(0);
                tar.append_link(&mut header, path, target)?;
                continue;
            }
        }
        header.set_size(9);
        tar.append_data(&mut header, path, &b"synthetic"[..])?;
    }
    Ok(tar.into_inner()?.finish()?)
}

#[test]
fn all_pins_reject_synthetic_archives_but_fixture_staging_round_trips() -> Result<()> {
    for pin in &PINS {
        let tmp = tempfile::tempdir()?;
        let dest = tmp.path().join("stage");
        let input = tmp.path().join(pin.file);
        let real = match pin.os {
            "linux" => Some("libggml.so.1.0.0"),
            "macos" => Some("libggml.1.0.0.dylib"),
            _ => None,
        };
        let bytes = fixture(pin, "", real)?;
        fs::write(&input, &bytes)?;
        assert!(stage(pin, &input, &dest).is_err());
        assert!(!dest.exists());
        let synthetic = Pin {
            sha: Box::leak(archive::hash(&bytes).into_boxed_str()),
            file: "synthetic",
            ..*pin
        };
        let digest = stage(&synthetic, &input, &dest)?;
        let manifest = fs::read(dest.join("runtime-manifest.json"))?;
        assert_eq!(digest, archive::hash(&manifest));
        let value: serde_json::Value = serde_json::from_slice(&manifest)?;
        assert_eq!(value["archive_sha256"], synthetic.sha);
        assert_eq!(value["revision"], REV);
        let files = value["files"].as_object().unwrap();
        assert_eq!(files.len() + 1, dest.read_dir()?.count());
        assert!(files.contains_key("LICENSE-jsonhpp") && files.contains_key("LICENSE-httplib"));
        assert!(!files.contains_key("llama-cli"));
        for (name, sha) in files {
            let path = dest.join(name);
            assert!(path.symlink_metadata()?.is_file());
            assert_eq!(*sha, archive::file_hash(&path)?);
        }
        if let Some(real) = real {
            assert_eq!(files[real], files[pin.libs[0]]);
        }
        assert!(stage(&synthetic, &input, &dest).is_err());
    }
    Ok(())
}

#[test]
fn malformed_members_never_stage() -> Result<()> {
    for pin in &PINS {
        for (extra, link) in [
            ("LICENSE", None),
            ("nested/LICENSE", None),
            ("LLAMA-CLI", None),
            ("", Some("../escape")),
            ("", Some(pin.libs[0])),
            ("", Some(pin.server())),
            ("", Some("libggml.so.2")),
        ] {
            let tmp = tempfile::tempdir()?;
            let dest = tmp.path().join("stage");
            let data = fixture(pin, extra, link)?;
            assert!(
                super::stage_checked(pin, &data, &dest).is_err(),
                "{extra} {link:?}"
            );
            assert!(!dest.exists());
        }
    }
    Ok(())
}

#[test]
fn reject_hardlinks_and_long_chains() -> Result<()> {
    use super::*;
    let regex = Regex::new(PINS[2].pattern)?;
    let mut files = BTreeMap::new();
    for i in 0..=8 {
        let path = format!("libggml.so.{i}");
        files.insert(
            path.clone(),
            Member {
                path,
                kind: if i == 8 {
                    Kind::Regular
                } else {
                    Kind::Symlink(format!("libggml.so.{}", i + 1))
                },
                data: vec![],
            },
        );
    }
    assert!(resolve(&files, "libggml.so.0", &regex).is_err());
    resolve(&files, "libggml.so.1", &regex)?;
    files.get_mut("libggml.so.8").unwrap().kind = Kind::Hardlink("x".into());
    assert!(resolve(&files, "libggml.so.1", &regex).is_err());
    Ok(())
}
