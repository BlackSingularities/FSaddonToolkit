//! Instalacja dodatków z archiwów i folderów do biblioteki.
//!
//! ZIP rozpakowujemy sami. RAR i 7z – przez 7-Zip, gdy jest zainstalowany, a w przeciwnym
//! razie przez `tar.exe` wbudowany w Windows 11 (libarchive czyta oba formaty).
//! Rozpakowanie idzie do folderu tymczasowego w tej samej bibliotece, więc przeniesienie
//! gotowych pakietów na miejsce to tylko zmiana nazwy.

use crate::package;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const NO_WINDOW: u32 = 0x0800_0000;

fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    cmd.creation_flags(NO_WINDOW);
    cmd
}

fn seven_zip() -> Option<PathBuf> {
    ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
        .iter()
        .filter_map(std::env::var_os)
        .map(|p| PathBuf::from(p).join("7-Zip").join("7z.exe"))
        .find(|p| p.is_file())
}

fn extract_zip(archive: &Path, dest: &Path, progress: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let file = std::fs::File::open(archive).map_err(|e| tr!("Otwarcie archiwum: {e}", "Opening the archive: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| tr!("Uszkodzone archiwum ZIP: {e}", "Damaged ZIP archive: {e}"))?;
    let total = zip.len() as u64;
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| tr!("Archiwum ZIP: {e}", "ZIP archive: {e}"))?;
        // `enclosed_name` odrzuca ścieżki wychodzące poza folder docelowy („../”).
        let Some(rel) = f.enclosed_name() else { continue };
        let out = dest.join(&rel);
        if f.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut w = std::fs::File::create(&out).map_err(|e| tr!("Zapis {}: {e}", "Writing {}: {e}", out.display()))?;
        std::io::copy(&mut f, &mut w).map_err(|e| tr!("Rozpakowanie {}: {e}", "Extracting {}: {e}", rel.display()))?;
        if i % 50 == 0 {
            progress(i as u64, total);
        }
    }
    progress(total, total);
    Ok(())
}

fn extract_external(archive: &Path, dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    let output = if let Some(sz) = seven_zip() {
        hidden(Command::new(sz).arg("x").arg("-y").arg(format!("-o{}", dest.display())).arg(archive)).output()
    } else {
        hidden(Command::new("tar.exe").arg("-xf").arg(archive).arg("-C").arg(dest)).output()
    }
    .map_err(|e| tr!("Nie udało się uruchomić rozpakowywania: {e}", "Could not start extraction: {e}"))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        return Err(tr!(
            "Nie udało się rozpakować {} – zainstaluj 7-Zip (7-zip.org) albo rozpakuj ręcznie. {}",
            "Could not extract {} – install 7-Zip (7-zip.org) or extract it manually. {}",
            archive.file_name().unwrap_or_default().to_string_lossy(),
            err.lines().last().unwrap_or("")
        ));
    }
    Ok(())
}

