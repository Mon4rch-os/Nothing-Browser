//! Chrome extensions as files: fetch one from the Chrome Web Store, check who signed it, unpack it, read what it asks for.
use crate::util::{base64, wide};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use windows::core::PCWSTR;
use windows::Win32::Security::Cryptography::*;
use windows::Win32::System::Com::Urlmon::URLDownloadToFileW;

type Res<T> = std::result::Result<T, String>;
const STORE: &str = "https://clients2.google.com/service/update2/crx";

pub fn valid_id(id: &str) -> bool { id.len() == 32 && id.bytes().all(|c| (b'a'..=b'p').contains(&c)) }
pub fn home() -> PathBuf { crate::util::local().join("Extensions") }

fn download(url: &str, to: &Path) -> Res<Vec<u8>> {
    let (u, f) = (wide(url), wide(&to.to_string_lossy()));
    let _ = std::fs::remove_file(to);
    unsafe { URLDownloadToFileW(None, PCWSTR(u.as_ptr()), PCWSTR(f.as_ptr()), 0, None) }.map_err(|e| format!("The download didn't work ({:08X})", e.code().0))?;
    let b = std::fs::read(to).map_err(|_| "The download didn't work".to_string());
    let _ = std::fs::remove_file(to);
    b
}
fn stamp() -> u128 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0) }

/// Download an extension and unpack it into its own versioned folder. Nothing runs until it is added to the engine.
pub fn fetch(id: &str, engine: &str) -> Res<(PathBuf, Value)> {
    if !valid_id(id) { return Err("That isn't an extension".into()); }
    let dir = home().join(id);
    std::fs::create_dir_all(&dir).map_err(|_| "Couldn't write to disk")?;
    let url = format!("{STORE}?response=redirect&os=win&arch=x64&os_arch=x86_64&nacl_arch=x86-64&prod=chromiumcrx&prodchannel=stable&prodversion={engine}&lang=en-US&acceptformat=crx3&x=id%3D{id}%26installsource%3Dondemand%26uc&t={}", stamp());
    let crx = download(&url, &dir.join("download.tmp"))?;
    if crx.is_empty() { return Err("The store has no version for this browser".into()); }
    unpack(id, &crx, &dir)
}
/// The version the store has now, if it isn't the one we have.
pub fn newer(id: &str, have: &str, engine: &str) -> Option<String> {
    let dir = home().join(id);
    std::fs::create_dir_all(&dir).ok()?;
    let url = format!("{STORE}?response=updatecheck&os=win&arch=x64&prod=chromiumcrx&prodchannel=stable&prodversion={engine}&acceptformat=crx3&x=id%3D{id}%26v%3D{have}%26uc&t={}", stamp());
    let x = String::from_utf8(download(&url, &dir.join("check.tmp")).ok()?).ok()?;
    store_version(&x).filter(|v| v != have)
}
fn store_version(xml: &str) -> Option<String> {
    let t = &xml[xml.find("<updatecheck")?..];
    let t = &t[..t.find('>')?];
    let attr = |k: &str| { let k = format!(" {k}=\""); let s = t.find(&k)? + k.len(); Some(t[s..].split('"').next()?.to_string()) };
    if attr("status")? != "ok" { return None; }
    attr("version").filter(|v| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit() || c == b'.'))
}

