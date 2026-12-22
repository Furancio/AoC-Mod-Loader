//! Mise à jour automatique depuis les releases GitHub, comme le mod Coop.
//! La dernière release doit contenir l'asset `AoC-Mod-Loader.exe` avec son empreinte SHA-256 (champ `digest`
//! que GitHub calcule). Téléchargement par curl.exe (fourni avec Windows), HTTPS seulement, empreinte vérifiée
//! avant de remplacer l'exe. L'ancien exe est renommé en `.old` et supprimé au lancement suivant.
use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const REPO: &str = "Furancio/AoC-Mod-Loader";
pub const ASSET: &str = "AoC-Mod-Loader.exe";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_SIZE: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String,
    pub url: String,
    pub sha256: String,
    pub size: u64,
    pub notes: String,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}
#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    assets: Vec<ApiAsset>,
}

/// "v1.2.3" -> [1,2,3,0]; None si ce n'est pas un numéro de version.
pub fn parse_version(t: &str) -> Option<[u32; 4]> {
    let t = t.trim().trim_start_matches(['v', 'V']);
    let mut out = [0u32; 4];
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() < 2 || parts.len() > 4 {
        return None;
    }
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        out[i] = p.parse().ok()?;
    }
    Some(out)
}
pub fn newer(tag: &str, current: &str) -> bool {
    match (parse_version(tag), parse_version(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// Lit la réponse de l'API `releases/latest` ; renvoie la release si elle est valide.
pub fn parse_release(json: &[u8]) -> Result<Release, String> {
    let r: ApiRelease = serde_json::from_slice(json).map_err(|e| format!("Invalid release data: {e}"))?;
    if r.draft || r.prerelease || parse_version(&r.tag_name).is_none() {
        return Err("The latest release has no valid version number.".into());
    }
    let a = r.assets.iter().find(|a| a.name == ASSET).ok_or(format!("The release has no {ASSET}."))?;
    let prefix = format!("https://github.com/{REPO}/releases/download/");
    if !a.browser_download_url.starts_with(&prefix) {
        return Err("Unexpected download address.".into());
    }
    let sha = a
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("The release file has no SHA-256 digest.")?;
    if a.size == 0 || a.size > MAX_SIZE {
        return Err("Unexpected file size.".into());
    }
    let mut notes = r.body.unwrap_or_default().replace('\r', "");
    if notes.chars().count() > 900 {
        notes = notes.chars().take(900).collect::<String>() + "…";
    }
    Ok(Release { tag: r.tag_name, url: a.browser_download_url.clone(), sha256: sha.to_ascii_lowercase(), size: a.size, notes })
}

fn curl() -> Command {
    use std::os::windows::process::CommandExt;
    let root = std::env::var_os("SystemRoot").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("C:\\Windows"));
    let mut c = Command::new(root.join("System32").join("curl.exe"));
    c.creation_flags(0x08000000)
        .args(["-fsSL", "--proto", "=https", "--proto-redir", "=https", "-A", "AoC-Mod-Loader"]);
    c
}

/// Vérifie GitHub ; Some(release) si une version plus récente existe.
pub fn check() -> Result<Option<Release>, String> {
    let out = curl()
        .args(["--max-time", "10", "-H", "Accept: application/vnd.github+json"])
        .arg(format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        return Err("Could not reach GitHub.".into());
    }
    let r = parse_release(&out.stdout)?;
    Ok(newer(&r.tag, VERSION).then_some(r))
}

/// Télécharge, vérifie et met l'exe en place ; renvoie le chemin à relancer.
pub fn install(r: &Release) -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp = exe.with_extension("download");
    let _ = std::fs::remove_file(&tmp);
    let out = curl()
        .args(["--max-time", "600", "-o"])
        .arg(&tmp)
        .arg(&r.url)
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !out.status.success() {
        let _ = std::fs::remove_file(&tmp);
        return Err("Download failed.".into());
    }
    let data = std::fs::read(&tmp).map_err(|e| e.to_string())?;
    if data.len() as u64 != r.size || hex(&sha256(&data)) != r.sha256 || !data.starts_with(b"MZ") {
        let _ = std::fs::remove_file(&tmp);
        return Err("The downloaded file does not match the release (SHA-256). Nothing was changed.".into());
    }
    swap(&exe, &tmp)?;
    Ok(exe)
}

/// Remplace `exe` par `new` ; l'exe en cours (renommable sous Windows) devient `.old`.
pub fn swap(exe: &Path, new: &Path) -> Result<(), String> {
    let old = exe.with_extension("old");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(exe, &old).map_err(|e| format!("Cannot replace the launcher: {e}"))?;
    if let Err(e) = std::fs::rename(new, exe) {
        let _ = std::fs::rename(&old, exe);
        return Err(format!("Cannot replace the launcher: {e}"));
    }
    Ok(())
}

/// Au lancement : supprime l'ancien exe laissé par une mise à jour.
pub fn cleanup() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("old"));
        let _ = std::fs::remove_file(exe.with_extension("download"));
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// SHA-256 (FIPS 180-4).
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sha256_known() {
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let m = vec![b'a'; 1000];
        assert_eq!(hex(&sha256(&m)), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }
    #[test]
    fn versions() {
        assert!(newer("v1.0.1", "1.0.0"));
        assert!(newer("v1.0.2", "1.0.1"));
        assert!(!newer("v1.0.2", "1.0.2"));
        assert!(newer("v1.10", "1.9.9"));
        assert!(!newer("v1.0.0", "1.0.0"));
        assert!(!newer("v0.9", "1.0.0"));
        assert!(!newer("latest", "1.0.0"));
    }
    #[test]
    fn release_json() {
        let ok = format!(
            r#"{{"tag_name":"v1.1.0","body":"Notes","assets":[{{"name":"{ASSET}","size":10,
            "browser_download_url":"https://github.com/{REPO}/releases/download/v1.1.0/{ASSET}",
            "digest":"sha256:{}"}}]}}"#,
            "ab".repeat(32)
        );
        let r = parse_release(ok.as_bytes()).unwrap();
        assert_eq!(r.tag, "v1.1.0");
        assert_eq!(r.sha256, "ab".repeat(32));
        assert!(parse_release(ok.replace("sha256:", "md5:").as_bytes()).is_err());
        assert!(parse_release(ok.replace("https://github.com/", "https://evil.example/").as_bytes()).is_err());
        assert!(parse_release(ok.replace(ASSET, "Other.exe").as_bytes()).is_err());
    }
    #[test]
    fn swap_keeps_old() {
        let d = std::env::temp_dir().join(format!("aoc-swap-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (exe, new) = (d.join("a.exe"), d.join("a.download"));
        std::fs::write(&exe, b"old").unwrap();
        std::fs::write(&new, b"new").unwrap();
        swap(&exe, &new).unwrap();
        assert_eq!(std::fs::read(&exe).unwrap(), b"new");
        assert_eq!(std::fs::read(exe.with_extension("old")).unwrap(), b"old");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
