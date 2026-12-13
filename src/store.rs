//! Bibliothèque de mods, profils, sauvegardes, lancement. Aucun fichier du jeu n'est modifié.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Profile {
    pub name: String,
    /// Noms des mods, le premier gagne.
    pub order: Vec<String>,
    pub disabled: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub game_dir: String,
    pub exe: String,
    pub current: usize,
    pub backup_saves: bool,
    pub profiles: Vec<Profile>,
    /// Fermer le launcher après le lancement du jeu.
    #[serde(default)]
    pub close_on_launch: bool,
    /// Liste compacte (lignes plus basses).
    #[serde(default)]
    pub compact: bool,
    /// Sauvegardes récentes gardées (en plus d'une par jour sur la dernière semaine).
    #[serde(default = "default_keep")]
    pub keep_backups: u32,
    /// Chercher une nouvelle release GitHub au lancement.
    #[serde(default = "yes")]
    pub check_updates: bool,
    /// Version que l'utilisateur a choisi d'ignorer ("v1.1.0").
    #[serde(default)]
    pub skip_update: String,
}
fn default_keep() -> u32 {
    5
}
fn yes() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Config {
            game_dir: detect_game_dir()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            exe: "AgeOfCalamityRecomp.exe".into(),
            current: 0,
            backup_saves: true,
            close_on_launch: false,
            compact: false,
            keep_backups: default_keep(),
            check_updates: true,
            skip_update: String::new(),
            profiles: vec![Profile {
                name: "Default".into(),
                ..Default::default()
            }],
        }
    }
}

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("ACRModLauncher")
}
pub fn library_dir() -> PathBuf {
    data_dir().join("mods")
}
fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

/// Dossier du jeu : celui de l'exe du loader s'il est posé à côté de la Recomp, sinon l'emplacement standard.
pub fn detect_game_dir() -> Option<PathBuf> {
    if let Some(here) = exe_game_dir() {
        return Some(here);
    }
    let local = std::env::var_os("LOCALAPPDATA")?;
    let p = PathBuf::from(local)
        .join("AgeOfCalamityRecomp")
        .join("dist")
        .join("AgeOfCalamityRecomp");
    p.is_dir().then_some(p)
}

/// Le dossier de l'exe du loader, s'il contient AgeOfCalamityRecomp.exe.
pub fn exe_game_dir() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    dir.join("AgeOfCalamityRecomp.exe").is_file().then_some(dir)
}

impl Config {
    pub fn load() -> Result<Config, String> {
        let mut c: Config = match fs::read(config_path()) {
            Ok(b) => serde_json::from_slice(&b).map_err(|e| format!("Invalid config.json: {e}"))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(e.to_string()),
        };
        if c.profiles.is_empty() {
            c.profiles.push(Profile {
                name: "Default".into(),
                ..Default::default()
            });
        }
        if c.current >= c.profiles.len() {
            c.current = 0;
        }
        // Exe posé dans un dossier de la Recomp : ce dossier devient le jeu si le réglage actuel ne mène à rien.
        if !Path::new(&c.game_dir).join(&c.exe).is_file() {
            if let Some(d) = detect_game_dir() {
                c.game_dir = d.to_string_lossy().into_owned();
            }
        }
        Ok(c)
    }
    pub fn save(&self) -> Result<(), String> {
        fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
        let temp = data_dir().join(format!("config-{}.tmp", std::process::id()));
        fs::write(
            &temp,
            serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        fs::rename(temp, config_path()).map_err(|e| e.to_string())
    }
    pub fn profile(&mut self) -> &mut Profile {
        let i = self.current;
        &mut self.profiles[i]
    }
    /// Exes lançables du dossier du jeu.
    pub fn exes(&self) -> Vec<String> {
        let mut v = vec![];
        if let Ok(rd) = fs::read_dir(&self.game_dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if !n.eq_ignore_ascii_case("AgeOfCalamityRecomp-loader.exe") && n.to_lowercase().ends_with(".exe") && n.starts_with("AgeOfCalamityRecomp") {
                    v.push(n);
                }
            }
        }
        v.sort();
        v
    }
    /// Aligne tous les profils sur la bibliothèque (ajoute les nouveaux mods en bas, retire les disparus).
    pub fn sync(&mut self, library: &[String]) {
        for p in &mut self.profiles {
            p.order.retain(|m| library.contains(m));
            p.disabled.retain(|m| library.contains(m));
            let mut seen = std::collections::HashSet::new();
            p.order.retain(|n| seen.insert(n.clone()));
            for m in library {
                if !p.order.contains(m) {
                    p.order.push(m.clone());
                    if !p.disabled.contains(m) {
                        p.disabled.push(m.clone())
                    }
                }
            }
        }
    }
}