// ---------------------------------------------------------------- the CRX3 wrapper
/// length-delimited fields of a protobuf message: (field number, bytes)
fn fields(mut b: &[u8]) -> Res<Vec<(u64, &[u8])>> {
    fn varint(b: &mut &[u8]) -> Res<u64> {
        let (mut v, mut s) = (0u64, 0);
        loop { let (c, r) = b.split_first().ok_or("damaged file")?; *b = r; if s > 63 { return Err("damaged file".into()); } v |= ((c & 127) as u64) << s; if c & 128 == 0 { return Ok(v); } s += 7; }
    }
    let mut out = vec![];
    while !b.is_empty() {
        let tag = varint(&mut b)?;
        match tag & 7 {
            0 => { varint(&mut b)?; }
            2 => { let n = varint(&mut b)? as usize; if n > b.len() { return Err("damaged file".into()); } let (x, r) = b.split_at(n); b = r; out.push((tag >> 3, x)); }
            _ => return Err("damaged file".into()),
        }
    }
    Ok(out)
}
fn sha256(b: &[u8]) -> Res<[u8; 32]> {
    let mut h = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, b, &mut h) }.ok().map_err(|_| "Windows couldn't check the file")?;
    Ok(h)
}
/// RSA PKCS#1 v1.5 over SHA-256, with the public key as it is stored in the file (SubjectPublicKeyInfo)
fn signed(key: &[u8], sig: &[u8], data: &[u8]) -> Res<bool> {
    let hash = sha256(data)?;
    unsafe {
        let (mut info, mut len) = (std::ptr::null_mut::<CERT_PUBLIC_KEY_INFO>(), 0u32);
        CryptDecodeObjectEx(X509_ASN_ENCODING, X509_PUBLIC_KEY_INFO, key, CRYPT_DECODE_ALLOC_FLAG, None, Some(&mut info as *mut _ as *mut _), &mut len).map_err(|_| "The signature couldn't be read")?;
        let mut k = BCRYPT_KEY_HANDLE::default();
        let ok = CryptImportPublicKeyInfoEx2(X509_ASN_ENCODING, info, CRYPT_IMPORT_PUBLIC_KEY_FLAGS(0), None, &mut k).is_ok();
        let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(info as *mut _)));
        if !ok { return Err("The signature couldn't be read".into()); }
        let pad = BCRYPT_PKCS1_PADDING_INFO { pszAlgId: BCRYPT_SHA256_ALGORITHM };
        let r = BCryptVerifySignature(k, Some(&pad as *const _ as *const _), &hash, sig, BCRYPT_PAD_PKCS1);
        let _ = BCryptDestroyKey(k);
        Ok(r.is_ok())
    }
}
/// Check that the file really is extension `id`, untouched since it was signed. Gives back the zip and the public key.
fn open<'a>(id: &str, b: &'a [u8]) -> Res<(&'a [u8], &'a [u8])> {
    let u = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize).ok_or("That isn't an extension");
    if !b.starts_with(b"Cr24") || u(4)? != 3 { return Err("That isn't an extension".into()); }
    let n = u(8)?;
    let (head, zip) = (b.get(12..12usize.saturating_add(n)).ok_or("damaged file")?, &b[12 + n..]);
    let f = fields(head)?;
    let inner = f.iter().find(|x| x.0 == 10000).ok_or("damaged file")?.1;
    let who = fields(inner)?.iter().find(|x| x.0 == 1).ok_or("damaged file")?.1;
    let name: String = who.iter().flat_map(|c| [(b'a' + (c >> 4)) as char, (b'a' + (c & 15)) as char]).collect();
    if name != id { return Err("The store sent a different extension".into()); }
    let mut msg = b"CRX3 SignedData\0".to_vec();
    msg.extend((inner.len() as u32).to_le_bytes());
    msg.extend(inner);
    msg.extend(zip);
    for p in f.iter().filter(|x| x.0 == 2) {
        let q = fields(p.1)?;
        let (Some(key), Some(sig)) = (q.iter().find(|x| x.0 == 1), q.iter().find(|x| x.0 == 2)) else { continue };
        if sha256(key.1)?[..16] != *who { continue; }
        return if signed(key.1, sig.1, &msg)? { Ok((zip, key.1)) } else { Err("The signature is wrong, so it wasn't added".into()) };
    }
    Err("The extension isn't signed".into())
}

