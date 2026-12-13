use crate::store::{library_dir, Profile};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};
pub const TITLE: &str = "01002B00111A2000";
pub type Catalog = BTreeMap<String, Info>;
pub type Conflicts = BTreeMap<String, Vec<String>>;
#[derive(Default, Debug)]
pub struct Info {
    pub tags: BTreeSet<&'static str>,
    pub paths: Vec<String>,
    pub notes: Vec<String>,
    pub size: u64,
    pub weapons: Vec<u16>,
    pub unsupported: bool,
    pub broken: bool,
    pub count: usize,
}
impl Info {
    fn warn(&mut self, s: &str) {
        self.broken = true;
        if !self.notes.iter().any(|a| a == s) {
            self.notes.push(s.into())
        }
    }
    pub fn blocked(&self) -> bool {
        self.unsupported || self.broken
    }
}
pub fn linked(p: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        fs::symlink_metadata(p).map_or(true, |m| m.file_attributes() & 0x400 != 0)
    }
    #[cfg(not(windows))]
    {
        p.is_symlink()
    }
}
fn part(root: &Path, kind: &str) -> Option<PathBuf> {
    [
        "".into(),
        format!("atmosphere/contents/{TITLE}"),
        format!("contents/{TITLE}"),
        TITLE.into(),
    ]
    .into_iter()
    .map(|s| root.join(s).join(kind))
    .find(|p| p.is_dir())
}
fn files(root: &Path, path: &Path, depth: u8, info: &mut Info, out: &mut Vec<(String, PathBuf)>) {
    if depth > 40 || linked(path) {
        info.warn("Linked or excessively nested folder skipped.");
        return;
    }
    let Ok(dir) = fs::read_dir(path) else {
        info.warn("Cannot read folder.");
        return;
    };
    for item in dir {
        let Ok(e) = item else {
            info.warn("Cannot read directory entry.");
            continue;
        };
        let p = e.path();
        if linked(&p) {
            info.warn("Linked files are not supported.");
            continue;
        }
        if p.is_dir() {
            files(root, &p, depth + 1, info, out);
            continue;
        }
        let Ok(meta) = e.metadata() else {
            info.warn("File unavailable.");
            continue;
        };
        let rel = p
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/")
            .to_lowercase();
        if rel.ends_with("desktop.ini") || rel.ends_with("thumbs.db") || rel.ends_with(".ds_store")
        {
            continue;
        }
        info.size += meta.len();
        info.count += 1;
        out.push((rel, p));
    }
}
fn u32at(b: &[u8], p: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(p..p.checked_add(4)?)?.try_into().ok()?) as usize)
}
fn u64at(b: &[u8], p: usize) -> Option<u64> {
    Some(u64::from_le_bytes(
        b.get(p..p.checked_add(8)?)?.try_into().ok()?,
    ))
}
fn limited(p: &Path, n: u64) -> Option<Vec<u8>> {
    let mut b = vec![];
    File::open(p).ok()?.take(n + 1).read_to_end(&mut b).ok()?;
    (b.len() <= n as usize).then_some(b)
}
// AoC Recomp stores file offsets in romfs-index.bin. Only read the index and a few small tables.
struct Base {
    info: Vec<u8>,
    data: File,
    start: u64,
}
impl Base {
    fn open(dir: &Path) -> Option<Self> {
        let b = limited(&dir.join("romfs-index.bin"), 16 << 20)?;
        if !b.starts_with(b"ACRFS1") {
            return None;
        }
        let st = u64at(&b, 16)? as usize;
        let mut info = None;
        let mut data = None;
        for row in b[24..].chunks_exact(24).take(u64at(&b, 8)? as usize) {
            let a = st.checked_add(u32at(row, 16)?)?;
            let name = std::str::from_utf8(b.get(a..a.checked_add(u32at(row, 20)?)?)?)
                .ok()?
                .trim_end_matches('\0')
                .to_lowercase();
            if name.ends_with("data/linkinfo2.bin") {
                info = Some((u64at(row, 0)?, u64at(row, 8)?))
            }
            if name.ends_with("data/linkdata2.bin") {
                data = Some(u64at(row, 0)?)
            }
        }
        let (pos, len) = info?;
        if len > 8 << 20 {
            return None;
        }
        let mut f = File::open(dir.join("romfs/romfs.bin")).ok()?;
        f.seek(SeekFrom::Start(pos)).ok()?;
        let mut buf = vec![0; len as usize];
        f.read_exact(&mut buf).ok()?;
        Some(Self {
            info: buf,
            data: f,
            start: data?,
        })
    }
}
fn table(idx: &[u8], f: &mut File, start: u64, id: usize) -> Option<Vec<u8>> {
    let r = idx.get(32 + 40 * id..32 + 40 * (id + 1))?;
    let n = u64at(r, 16)?;
    let span = u64at(r, 24)?;
    if n > 2 << 20 || span > 3 << 20 || n == 0 {
        return None;
    }
    f.seek(SeekFrom::Start(start.checked_add(u64at(r, 8)?)?))
        .ok()?;
    let mut b = vec![0; span as usize];
    f.read_exact(&mut b).ok()?;
    if u64at(r, 32)? == 0 {
        return (span == n).then_some(b);
    }
    let count = u32at(&b, 4)?;
    if count > 1024 || u32at(&b, 8)? != n as usize {
        return None;
    }
    let mut pos = (12 + 4 * count + 127) & !127;
    let mut raw = Vec::new();
    for i in 0..count {
        let size = u32at(&b, 12 + 4 * i)?;
        let chunk = b.get(pos..pos + size)?;
        let z = chunk.get(4..4 + u32at(chunk, 0)?)?;
        flate2::read::ZlibDecoder::new(z)
            .take(n + 1 - raw.len() as u64)
            .read_to_end(&mut raw)
            .ok()?;
        if raw.len() > n as usize {
            return None;
        }
        pos = (pos + size + 127) & !127;
    }
    (raw.len() == n as usize).then_some(raw)
}
fn weapon_rows(raw: &[u8]) -> Option<Vec<u16>> {
    if u32at(raw, 0)? != 401 || raw.len() != 16 + 401 * 56 {
        return None;
    }
    Some(
        raw[16..]
            .chunks_exact(56)
            .enumerate()
            .filter(|(_, r)| r.iter().any(|v| *v != 0))
            .map(|(i, _)| i as u16)
            .collect(),
    )
}
fn analyze_tables(info: &mut Info, idx: &Path, data: &Path, base: &mut Option<Base>) -> Option<()> {
    let b = limited(idx, 8 << 20)?;
    let mut f = File::open(data).ok()?;
    let len = f.metadata().ok()?.len();
    if b.len() < 72 || !matches!((b.len() - 32) % 40, 0 | 8) {
        return None;
    }
    for r in b[32..].chunks_exact(40) {
        if u64at(r, 8)?.checked_add(u64at(r, 24)?)? > len {
            return None;
        }
    }
    if u32at(&b, 32 + 7526 * 40 + 4) != Some(0xc331d20b) {
        info.notes
            .push("Unknown LinkData layout. Categories are approximate.".into());
        return Some(());
    }
    let weapons = table(&b, &mut f, 0, 7526)?;
    info.weapons = weapon_rows(&weapons)?;
    if let Some(orig) = base {
        let mut changed = vec![];
        for (id, tag) in [
            (7526, "Weapons"),
            (7548, "Icons"),
            (7532, "Seals"),
            (3801, "Outfits"),
            (3558, "Equipment"),
            (2904, "Models"),
        ] {
            if let (Some(a), Some(c)) = (
                table(&b, &mut f, 0, id),
                table(&orig.info, &mut orig.data, orig.start, id),
            ) {
                if a != c {
                    info.tags.insert(tag);
                    changed.push(id.to_string());
                    if id == 7526 {
                        if let Some(ids) = weapon_rows(&c) {
                            for &num in info.weapons.iter().filter(|n| !ids.contains(n)).take(10) {
                                let p = 16 + num as usize * 56 + 36;
                                info.notes.push(format!(
                                    "Added weapon #{num} · {} power",
                                    u16::from_le_bytes([a[p], a[p + 1]])
                                ));
                            }
                        }
                    }
                }
            }
        }
        if !changed.is_empty() {
            info.notes
                .push(format!("Changed tables · {}", changed.join(", ")))
        }
    } else {
        info.notes
            .push("Select a Recomp folder to compare game tables.".into())
    }
    Some(())
}
fn scan(root: &Path, base: &mut Option<Base>) -> Info {
    let mut m = Info::default();
    let mut payload = false;
    if let Some(p) = part(root, "romfs").or_else(|| part(root, "romfslite")) {
        let mut items = vec![];
        files(&p, &p, 0, &mut m, &mut items);
        let mut idx = None;
        let mut data = None;
        for (rel, path) in items {
            let tag = match rel.as_str() {
                "data/linkinfo2.bin" => {
                    idx = Some(path);
                    "Game data"
                }
                "data/linkdata2.bin" => {
                    data = Some(path);
                    "Game data"
                }
                s if s.contains("screenlayout.rdb") => "Interface",
                s if s.contains("materialeditor.rdb") || s.ends_with(".g1t") => "Textures",
                s if s.contains("charactereditor.rdb") || s.ends_with(".g1m") => "Models",
                s if s.contains("kidssystemresource.rdb") => "Resources",
                s if s.starts_with("sound/") || s.ends_with(".wem") || s.ends_with(".awb") => {
                    "Audio"
                }
                s if s.ends_with(".webm") || s.ends_with(".usm") => "Video",
                _ => "RomFS",
            };
            m.tags.insert(tag);
            m.paths.push(rel);
            payload = true;
        }
        match (idx, data) {
            (Some(a), Some(b)) => {
                if analyze_tables(&mut m, &a, &b, base).is_none() {
                    m.warn("Invalid or truncated LinkData pair.")
                }
            }
            (None, None) => (),
            _ => m.warn("Incomplete LinkInfo2 / LinkData2 pair."),
        }
    }
    for folder in [
        part(root, "exefs"),
        Some(root.join("atmosphere/exefs_patches")),
        part(root, "cheats"),
    ]
    .into_iter()
    .flatten()
    .filter(|d| d.is_dir())
    {
        let mut items = vec![];
        files(&folder, &folder, 0, &mut m, &mut items);
        for (rel, _) in items {
            if folder.ends_with("cheats") {
                if rel.ends_with(".txt") {
                    m.tags.insert("Cheats");
                    payload = true;
                }
            } else if rel.ends_with(".ips") || rel.ends_with(".pchtxt") {
                m.tags.insert("ExeFS");
                payload = true;
            } else if rel == "main" || rel.starts_with("subsdk") {
                m.tags.insert("Plugin");
                m.unsupported = true;
                m.notes.push("Native plugins cannot load in Recomp.".into());
            }
        }
    }
    if m.tags.contains("ExeFS") {
        m.notes
            .push("ExeFS may need a Recomp rebuild. Check the game log.".into())
    }
    if !payload && !m.unsupported {
        m.warn("No playable files for Age of Calamity. Check title ID and folder layout.")
    }
    if m.blocked() {
        m.tags.insert("Review");
    }
    m.paths.sort();
    m
}
pub fn catalog(names: &[String], game: &str) -> Catalog {
    let mut base = Base::open(Path::new(game));
    names
        .iter()
        .map(|n| (n.clone(), scan(&library_dir().join(n), &mut base)))
        .collect()
}
pub fn conflicts(p: &Profile, mods: &Catalog) -> Conflicts {
    let mut files = Conflicts::new();
    for n in p.order.iter().filter(|n| !p.disabled.contains(n)) {
        if let Some(m) = mods.get(n) {
            for path in &m.paths {
                files.entry(path.clone()).or_default().push(n.clone())
            }
        }
    }
    files.retain(|_, names| names.len() > 1);
    files
}
pub fn save_296(dir: &str) -> bool {
    let Ok(rd) = fs::read_dir(Path::new(dir).join("profile/save")) else {
        return false;
    };
    rd.flatten().any(|e| {
        limited(&e.path().join("svdt"), 1048576)
            .is_some_and(|b| b.len() == 1048576 && (0..71).any(|i| { let at = 0x11e6 + i * 0x51; b.get(at..at+2) == Some(&[40, 1]) }))
    })
}
pub fn guard(p: &Profile, mods: &Catalog, save: bool) -> Option<String> {
    if p.order.len() > 512 {
        return Some("Recomp supports up to 512 mod folders.".into());
    }
    let active: Vec<_> = p.order.iter().filter(|n| !p.disabled.contains(n)).collect();
    for n in &active {
        if mods.get(*n).is_none_or(|m| m.blocked()) {
            return Some(format!("Review or disable {n} before playing."));
        }
    }
    if save
        && !active
            .iter()
            .filter_map(|n| mods.get(*n))
            .find(|m| m.paths.iter().any(|v| v == "data/linkdata2.bin"))
            .is_some_and(|m| m.weapons.contains(&296))
    {
        return Some(
            "Your save holds the Kokiri Sword. Turn on Kokiri Legacy before playing."
                .into(),
        );
    }
    None
}
#[cfg(test)]
mod tests {
    use super::*;
    fn profile() -> Profile {
        Profile {
            name: "Local".into(),
            order: vec!["A".into(), "B".into()],
            disabled: vec![],
        }
    }
    fn sample() -> Catalog {
        let mut c = Catalog::new();
        for n in ["A", "B"] {
            c.insert(
                n.into(),
                Info {
                    paths: vec!["data/linkdata2.bin".into(), "data/linkinfo2.bin".into()],
                    ..Default::default()
                },
            );
        }
        c.get_mut("B").unwrap().weapons.push(296);
        c
    }
    #[test]
    fn first_wins_and_disabled_is_ignored() {
        let mut p = profile();
        let m = sample();
        assert_eq!(conflicts(&p, &m)["data/linkdata2.bin"], ["A", "B"]);
        p.order.reverse();
        assert_eq!(conflicts(&p, &m)["data/linkdata2.bin"], ["B", "A"]);
        p.disabled.push("A".into());
        assert!(conflicts(&p, &m).is_empty());
    }
    #[test]
    fn missing_or_shadowed_weapon() {
        let mut p = profile();
        let m = sample();
        assert!(guard(&p, &m, true).is_some());
        assert!(guard(&p, &m, false).is_none());
        p.order.reverse();
        assert!(guard(&p, &m, true).is_none());
        p.disabled.push("B".into());
        assert!(guard(&p, &m, true).is_some());
    }
    #[test]
    fn new_mod_is_off_in_all_profiles() {
        let mut c = crate::store::Config {
            profiles: vec![profile(), profile()],
            ..Default::default()
        };
        c.profiles[0].disabled.push("B".into());
        for _ in 0..2 {
            c.sync(&["A".into(), "B".into(), "C".into()]);
        }
        assert_eq!(c.profiles[0].disabled, ["B", "C"]);
        assert_eq!(c.profiles[1].disabled, ["C"]);
    }
    #[test]
    fn wrappers_types_and_incomplete_pairs() {
        let tmp = std::env::temp_dir().join(format!("acr-catalog-{}", std::process::id()));
        let p = tmp.join("atmosphere/contents").join(TITLE).join("romfs");
        fs::create_dir_all(p.join("asset")).unwrap();
        fs::write(p.join("asset/ScreenLayout.rdb"), b"example").unwrap();
        let m = scan(&tmp, &mut None);
        assert!(m.tags.contains("Interface"));
        assert!(!m.blocked());
        fs::create_dir_all(p.join("data")).unwrap();
        fs::write(p.join("data/LinkInfo2.bin"), b"bad").unwrap();
        assert!(scan(&tmp, &mut None).broken);
        fs::create_dir_all(tmp.join("exefs")).unwrap();
        fs::write(tmp.join("exefs/subsdk0"), b"x").unwrap();
        assert!(scan(&tmp, &mut None).unsupported);
        fs::remove_dir_all(tmp).unwrap();
    }
    #[test]
    fn real_kokiri_fixture_if_present() {
        let root = Path::new("../Kokiri Legacy");
        if !root.is_dir() {
            return;
        }
        let mut base = crate::store::detect_game_dir().and_then(|d| Base::open(&d));
        let info = scan(root, &mut base);
        println!("{:?} {:?}", info.tags, info.notes);
        assert!(!info.blocked());
        assert!(info.weapons.contains(&296));
        if base.is_some() {
            assert!(info.tags.contains("Weapons") && info.tags.contains("Icons"));
        }
    }
}