pub fn list_library() -> Result<Vec<String>, String> {
    let mut v = vec![];
    fs::create_dir_all(library_dir()).map_err(|e| e.to_string())?;
    for item in fs::read_dir(library_dir()).map_err(|e| e.to_string())? {
        let e = item.map_err(|e| e.to_string())?;
        if e.path().is_dir() {
            v.push(e.file_name().to_string_lossy().into_owned());
        }
    }
    v.sort_by_key(|s| s.to_lowercase());
    Ok(v)
}

const MARKS: [&str; 6] = [
    "romfs",
    "exefs",
    "cheats",
    "atmosphere",
    "romfslite",
    "contents",
];

fn is_mod_root(p: &Path) -> bool {
    MARKS.iter().any(|m| p.join(m).is_dir()) || p.join(crate::scan::TITLE).is_dir()
}

/// Descend d'un niveau tant que le dossier ne contient qu'un sous-dossier et aucune marque de mod.
fn find_root(mut p: PathBuf) -> PathBuf {
    for _ in 0..4 {
        if is_mod_root(&p) {
            return p;
        }
        let subs: Vec<_> = fs::read_dir(&p)
            .map(|r| {
                r.flatten()
                    .filter(|e| e.path().is_dir())
                    .map(|e| e.path())
                    .collect()
            })
            .unwrap_or_default();
        if subs.len() == 1 {
            p = subs[0].clone();
        } else {
            break;
        }
    }
    p
}

fn clean_name(s: &str) -> String {
    let n: String = s
        .chars()
        .map(|c| if "|\\/:*?\"<>".contains(c) { '_' } else { c })
        .collect();
    let n = n.trim().trim_end_matches('.').to_string();
    if n.is_empty() {
        "mod".into()
    } else {
        n
    }
}

fn free_name(base: &str) -> String {
    let lib = library_dir();
    if !lib.join(base).exists() {
        return base.to_string();
    }
    (2..)
        .map(|i| format!("{base}-{i}"))
        .find(|n| !lib.join(n).exists())
        .unwrap()
}

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    if crate::scan::linked(src) {
        return Err(std::io::Error::other("Linked folder skipped"));
    }
    fs::create_dir_all(dst)?;
    for e in fs::read_dir(src)? {
        let e = e?;
        if crate::scan::linked(&e.path()) {
            return Err(std::io::Error::other("Links are not supported"));
        }
        let t = dst.join(e.file_name());
        if e.path().is_dir() {
            copy_dir(&e.path(), &t)?;
        } else {
            fs::copy(e.path(), &t)?;
        }
    }
    Ok(())
}