// ---------------------------------------------------------------- zip
fn unzip(z: &[u8], to: &Path) -> Res<()> {
    let bad = || "damaged file".to_string();
    let u2 = |i: usize| z.get(i..i + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize).ok_or_else(bad);
    let u4 = |i: usize| z.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize).ok_or_else(bad);
    let end = (0..z.len().saturating_sub(21)).rev().take(66_000).find(|&i| z[i..].starts_with(b"PK\x05\x06")).ok_or_else(bad)?;
    let (count, mut at, mut total) = (u2(end + 10)?, u4(end + 16)?, 0usize);
    for _ in 0..count {
        if u4(at)? != 0x0201_4b50 { return Err(bad()); }
        let (how, packed, size) = (u2(at + 10)?, u4(at + 20)?, u4(at + 24)?);
        let (n, e, c, local) = (u2(at + 28)?, u2(at + 30)?, u2(at + 32)?, u4(at + 42)?);
        let name = String::from_utf8_lossy(z.get(at + 46..at + 46 + n).ok_or_else(bad)?).to_string();
        at += 46 + n + e + c;
        let parts: Vec<&str> = name.trim_end_matches('/').split('/').collect();
        // never outside the extension's own folder
        if parts.iter().any(|p| p.is_empty() || *p == "." || *p == ".." || p.contains([':', '\\', '*', '?', '"', '<', '>', '|']) || p.chars().any(|c| c < ' ')) { return Err("The extension has a file name Windows can't use".into()); }
        // the store's own checksums; the engine refuses folders that start with an underscore
        if parts[0] == "_metadata" { continue; }
        let p = parts.iter().fold(to.to_path_buf(), |a, b| a.join(b));
        if name.ends_with('/') { let _ = std::fs::create_dir_all(&p); continue; }
        total = total.saturating_add(size);
        if total > 600_000_000 { return Err("The extension is too big".into()); }
        if u4(local)? != 0x0403_4b50 { return Err(bad()); }
        let s = local + 30 + u2(local + 26)? + u2(local + 28)?;
        let raw = z.get(s..s.checked_add(packed).ok_or_else(bad)?).ok_or_else(bad)?;
        let data = match how { 0 => raw.to_vec(), 8 => miniz_oxide::inflate::decompress_to_vec_with_limit(raw, size.max(1)).map_err(|_| bad())?, _ => return Err(bad()) };
        if data.len() != size { return Err(bad()); }
        if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|_| "Couldn't write to disk")?; }
        std::fs::write(&p, data).map_err(|_| "Couldn't write to disk")?;
    }
    Ok(())
}

/// Run our few lines before the extension's background script, from the same folder so its own paths keep working.
fn front(m: &mut Value, dir: &Path) -> Res<()> {
    let sw = m.get("background").map(|b| text(b, "service_worker").trim_start_matches("./").trim_start_matches('/').to_string()).unwrap_or_default();
    if sw.is_empty() || sw.contains("..") || sw.contains([':', '\\', '"']) || !dir.join(&sw).is_file() { return Ok(()); }
    let (path, name) = sw.rsplit_once('/').map(|(a, b)| (format!("{a}/"), b)).unwrap_or((String::new(), &sw));
    let module = text(&m["background"], "type") == "module";
    let ours = format!("{path}nothing-{name}");
    let js = if module { format!("import \"/nothing-tabs.js\";\nimport \"./{name}\";\n") } else { format!("importScripts(\"/nothing-tabs.js\", \"./{name}\");\n") };
    std::fs::write(dir.join("nothing-tabs.js"), include_str!("../page/worker.js")).and_then(|_| std::fs::write(dir.join(&ours), js)).map_err(|_| "Couldn't write to disk")?;
    m["background"]["service_worker"] = ours.into();
    Ok(())
}

fn unpack(id: &str, crx: &[u8], dir: &Path) -> Res<(PathBuf, Value)> {
    let (zip, key) = open(id, crx)?;
    let tmp = dir.join("new");
    let _ = std::fs::remove_dir_all(&tmp);
    let go = || -> Res<(PathBuf, Value)> {
        unzip(zip, &tmp)?;
        let mut m = manifest(&tmp).ok_or("The extension's manifest couldn't be read")?;
        if m.get("theme").is_some() { return Err("That's a Chrome theme. Only extensions work here".into()); }
        if m.get("app").is_some() { return Err("That's an old Chrome app. Only extensions work here".into()); }
        if m.get("manifest_version").and_then(|x| x.as_u64()).unwrap_or(0) < 3 { return Err("It was made for old versions of Chrome and can't run any more".into()); }
        // with its key in the manifest an extension keeps the id it has in the store
        m["key"] = base64(key).into();
        front(&mut m, &tmp)?;
        std::fs::write(tmp.join("manifest.json"), serde_json::to_string_pretty(&m).unwrap_or_default()).map_err(|_| "Couldn't write to disk")?;
        let v: String = text(&m, "version").chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
        // a folder that is already in use is never changed, so the engine doesn't drop the extension
        let mut to = dir.join(&v);
        if to.exists() { to = dir.join(format!("{v}_{}", stamp())); }
        std::fs::rename(&tmp, &to).map_err(|_| "Couldn't write to disk")?;
        Ok((to.clone(), info(&to)))
    };
    let r = go();
    if r.is_err() { let _ = std::fs::remove_dir_all(&tmp); }
    r
}

