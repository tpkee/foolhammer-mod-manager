use super::{PACK_EXT, io_error, pack_file};
use crate::{mods::pack::ModPack, supported_games::SupportedGames, utils::AppError};
use std::{
    collections::HashSet,
    fmt::Display,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::Path,
};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

const MANIFEST: &str = "manifest.json";
const PACKS_DIR: &str = "packs/";
const MANIFEST_LIMIT: u64 = 16 * 1024 * 1024;

fn zip_error(what: impl Display) -> impl FnOnce(zip::result::ZipError) -> AppError {
    move |e| AppError::internal(format!("{what}: {e}"))
}

fn open(path: &Path) -> Result<ZipArchive<File>, AppError> {
    let file = File::open(path).map_err(io_error(format!("Could not read {}", path.display())))?;
    ZipArchive::new(file).map_err(|_| AppError::invalid("This .zip file is damaged."))
}

/// Rejects names that could escape the mods folder.
fn plain_pack_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains(['/', '\\', ':', '\0'])
        && Path::new(name).components().count() == 1
}

pub(super) fn is_zip(path: &Path) -> Result<bool, AppError> {
    let mut file =
        File::open(path).map_err(io_error(format!("Could not read {}", path.display())))?;
    let mut magic = [0u8; 4];
    Ok(file.read_exact(&mut magic).is_ok() && magic == *b"PK\x03\x04")
}

pub(super) fn read(path: &Path) -> Result<(String, HashSet<String>), AppError> {
    let mut archive = open(path)?;
    let bundled = archive
        .file_names()
        .filter_map(Result::ok)
        .filter_map(|name| {
            let name = name.strip_prefix(PACKS_DIR)?.strip_suffix(PACK_EXT)?;
            plain_pack_name(name).then(|| name.to_owned())
        })
        .collect();
    let mut manifest = String::new();
    archive
        .by_name(MANIFEST)
        .map_err(|_| {
            AppError::invalid(
                "This .zip isn't a Foolhammer profile or group: it has no manifest.json.",
            )
        })?
        .take(MANIFEST_LIMIT)
        .read_to_string(&mut manifest)
        .map_err(|_| AppError::invalid("This .zip's manifest.json can't be read."))?;
    Ok((manifest, bundled))
}

pub(super) fn write(path: &Path, manifest: &str, packs: &[ModPack]) -> Result<(), AppError> {
    let written = write_entries(path, manifest, packs);
    if written.is_err() {
        let _ = fs::remove_file(path);
    }
    written
}

fn write_entries(path: &Path, manifest: &str, packs: &[ModPack]) -> Result<(), AppError> {
    let failed = || format!("Could not write {}", path.display());
    let file = File::create(path).map_err(io_error(failed()))?;
    let mut zip = ZipWriter::new(file);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    zip.start_file(MANIFEST, deflated)
        .map_err(zip_error(failed()))?;
    zip.write_all(manifest.as_bytes())
        .map_err(io_error(failed()))?;

    for pack in packs {
        let cannot_read = || format!("Could not read {}", pack.path.display());
        let mut source = File::open(&pack.path).map_err(io_error(cannot_read()))?;
        let len = source.metadata().map_err(io_error(cannot_read()))?.len();
        zip.start_file(
            format!("{PACKS_DIR}{}", pack_file(&pack.name)),
            deflated.large_file(len >= u64::from(u32::MAX)),
        )
        .map_err(zip_error(failed()))?;
        io::copy(&mut source, &mut zip).map_err(io_error(cannot_read()))?;
    }
    zip.finish().map_err(zip_error(failed()))?;
    Ok(())
}

pub(super) fn extract(
    path: &Path,
    names: &[&String],
    mods_path: &Path,
    game: SupportedGames,
) -> Result<Vec<ModPack>, AppError> {
    let mut archive = open(path)?;
    let mut written = vec![];
    for name in names {
        let dest = mods_path.join(pack_file(name));
        let mut out = match OpenOptions::new().write(true).create_new(true).open(&dest) {
            Ok(out) => out,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(io_error(format!("Could not write {}", dest.display()))(e)),
        };
        let copied = archive
            .by_name(&format!("{PACKS_DIR}{}", pack_file(name)))
            .map_err(|e| io::Error::other(e.to_string()))
            .and_then(|mut entry| io::copy(&mut entry, &mut out));
        drop(out);
        if let Err(e) = copied {
            let _ = fs::remove_file(&dest);
            return Err(io_error(format!("Could not install {}", pack_file(name)))(
                e,
            ));
        }
        written.extend(ModPack::new(game, &dest, None, false));
    }
    Ok(written)
}