fn extract_zip(zipf: &Path, dst: &Path) -> Result<(), String> {
    let f = fs::File::open(zipf).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    if z.len() > 100000 {
        return Err("Too many archive entries".into());
    }
    let mut budget = 16u64 << 30;
    for i in 0..z.len() {
        let mut ent = z.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = ent.enclosed_name() else {
            return Err("Invalid ZIP path".into());
        };
        if rel.components().any(|c| {
            !matches!(c, std::path::Component::Normal(_))
                || c.as_os_str().to_string_lossy().contains(':')
        }) {
            return Err("Invalid ZIP filename".into());
        }
        budget = budget
            .checked_sub(ent.size())
            .ok_or("Archive exceeds 16 GiB")?; // refuse les chemins qui sortent du dossier
        let out = dst.join(rel);
        if ent.is_dir() {
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(p) = out.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut o = fs::File::create_new(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut ent, &mut o).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Ajoute un mod (dossier ou .zip) à la bibliothèque. Renvoie son nom.
pub fn import(src: &Path) -> Result<String, String> {
    let stem = if src.is_dir() {
        src.file_name()
    } else {
        src.file_stem()
    }
    .ok_or("Missing name")?
    .to_string_lossy();
    fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    let src = src.canonicalize().map_err(|e| e.to_string())?;
    let home = data_dir().canonicalize().map_err(|e| e.to_string())?;
    if home.starts_with(&src) || src.starts_with(&home) {
        return Err("Choose a mod outside the launcher library.".into());
    }
    let tmp = home.join(format!("import-{}-{}", std::process::id(), stamp()));
    fs::create_dir(&tmp).map_err(|e| e.to_string())?;
    struct Stage(PathBuf);
    impl Drop for Stage {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _stage = Stage(tmp.clone());
    if src.is_dir() {
        copy_dir(&src, &tmp).map_err(|e| e.to_string())?;
    } else if src
        .extension()
        .map(|e| e.eq_ignore_ascii_case("zip"))
        .unwrap_or(false)
    {
        extract_zip(&src, &tmp)?;
    } else {
        return Err("Formats acceptés : dossier ou .zip".into());
    }
    let root = find_root(tmp.clone());
    if !is_mod_root(&root) {
        return Err("No mod root found. Look for romfs, exefs or cheats.".into());
    }
    let name = free_name(&clean_name(&stem));
    fs::create_dir_all(library_dir()).map_err(|e| e.to_string())?;
    let dest = library_dir().join(&name);
    fs::rename(root, dest).map_err(|e| e.to_string())?;
    Ok(name)
}
fn stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
}
pub fn archive(name: &str) -> Result<PathBuf, String> {
    if !list_library()?.iter().any(|n| n == name) {
        return Err("Missing mod".into());
    }
    let dir = data_dir().join("archive").join(stamp().to_string());
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join(name);
    fs::rename(library_dir().join(name), &target).map_err(|e| e.to_string())?;
    Ok(target)
}
#[cfg(test)]
pub fn kinds(name: &str) -> String {
    let p = library_dir().join(name);
    let mut v = vec![];
    if p.join("romfs").is_dir() || p.join("romfslite").is_dir() || p.join("atmosphere").is_dir() {
        v.push("files");
    }
    if p.join("exefs").is_dir() {
        v.push("code");
    }
    if p.join("cheats").is_dir() {
        v.push("cheats");
    }
    v.join(" · ")
}

/// Copie datée des sauvegardes, 10 gardées.
#[allow(dead_code)]
pub enum Backup {
    Created(PathBuf),
    /// Identique à la dernière copie : rien de nouveau.
    Unchanged,
    NoSave,
}

/// Dossiers `save-<secondes>` des copies, du plus ancien au plus récent.
fn backup_list(root: &Path) -> Result<Vec<(u64, PathBuf)>, String> {
    let mut all: Vec<_> = fs::read_dir(root)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && !crate::scan::linked(p))
        .filter_map(|p| {
            let n = p.file_name()?.to_str()?.strip_prefix("save-")?;
            if n.len() != 10 {
                return None;
            }
            Some((n.parse::<u64>().ok()?, p))
        })
        .collect();
    all.sort();
    Ok(all)
}

fn same_tree(a: &Path, b: &Path) -> bool {
    let names = |d: &Path| -> Option<Vec<std::ffi::OsString>> {
        let mut v: Vec<_> = fs::read_dir(d).ok()?.map(|e| e.ok().map(|e| e.file_name())).collect::<Option<_>>()?;
        v.sort();
        Some(v)
    };
    let (Some(x), Some(y)) = (names(a), names(b)) else { return false };
    x == y
        && x.iter().all(|n| {
            let (p, q) = (a.join(n), b.join(n));
            match (p.is_dir(), q.is_dir()) {
                (true, true) => same_tree(&p, &q),
                (false, false) => matches!((fs::read(&p), fs::read(&q)), (Ok(x), Ok(y)) if x == y),
                _ => false,
            }
        })
}

/// Copies à supprimer : on garde les `keep` plus récentes et la dernière de chacun des 7 derniers jours.
fn to_prune(times: &[u64], keep: u32, now: u64) -> Vec<u64> {
    let mut t = times.to_vec();
    t.sort_unstable_by(|a, b| b.cmp(a));
    let mut days = std::collections::HashSet::new();
    t.iter()
        .enumerate()
        .filter_map(|(i, &s)| {
            let new_day = days.insert(s / 86400);
            let recent = now.saturating_sub(s) < 7 * 86400;
            (!(i < keep.max(1) as usize || (new_day && recent))).then_some(s)
        })
        .collect()
}

/// Copie datée des sauvegardes, seulement si elles ont changé, puis rotation.
pub fn backup_saves(game_dir: &str, keep: u32) -> Result<Backup, String> {
    let save = Path::new(game_dir).join("profile").join("save");
    if !save.is_dir() {
        return Ok(Backup::NoSave);
    }
    let root = data_dir().join("backups");
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let existing = backup_list(&root)?;
    let result = if existing.last().is_some_and(|(_, p)| same_tree(&save, p)) {
        Backup::Unchanged
    } else {
        let dest = root.join(format!("save-{secs}"));
        if dest.exists() {
            return Err("Backup already exists for this second. Try again shortly.".into());
        }
        copy_dir(&save, &dest).map_err(|e| e.to_string())?;
        Backup::Created(dest)
    };
    let all = backup_list(&root)?;
    let times: Vec<u64> = all.iter().map(|x| x.0).collect();
    let drop = to_prune(&times, keep, secs);
    for (t, p) in &all {
        if drop.contains(t) {
            let _ = fs::remove_dir_all(p);
        }
    }
    Ok(result)
}

#[derive(Deserialize)]
struct Shop { name:String, items:String }

fn prepare(cfg:&Config, active:&[String]) -> Result<Shop,String> {
    use std::{io::Write,os::windows::process::CommandExt,process::Stdio};
    let python = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Missing LocalAppData")?)
        .join("Programs/Python/Python312/python.exe");
    let run=|mut cmd:Command|cmd.args(["-I","-X","utf8","-"]).arg(&cfg.game_dir).arg(library_dir()).args(active)
        .creation_flags(0x08000000).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    // Python 3.12 de l'utilisateur, sinon le lanceur py, sinon python du PATH (la Recomp en a besoin pour se construire).
    let mut tries=vec![];
    if python.is_file(){ tries.push(Command::new(python)) }
    let mut py=Command::new("py.exe"); py.arg("-3"); tries.push(py);
    tries.push(Command::new("python.exe"));
    let mut child=None; let mut last=String::new();
    for c in tries { match run(c) { Ok(ch)=>{child=Some(ch);break}, Err(e)=>last=e.to_string() } }
    let mut child=child.ok_or_else(||format!("Python 3 required: {last}"))?;
    child.stdin.take().unwrap().write_all(include_bytes!("../patch/prepare.py")).map_err(|e|e.to_string())?;
    let out=child.wait_with_output().map_err(|e|e.to_string())?;
    if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("Build failed").to_owned())}
    serde_json::from_slice(&out.stdout).map_err(|e|e.to_string())
}