// ---------------------------------------------------------------- what an extension says about itself
fn text<'a>(v: &'a Value, k: &str) -> &'a str { v.get(k).and_then(|x| x.as_str()).unwrap_or("") }
/// JSON as Chrome reads it: a byte order mark and // or /* */ comments are fine
fn loose(t: &str) -> Option<Value> {
    let t = t.trim_start_matches('\u{feff}');
    if let Ok(v) = serde_json::from_str(t) { return Some(v); }
    let (mut o, mut c, mut q) = (String::with_capacity(t.len()), t.chars().peekable(), false);
    while let Some(x) = c.next() {
        if q { o.push(x); if x == '\\' { if let Some(y) = c.next() { o.push(y); } } else if x == '"' { q = false; } continue; }
        match (x, c.peek()) {
            ('"', _) => { q = true; o.push(x); }
            ('/', Some('/')) => { for y in c.by_ref() { if y == '\n' { break; } } o.push('\n'); }
            ('/', Some('*')) => { c.next(); let mut p = ' '; for y in c.by_ref() { if p == '*' && y == '/' { break; } p = y; } }
            _ => o.push(x),
        }
    }
    serde_json::from_str(&o).ok()
}
fn read_json(p: &Path) -> Option<Value> { loose(&std::fs::read_to_string(p).ok()?) }
pub fn manifest(dir: &Path) -> Option<Value> { read_json(&dir.join("manifest.json")).filter(|m| m.is_object()) }