pub fn is_archive(path: &Path) -> bool {
    let l = path.to_string_lossy().to_lowercase();
    l.ends_with(".zip") || l.ends_with(".rar") || l.ends_with(".7z")
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Installed {
    pub folder: String,
    pub path: String,
    pub replaced: bool,
}

/// Pakiet, który już jest na dysku (z ostatniego skanu).
#[derive(Debug, Clone)]
pub struct Present {
    /// Nazwa folderu małymi literami.
    pub key: String,
    pub path: PathBuf,
    pub enabled: bool,
}

/// Dokąd instalujemy i co już jest zainstalowane.
pub struct Plan {
    /// Folder na nowe pakiety: biblioteka albo jej podfolder.
    pub dir: PathBuf,
    pub replace: bool,
    /// Symulator działa – nowe pakiety można dołożyć, istniejących nie podmieniamy.
    pub locked: bool,
    pub present: Vec<Present>,
}

/// Podfolder biblioteki podany przez użytkownika („Hiszpania\\Galicja”); nie może z niej wychodzić.
pub fn subfolder(library: &Path, sub: &str) -> Result<PathBuf, String> {
    let sub = sub.trim().trim_matches(['\\', '/']);
    let rel = Path::new(sub);
    let plain = rel.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if !plain || sub.contains([':', '*', '?', '"', '<', '>', '|']) || rel.components().count() >= crate::engine::LIBRARY_DEPTH {
        return Err(tr!("Nieprawidłowa nazwa podfolderu: {sub}", "Invalid subfolder name: {sub}"));
    }
    // Podfolder wewnątrz pakietu byłby niewidoczny.
    if rel.ancestors().filter(|a| !a.as_os_str().is_empty()).any(|a| package::is_package(&library.join(a))) {
        return Err(tr!("„{sub}” jest pakietem, a nie podfolderem", "“{sub}” is a package, not a subfolder"));
    }
    Ok(library.join(rel))
}

/// Miejsce pakietu: tam, gdzie już leży, a nowy – w wybranym folderze. `true` = podmiana.
fn destination(folder: &str, plan: &Plan) -> Result<(PathBuf, bool), String> {
    let dest = plan.dir.join(folder);
    let key = folder.to_lowercase();
    let copies: Vec<&Present> = plan.present.iter().filter(|p| p.key == key && p.path.is_dir()).collect();
    let at = if dest.exists() {
        dest
    } else if let Some(p) = copies.iter().find(|p| p.enabled).or(copies.first().filter(|_| copies.len() == 1)) {
        p.path.clone()
    } else if !copies.is_empty() {
        let list = copies.iter().map(|p| p.path.to_string_lossy()).collect::<Vec<_>>().join(", ");
        return Err(tr!("„{folder}” jest w kilku miejscach ({list}) – usuń zbędne kopie albo wybierz podfolder z tą do podmiany", "“{folder}” is in several places ({list}) – delete the extra copies or pick the subfolder with the one to replace"));
    } else {
        return Ok((dest, false));
    };
    if !plan.replace {
        return Err(tr!("„{folder}” jest już zainstalowany: {} – pominięto (włącz zastępowanie, żeby zaktualizować)", "“{folder}” is already installed: {} – skipped (turn on replacing to update it)", at.display()));
    }
    if crate::links::is_link(&at) {
        return Err(tr!("„{folder}” w bibliotece jest łączem – pominięto", "“{folder}” in the library is a link – skipped"));
    }
    if plan.locked {
        return Err(tr!("„{folder}”: zamknij symulator, żeby podmienić zainstalowaną wersję", "“{folder}”: close the simulator to replace the installed version"));
    }
    Ok((at, true))
}

/// Wstawia pakiet w miejsce `dest`. Stara wersja znika dopiero, gdy nowa stoi na miejscu; łącze w Community
/// wskazuje ścieżkę, więc działa dalej, a wyłączony pakiet zostaje wyłączony.
fn swap(from: &Path, dest: &Path) -> Result<(), String> {
    let folder = dest.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let parent = dest.parent().unwrap_or(dest);
    std::fs::create_dir_all(parent).map_err(|e| tr!("Nie można utworzyć {}: {e}", "Cannot create {}: {e}", parent.display()))?;
    // Inny dysk niż folder tymczasowy – najpierw kopia obok celu.
    let near = parent.join(format!(".fsat-tmp-{}", crate::store::new_id()));
    let from = if crate::links::same_volume(from, dest) {
        from
    } else {
        if let Err(e) = crate::engine::copy_dir(from, &near, &mut |_, _| {}) {
            let _ = std::fs::remove_dir_all(&near);
            return Err(e);
        }
        &near
    };
    let old = parent.join(format!("{OLD}{folder}"));
    let had = dest.exists();
    if had {
        if old.exists() {
            crate::engine::remove_real_dir(&old)?;
        }
        std::fs::rename(dest, &old).map_err(|e| {
            let _ = std::fs::remove_dir_all(&near);
            tr!("Stara wersja „{folder}” jest w użyciu: {e}", "The old version of “{folder}” is in use: {e}")
        })?;
    }
    if let Err(e) = std::fs::rename(from, dest) {
        if had {
            let _ = std::fs::rename(&old, dest);
        }
        let _ = std::fs::remove_dir_all(&near);
        return Err(tr!("Przeniesienie „{folder}”: {e}", "Moving “{folder}”: {e}"));
    }
    if had {
        // W koszu ma być widoczna pod własną nazwą.
        let bin = parent.join(format!(".fsat-bin-{}", crate::store::new_id())).join(&folder);
        let shown = std::fs::create_dir_all(bin.parent().unwrap_or(parent)).and_then(|_| std::fs::rename(&old, &bin)).is_ok();
        let gone = trash::delete(if shown { &bin } else { &old });
        if shown {
            // Pusty folder pomocniczy; gdy kosz odmówił, stara wersja w nim zostaje.
            let _ = std::fs::remove_dir(bin.parent().unwrap_or(parent));
        }
        gone.map_err(|e| tr!("Zaktualizowano „{folder}”, ale stara wersja nie trafiła do kosza i leży w {}: {e}", "“{folder}” was updated, but the old version could not go to the Recycle Bin and is in {}: {e}", if shown { bin.display() } else { old.display() }))?;
    }
    Ok(())
}

const OLD: &str = ".fsat-old-";

/// Resztki po przerwanej instalacji: folder tymczasowy znika, odłożona stara wersja wraca, gdy nie ma nowej.
/// `.fsat-bin-*` (kosz odmówił) zostaje – to jedyna kopia starej wersji.
pub fn clean_leftovers(root: &Path) {
    let mut it = walkdir::WalkDir::new(root).max_depth(crate::engine::LIBRARY_DEPTH).into_iter();
    while let Some(e) = it.next() {
        let Ok(e) = e else { continue };
        if e.depth() == 0 || !e.file_type().is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy();
        if name.starts_with(".fsat-tmp-") {
            let _ = std::fs::remove_dir_all(e.path());
        } else if let Some(folder) = name.strip_prefix(OLD) {
            let dest = e.path().with_file_name(folder);
            if dest.exists() {
                let _ = std::fs::remove_dir_all(e.path());
            } else {
                let _ = std::fs::rename(e.path(), dest);
            }
        } else if !package::is_staging(&name) && !package::is_package(e.path()) {
            continue;
        }
        it.skip_current_dir();
    }
}

/// Przenosi znalezione pakiety z `staging` na miejsce.
fn place(staging: &Path, plan: &Plan, errors: &mut Vec<String>) -> Vec<Installed> {
    let mut out = vec![];
    for p in package::find_packages(staging, 5) {
        let folder = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let done = destination(&folder, plan).map(|(dest, replaced)| {
            let res = swap(&p, &dest);
            // Nowa wersja stoi, a zawiódł tylko kosz – to nadal udana instalacja.
            if let Err(e) = res {
                errors.push(e);
                if p.exists() || !package::is_package(&dest) {
                    return None;
                }
            }
            Some(Installed { folder, path: dest.to_string_lossy().into_owned(), replaced })
        });
        match done {
            Ok(i) => out.extend(i),
            Err(e) => errors.push(e),
        }
    }
    out
}

pub fn install_archive(archive: &Path, library: &Path, plan: &Plan, errors: &mut Vec<String>, progress: &mut dyn FnMut(u64, u64)) -> Vec<Installed> {
    let staging = library.join(format!(".fsat-tmp-{}", crate::store::new_id()));
    let res = if archive.to_string_lossy().to_lowercase().ends_with(".zip") {
        extract_zip(archive, &staging, progress)
    } else {
        extract_external(archive, &staging)
    };
    let out = match res {
        Ok(()) => {
            let placed = place(&staging, plan, errors);
            if placed.is_empty() && errors.is_empty() {
                errors.push(tr!("W archiwum {} nie ma pakietu MSFS (brak manifest.json)", "The archive {} contains no MSFS package (no manifest.json)", archive.file_name().unwrap_or_default().to_string_lossy()));
            }
            placed
        }
        Err(e) => {
            errors.push(e);
            vec![]
        }
    };
    let _ = std::fs::remove_dir_all(&staging);
    out
}

/// Kopiuje pakiety z folderu (np. przeciągniętego z Pobranych) do biblioteki.
pub fn install_folder(dir: &Path, library: &Path, plan: &Plan, errors: &mut Vec<String>, progress: &mut dyn FnMut(u64, u64)) -> Vec<Installed> {
    let found = package::find_packages(dir, 5);
    if found.is_empty() {
        errors.push(tr!("W folderze {} nie ma pakietu MSFS (brak manifest.json)", "The folder {} contains no MSFS package (no manifest.json)", dir.display()));
        return vec![];
    }
    let staging = library.join(format!(".fsat-tmp-{}", crate::store::new_id()));
    for p in &found {
        let folder = p.file_name().unwrap_or_default();
        if let Err(e) = crate::engine::copy_dir(p, &staging.join(folder), progress) {
            errors.push(e);
        }
    }
    let out = place(&staging, plan, errors);
    let _ = std::fs::remove_dir_all(&staging);
    out
}

/// Pakiety schowane w dodatkowym folderze w Community wyciąga o poziom wyżej.
pub fn flatten(wrapper: &Path, community: &Path) -> Result<usize, String> {
    let found = package::find_packages(wrapper, 4);
    let mut moved = 0;
    for p in found {
        let folder = p.file_name().unwrap_or_default();
        let dest = community.join(folder);
        if dest.exists() {
            return Err(tr!("W Community jest już „{}”", "Community already contains “{}”", folder.to_string_lossy()));
        }
        std::fs::rename(&p, &dest).map_err(|e| tr!("Przeniesienie: {e}", "Moving: {e}"))?;
        moved += 1;
    }
    // Pusty (lub prawie pusty) folder po paczce trafia do kosza.
    let _ = trash::delete(wrapper);
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn installs_zip_with_wrapper_folder() {
        let dir = tempfile::tempdir().unwrap();
        let zip_path = dir.path().join("addon.zip");
        {
            let f = std::fs::File::create(&zip_path).unwrap();
            let mut z = zip::ZipWriter::new(f);
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("Addon v1.0/vendor-airport-epkk/manifest.json", o).unwrap();
            z.write_all(br#"{"title":"EPKK","content_type":"SCENERY"}"#).unwrap();
            z.start_file("Addon v1.0/vendor-airport-epkk/layout.json", o).unwrap();
            z.write_all(br#"{"content":[]}"#).unwrap();
            z.start_file("Addon v1.0/readme.txt", o).unwrap();
            z.write_all(b"czytaj").unwrap();
            z.finish().unwrap();
        }
        let lib = dir.path().join("lib");
        std::fs::create_dir_all(&lib).unwrap();
        let mut errors = vec![];
        let plan = Plan { dir: lib.clone(), replace: false, locked: false, present: vec![] };
        let got = install_archive(&zip_path, &lib, &plan, &mut errors, &mut |_, _| {});
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(got.len(), 1);
        assert!(lib.join("vendor-airport-epkk").join("manifest.json").exists());
        assert_eq!(std::fs::read_dir(&lib).unwrap().count(), 1, "folder tymczasowy usunięty");
        let again = install_archive(&zip_path, &lib, &plan, &mut errors, &mut |_, _| {});
        assert!(again.is_empty());
        assert_eq!(errors.len(), 1);
    }

    fn put(dir: &Path, version: &str) {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("manifest.json"), format!(r#"{{"title":"X","package_version":"{version}"}}"#)).unwrap();
        std::fs::write(dir.join(format!("{version}.bgl")), "x").unwrap();
    }

    /// Aktualizacja w podfolderze regionalnym: łącze i stan zostają, nie powstaje druga kopia.
    #[test]
    fn updates_in_place_and_keeps_state() {
        let dir = tempfile::tempdir().unwrap();
        let (lib, community, fresh) = (dir.path().join("lib"), dir.path().join("Community"), dir.path().join("new"));
        std::fs::create_dir_all(&community).unwrap();
        let (on, off) = (lib.join("Spain").join("Pkg-On"), lib.join("Alps").join("West").join("pkg-off"));
        put(&on, "1.0.0");
        put(&off, "1.0.0");
        let link = community.join("Pkg-On");
        crate::links::create(&link, &on, crate::links::Mode::Junction).unwrap();
        for p in ["pkg-on", "pkg-off", "pkg-new"] {
            put(&fresh.join(p), "1.0.1");
        }
        let present = vec![Present { key: "pkg-on".into(), path: on.clone(), enabled: true }, Present { key: "pkg-off".into(), path: off.clone(), enabled: false }];
        let mut plan = Plan { dir: subfolder(&lib, "Norway").unwrap(), replace: true, locked: true, present };
        let mut errors = vec![];
        // Działający symulator: tylko nowy pakiet, zainstalowane bez zmian.
        let got = install_folder(&fresh, &lib, &plan, &mut errors, &mut |_, _| {});
        assert_eq!((got.len(), errors.len()), (1, 2), "{errors:?}");
        assert!(lib.join("Norway").join("pkg-new").join("1.0.1.bgl").exists() && on.join("1.0.0.bgl").exists());

        plan.locked = false;
        errors.clear();
        let got = install_folder(&fresh, &lib, &plan, &mut errors, &mut |_, _| {});
        assert!(errors.is_empty(), "{errors:?}");
        assert!(got.len() == 3 && got.iter().all(|i| i.replaced));
        for p in [&on, &off] {
            assert!(p.join("1.0.1.bgl").exists() && !p.join("1.0.0.bgl").exists());
        }
        assert!(crate::links::is_link(&link) && link.join("1.0.1.bgl").exists(), "łącze działa dalej");
        assert!(!community.join("pkg-off").exists(), "wyłączony zostaje wyłączony");
        assert_eq!(package::find_packages(&lib, 6).len(), 3, "bez drugich kopii");
        for d in [&lib, &lib.join("Spain"), &lib.join("Norway")] {
            assert!(std::fs::read_dir(d).unwrap().flatten().all(|e| !package::is_staging(&e.file_name().to_string_lossy())));
        }

        // Dwie wyłączone kopie: nie zgadujemy, którą podmienić.
        put(&lib.join("Copy").join("pkg-off"), "0.1.0");
        plan.present.push(Present { key: "pkg-off".into(), path: lib.join("Copy").join("pkg-off"), enabled: false });
        assert!(destination("pkg-off", &plan).is_err());
        plan.dir = lib.join("Copy");
        assert_eq!(destination("pkg-off", &plan).unwrap(), (lib.join("Copy").join("pkg-off"), true));
    }

    #[test]
    fn interrupted_update_is_restored() {
        let dir = tempfile::tempdir().unwrap();
        let spain = dir.path().join("Spain");
        put(&spain.join(".fsat-old-pkg"), "1.0.0");
        put(&spain.join(".fsat-tmp-1").join("pkg"), "1.0.1");
        put(&spain.join(".ltm-new-x"), "1.0.0");
        assert!(package::find_packages(dir.path(), 6).is_empty(), "foldery robocze to nie pakiety");
        clean_leftovers(dir.path());
        assert!(spain.join("pkg").join("1.0.0.bgl").exists() && !spain.join(".fsat-tmp-1").exists());
        assert!(spain.join(".ltm-new-x").exists(), "cudzych nie ruszamy");
    }

    #[test]
    fn subfolder_stays_inside_the_library() {
        let dir = tempfile::tempdir().unwrap();
        put(&dir.path().join("pkg"), "1.0.0");
        assert_eq!(subfolder(dir.path(), "").unwrap(), dir.path().join(""));
        assert_eq!(subfolder(dir.path(), "Spain/Galicia\\").unwrap(), dir.path().join("Spain").join("Galicia"));
        for bad in ["..", "a\\..\\..\\b", "C:\\x", "a:b", "pkg\\in", "1/2/3/4/5/6"] {
            assert!(subfolder(dir.path(), bad).is_err(), "{bad}");
        }
    }
}