pub fn launch(cfg: &Config) -> Result<(), String> {
    let exe = Path::new(&cfg.game_dir).join(&cfg.exe);
    if !cfg.exes().contains(&cfg.exe) || !exe.is_file() {
        return Err(format!("Jeu introuvable : {}", exe.display()));
    }
    let p = &cfg.profiles[cfg.current];
    let active:Vec<_>=p.order.iter().filter(|n|!p.disabled.contains(n)).cloned().collect();
    let mut order=p.order.clone();
    let mut cmd=if cfg.exe.eq_ignore_ascii_case("AgeOfCalamityRecomp.exe"){
        let shop=prepare(cfg,&active)?;
        let mut c=Command::new(exe.with_file_name("AgeOfCalamityRecomp-loader.exe"));
        c.env_remove("AOC_SHOP_NAME").env_remove("AOC_SHOP_ROOT").env_remove("AOC_SHOP_ITEMS");
        if !shop.name.is_empty(){
            order.retain(|n|n!=&shop.name);
            order.insert(0,shop.name.clone());
            c.env("AOC_SHOP_NAME",shop.name).env("AOC_SHOP_ROOT",data_dir().join("shop-overlay")).env("AOC_SHOP_ITEMS",shop.items);
        }
        c
    }else{
        if active.iter().any(|n|library_dir().join(n).join("shop/base.json").is_file()){
            return Err("Modded Shop needs the standard Recomp executable selected.".into());
        }
        Command::new(&exe)
    };
    cmd.current_dir(&cfg.game_dir)
        .env("ACR_MODS_DIR", library_dir())
        .env("ACR_MODS_ORDER", order.join("|"))
        .env(
            "ACR_MODS_DISABLED",
            if p.disabled.is_empty() {
                "|".to_string()
            } else {
                p.disabled.join("|")
            },
        )
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zip_traversal_is_rejected() {
        let t = std::env::temp_dir().join(format!("acrml-zip-{}", stamp()));
        fs::create_dir_all(&t).unwrap();
        let path = t.join("bad.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        z.start_file("../outside", zip::write::SimpleFileOptions::default())
            .unwrap();
        z.finish().unwrap();
        assert!(extract_zip(&path, &t.join("dest")).is_err());
        assert!(!t.join("outside").exists());
        fs::remove_dir_all(t).unwrap();
    }
    #[test]
    fn import_folder_and_zip() {
        let t = std::env::temp_dir().join(format!("acrml-test-{}", stamp()));
        let _ = fs::remove_dir_all(&t);
        // mod dossier, enveloppé dans un sous-dossier
        fs::create_dir_all(t.join("MonMod/inner/romfs/data")).unwrap();
        fs::write(t.join("MonMod/inner/romfs/data/a.bin"), b"x").unwrap();
        std::env::set_var("APPDATA", t.join("appdata"));
        let n = import(&t.join("MonMod")).unwrap();
        assert!(library_dir().join(&n).join("romfs/data/a.bin").is_file());
        assert_eq!(kinds(&n), "files");
        // refus d'un dossier qui n'est pas un mod
        fs::create_dir_all(t.join("Vide/x")).unwrap();
        assert!(import(&t.join("Vide")).is_err());
        // zip
        let zp = t.join("Zippé.zip");
        {
            use std::io::Write;
            let mut w = zip::ZipWriter::new(fs::File::create(&zp).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            w.start_file("cheats/C3CF52BF2B05D731.txt", o).unwrap();
            w.write_all(b"[x]").unwrap();
            w.finish().unwrap();
        }
        let z = import(&zp).unwrap();
        assert_eq!(kinds(&z), "cheats");
        assert_eq!(list_library().unwrap().len(), 2);
        let mut cfg = Config::default();
        cfg.sync(&list_library().unwrap());
        cfg.save().unwrap();
        assert_eq!(Config::load().unwrap().profile().disabled.len(), 2);
        let archived = archive(&n).unwrap();
        assert!(archived.join("romfs/data/a.bin").exists());
        assert_eq!(list_library().unwrap(), [z]);
        let save = t.join("test-game/profile/save");
        fs::create_dir_all(&save).unwrap();
        fs::write(save.join("svdt"), b"example").unwrap();
        let game = t.join("test-game");
        let Backup::Created(dest) = backup_saves(game.to_str().unwrap(), 5).unwrap() else { panic!("copie attendue") };
        assert_eq!(fs::read(dest.join("svdt")).unwrap(), b"example");
        // rien n'a changé : pas de nouvelle copie
        assert!(matches!(backup_saves(game.to_str().unwrap(), 5).unwrap(), Backup::Unchanged));
        // rotation : 2 récentes + la dernière de chaque jour de la semaine
        let day = 86400;
        let now = 100 * day;
        let times = [now - 30 * day, now - 3 * day, now - 3 * day + 10, now - 100, now - 50, now - 10];
        let mut gone = to_prune(&times, 2, now);
        gone.sort_unstable();
        assert_eq!(gone, [now - 30 * day, now - 3 * day, now - 100]);
        fs::remove_dir_all(&t).unwrap();
    }
}