pub fn info(dir: &Path) -> Value {
    let Some(m) = manifest(dir) else { return Value::Null };
    let words: Vec<Map<String, Value>> = ["en", "en_US", "en_GB", text(&m, "default_locale")].iter().filter(|l| !l.is_empty() && !l.contains(['/', '\\', '.']))
        .filter_map(|l| read_json(&dir.join("_locales").join(l).join("messages.json"))).filter_map(|v| v.as_object().cloned()).collect();
    let say = |s: &str| -> String {
        let Some(k) = s.strip_prefix("__MSG_").and_then(|s| s.strip_suffix("__")) else { return s.to_string() };
        words.iter().find_map(|w| w.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|(_, v)| text(v, "message").to_string())).unwrap_or_else(|| k.to_string())
    };
    let act = m.get("action").or_else(|| m.get("browser_action")).or_else(|| m.get("page_action")).cloned().unwrap_or(Value::Null);
    let pick = |v: &Value| -> Option<String> {
        if let Some(s) = v.as_str() { return Some(s.to_string()); }
        let mut l: Vec<(u32, String)> = v.as_object()?.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?.to_string()))).collect();
        l.sort();
        l.iter().find(|x| x.0 >= 48).or(l.last()).map(|x| x.1.clone())
    };
    let icon = m.get("icons").and_then(&pick).or_else(|| act.get("default_icon").and_then(&pick)).and_then(|p| {
        let p = p.trim_start_matches(['/', '.']).to_string();
        if p.contains("..") || p.contains(':') { return None; }
        let b = std::fs::read(dir.join(&p)).ok().filter(|b| b.len() < 400_000)?;
        let kind = if b.starts_with(b"\x89PNG") { "png" } else if b.starts_with(b"\xff\xd8") { "jpeg" } else if b.starts_with(b"RIFF") { "webp" } else if p.ends_with(".svg") { "svg+xml" } else { "x-icon" };
        Some(format!("data:image/{kind};base64,{}", base64(&b)))
    });
    let strs = |v: Option<&Value>| -> Vec<String> { v.and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() };
    let (mut hosts, mut perms) = (strs(m.get("host_permissions")), vec![]);
    for p in strs(m.get("permissions")) { if p.contains("://") || p == "<all_urls>" { hosts.push(p) } else { perms.push(p) } }
    for c in m.get("content_scripts").and_then(|x| x.as_array()).into_iter().flatten() { hosts.extend(strs(c.get("matches"))); }
    hosts.sort(); hosts.dedup(); perms.sort(); perms.dedup();
    let options = m.get("options_ui").map(|o| text(o, "page")).filter(|s| !s.is_empty()).unwrap_or(text(&m, "options_page"));
    json!({ "name": say(text(&m, "name")), "version": text(&m, "version"), "desc": say(text(&m, "description")), "icon": icon, "popup": text(&act, "default_popup").trim_start_matches('/'), "options": options.trim_start_matches('/'), "perms": perms, "hosts": hosts })
}
/// Does `new` ask for anything that `old` didn't?
pub fn wants_more(old: &Value, new: &Value) -> bool {
    ["perms", "hosts"].iter().any(|k| { let l = |v: &Value| v.get(*k).and_then(|x| x.as_array()).cloned().unwrap_or_default(); let o = l(old); l(new).iter().any(|x| !o.contains(x)) })
}
/// Delete version folders that nothing uses any more.
pub fn tidy(keep: &[PathBuf]) {
    for e in std::fs::read_dir(home()).into_iter().flatten().flatten() {
        for v in std::fs::read_dir(e.path()).into_iter().flatten().flatten() { if v.path().is_dir() && !keep.contains(&v.path()) { let _ = std::fs::remove_dir_all(v.path()); } }
        let _ = std::fs::remove_dir(e.path()); // only goes when empty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crx() {
        let d = PathBuf::from(std::env::var("CRX_TEST").unwrap());
        let id = std::fs::read_to_string(d.join("id.txt")).unwrap();
        let out = d.join("out");
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(&out).unwrap();
        let good = std::fs::read(d.join("good.crx")).unwrap();
        let (p, i) = unpack(&id, &good, &out).unwrap();
        println!("{} {}", p.display(), i);
        assert_eq!(i["name"], "Probe name"); assert_eq!(i["version"], "1.2.3"); assert_eq!(i["popup"], "popup.html");
        assert!(p.join("js").join("a.js").is_file()); assert!(!p.join("_metadata").exists());
        assert!(!manifest(&p).unwrap()["key"].as_str().unwrap().is_empty());
        assert_eq!(manifest(&p).unwrap()["background"]["service_worker"], "js/nothing-a.js"); assert_eq!(std::fs::read_to_string(p.join("js").join("nothing-a.js")).unwrap(), "importScripts(\"/nothing-tabs.js\", \"./a.js\");\n");
        for f in ["tampered.crx", "otherkey.crx", "slip.crx", "theme.crx", "mv2.crx"] { let r = unpack(&id, &std::fs::read(d.join(f)).unwrap(), &out); println!("{f}: {:?}", r); assert!(r.is_err(), "{f}"); }
        assert!(unpack("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", &good, &out).is_err());
        assert!(unpack(&id, &good[..good.len() / 2], &out).is_err());
        assert!(!d.join("evil.txt").exists() && !out.join("evil.txt").exists());
        assert_eq!(store_version("<?xml version=\"1.0\"?><gupdate><app appid=\"x\" status=\"ok\"><updatecheck codebase=\"https://a\" status=\"ok\" version=\"2.0.1\"/></app></gupdate>").as_deref(), Some("2.0.1"));
        assert_eq!(store_version("<updatecheck status=\"noupdate\"/>"), None);
        assert!(loose("\u{feff}{ // hi\n \"a\": \"x//y\", /* b */ \"c\": 1 }").unwrap()["a"] == "x//y");
    }
}
